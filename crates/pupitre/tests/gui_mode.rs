// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests graphiques du mode des onglets (SSH, ADMIN, ROOT) : étiquette, couleur, cadre,
//! titre de la fenêtre, nom accessible. Lancés par `scripts/test-x11.sh` et
//! `scripts/test-wayland.sh` ; ignorés sinon.
//!
//! Le vrai processus de fond tourne avec deux faux programmes en tête de son `PATH` :
//! `faux-root` (compté comme root grâce à `PUPITRE_FOND_ROOT_COMM`, build de débogage) et un
//! faux `ssh` compilé (un vrai exécutable : le fond lit sa ligne de commande) qui répond à
//! `-G` et sinon lance un `sh` interactif sans invite, où l'on « imite » le serveur.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod commun;

use commun::*;
use gtk::glib;
use gtk::prelude::*;
use pupitre::fenetre::{FenetrePupitre, Onglet, Pupitre};
use pupitre::mode::{self, Genre};
use pupitre::notifications::Indicateur;
use pupitre::polices::{dossier_polices, enregistrer_polices_embarquees};
use pupitre_config::{
    couleurs_modes, theme_clair, theme_contraste_sombre, Config, ReglagesModes, ThemeChoix,
};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;
use vte4::prelude::*;

const NOM_APPLI: &str = "pupitre-test-mode";
const DELAI: Duration = Duration::from_secs(10);

fn main() {
    if !actives() {
        return;
    }
    bus_prive();
    compiler();
    let _perso = isoler_dossiers();
    let faux = faux_programmes();
    assert!(enregistrer_polices_embarquees(&dossier_polices().unwrap()));
    glib::set_prgname(Some(NOM_APPLI));
    glib::set_application_name(NOM_APPLI);
    gtk::init().unwrap();

    let dossier = tempfile::tempdir().unwrap();
    let socket = dossier.path().join("pupitre/fond.sock");
    let app = gtk::Application::builder()
        .application_id("fr.pupitre.TestMode")
        .flags(gtk::gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.register(gtk::gio::Cancellable::NONE).unwrap();
    let p = Pupitre::demarrer(&app, socket.clone(), config(true, &[]));
    let pret = attendre(DELAI, || {
        p.fenetres().first().is_some_and(|f| f.onglets().len() == 1)
    });
    assert!(pret, "pas de fenêtre au démarrage");
    let b = Banc {
        p: p.clone(),
        f: p.fenetres()[0].clone(),
        faux: faux.path().to_path_buf(),
    };

    let mut ex = Executeur::new();
    ex.lancer("onglet_ssh", || onglet_ssh(&b));
    ex.lancer("onglet_admin", || onglet_admin(&b));
    ex.lancer("onglet_root_local", || onglet_root_local(&b));
    ex.lancer("root_distant_par_invite", || root_distant_par_invite(&b));
    ex.lancer("root_distant_ignore_ecran_alterne", || {
        root_distant_ignore_ecran_alterne(&b)
    });
    ex.lancer("marques_avant_le_mode", || marques_avant_le_mode(&b));
    ex.lancer("indiquer_faux", || indiquer_faux(&b));
    ex.lancer("couleurs_recalculees_au_changement_de_theme", || {
        couleurs_theme(&b)
    });
    ex.lancer("annonces_du_mode", || annonces_du_mode(&b));
    ex.lancer("mode_suit_l_onglet_detache", || mode_suit_detache(&b));
    ex.lancer("indiquer_change_sans_annonce", || indiquer_sans_annonce(&b));
    ex.lancer("reprise_garde_le_root_distant_en_silence", || {
        reprise_root_distant(&b, &socket)
    });
    ex.lancer("onglet_ia", || onglet_ia(&b));
    ex.lancer("annonces_ia", || annonces_ia(&b));
    ex.lancer("reprise_garde_l_ia_en_silence", || reprise_ia(&b, &socket));
    drop(b);
    drop(p);
    fermer_sessions(&socket);
    ex.conclure();
}

/// Dossier des faux programmes, placé en tête du `PATH` du fond (lancé par ce processus).
fn faux_programmes() -> tempfile::TempDir {
    use std::os::unix::fs::PermissionsExt;
    let dossier = tempfile::tempdir().unwrap();
    let racine_faux = dossier.path();
    let faux_root = racine_faux.join("faux-root");
    std::fs::write(&faux_root, "#!/bin/sh\nsh +m\nexit $?\n").unwrap();
    std::fs::set_permissions(&faux_root, std::fs::Permissions::from_mode(0o755)).unwrap();
    // `sh +m` : pas de contrôle des tâches, le shell reste dans le groupe du faux `ssh`
    // (le fond cherche `ssh` parmi les processus du groupe au premier plan).
    let source = racine_faux.join("faux_ssh.rs");
    std::fs::write(
        &source,
        "fn main() {\n\
             if std::env::args().nth(1).as_deref() == Some(\"-G\") {\n\
                 print!(\"user deploy\\nhostname 10.0.0.5\\n\");\n\
                 return;\n\
             }\n\
             let code = std::process::Command::new(\"sh\")\n\
                 .arg(\"+m\")\n\
                 .env(\"PS1\", \"\")\n\
                 .status()\n\
                 .ok()\n\
                 .and_then(|s| s.code())\n\
                 .unwrap_or(1);\n\
             std::process::exit(code);\n\
         }\n",
    )
    .unwrap();
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    let ok = std::process::Command::new(rustc)
        .arg(&source)
        .arg("-o")
        .arg(racine_faux.join("ssh"))
        .status()
        .unwrap()
        .success();
    assert!(ok, "compilation du faux ssh");
    // Faux assistant : reste au premier plan jusqu'à une ligne vide.
    let claude = racine_faux.join("claude");
    std::fs::write(&claude, "#!/bin/sh\nread x\n").unwrap();
    std::fs::set_permissions(&claude, std::fs::Permissions::from_mode(0o755)).unwrap();
    let ancien = std::env::var("PATH").unwrap_or_default();
    std::env::set_var("PATH", format!("{}:{ancien}", racine_faux.display()));
    std::env::set_var("PUPITRE_FOND_ROOT_COMM", "faux-root");
    dossier
}

fn config(indiquer: bool, admins: &[&str]) -> Config {
    Config {
        modes: ReglagesModes {
            indiquer,
            admins: admins.iter().map(|s| s.to_string()).collect(),
            ..Default::default()
        },
        ..Config::default()
    }
}

struct Banc {
    p: Rc<Pupitre>,
    f: FenetrePupitre,
    faux: PathBuf,
}

impl Banc {
    /// Nouvel onglet dans la fenêtre principale, actif, dont le shell répond.
    fn nouvel_onglet(&self) -> Result<Rc<Onglet>, String> {
        let avant = self.f.onglets().len();
        WidgetExt::activate_action(self.f.fenetre(), "win.nouvel-onglet", None)
            .map_err(|e| e.to_string())?;
        verifier(
            attendre(DELAI, || self.f.onglets().len() == avant + 1),
            || "nouvel onglet jamais ouvert".into(),
        )?;
        let o = self.f.onglet_actif().ok_or("aucun onglet actif")?;
        verifier(executer(&o, "echo pret-$((2+2))", "pret-4"), || {
            format!("le shell ne répond pas : {:?}", texte(&o))
        })?;
        Ok(o)
    }

    fn programme(&self, nom: &str) -> String {
        self.faux.join(nom).display().to_string()
    }

    /// Nouvel onglet connecté au faux serveur (mode SSH reçu du fond).
    fn onglet_ssh(&self) -> Result<Rc<Onglet>, String> {
        let o = self.nouvel_onglet()?;
        taper(&o, &format!("{} serveur-web", self.programme("ssh")));
        attendre_genre(&o, Genre::Ssh)?;
        Ok(o)
    }
}

fn texte(o: &Onglet) -> String {
    o.terminal()
        .terminal()
        .text_format(vte4::Format::Text)
        .map(|s| s.to_string())
        .unwrap_or_default()
}

fn taper(o: &Onglet, commande: &str) {
    o.terminal()
        .terminal()
        .feed_child(format!("{commande}\n").as_bytes());
}

fn executer(o: &Onglet, commande: &str, motif: &str) -> bool {
    taper(o, commande);
    attendre(DELAI, || texte(o).contains(motif))
}

fn attendre_genre(o: &Onglet, g: Genre) -> Resultat {
    verifier(attendre(DELAI, || o.mode().genre == g), || {
        format!(
            "mode {:?} attendu, obtenu {:?} ; écran : {:?}",
            g,
            o.mode(),
            texte(o)
        )
    })
}

fn etiquette(f: &FenetrePupitre, o: &Onglet) -> Option<gtk::Label> {
    f.carnet()
        .tab_label(&o.widget())?
        .downcast::<gtk::Box>()
        .ok()?
        .first_child()?
        .next_sibling()?
        .downcast::<gtk::Label>()
        .ok()
}

fn fenetre_de(p: &Pupitre, o: &Rc<Onglet>) -> Option<FenetrePupitre> {
    p.fenetres()
        .into_iter()
        .find(|f| f.onglets().iter().any(|x| Rc::ptr_eq(x, o)))
}

fn titre_fenetre(f: &FenetrePupitre) -> String {
    f.fenetre()
        .title()
        .map(|t| t.to_string())
        .unwrap_or_default()
}

/// Classes de mode portées par l'étiquette.
fn classes_mode(l: &gtk::Label) -> Vec<String> {
    l.css_classes()
        .iter()
        .map(|c| c.to_string())
        .filter(|c| c.starts_with("mode-"))
        .collect()
}

fn onglet_ssh(b: &Banc) -> Resultat {
    let o = b.onglet_ssh()?;
    let l = etiquette(&b.f, &o).ok_or("étiquette introuvable")?;
    verifier(l.text() == "⇄ deploy@serveur-web", || {
        format!("étiquette « {} »", l.text())
    })?;
    verifier(classes_mode(&l) == ["mode-ssh"], || {
        format!("classes {:?}", classes_mode(&l))
    })?;
    let t = titre_fenetre(&b.f);
    verifier(t.contains("deploy@serveur-web"), || {
        format!("titre de fenêtre « {t} »")
    })?;
    let bulle = l.tooltip_text().map(|t| t.to_string()).unwrap_or_default();
    verifier(bulle == "Connexion SSH à deploy@serveur-web", || {
        format!("infobulle « {bulle} »")
    })?;
    let nom = o.nom_accessible();
    verifier(nom == "deploy@serveur-web, connexion SSH", || {
        format!("nom accessible « {nom} »")
    })?;
    verifier(!o.widget().has_css_class("cadre-root"), || {
        "cadre ROOT sur un onglet SSH".into()
    })?;
    taper(&o, "exit");
    attendre_genre(&o, Genre::Aucun)?;
    verifier(classes_mode(&l).is_empty(), || {
        format!("classes restées : {:?}", classes_mode(&l))
    })
}

fn onglet_admin(b: &Banc) -> Resultat {
    b.p.appliquer_config(Ok(config(true, &["deploy"])));
    let r = (|| {
        let o = b.nouvel_onglet()?;
        taper(&o, &format!("{} serveur-web", b.programme("ssh")));
        attendre_genre(&o, Genre::Admin)?;
        let l = etiquette(&b.f, &o).ok_or("étiquette introuvable")?;
        verifier(l.text() == "⚙ ADMIN · ⇄ deploy@serveur-web", || {
            format!("étiquette « {} »", l.text())
        })?;
        verifier(classes_mode(&l) == ["mode-admin"], || {
            format!("classes {:?}", classes_mode(&l))
        })?;
        // Étiquette de mode : jusqu'à 40 caractères, coupée au milieu au-delà (le mode et
        // la fin de la cible restent visibles).
        verifier(
            l.ellipsize() == gtk::pango::EllipsizeMode::Middle && l.max_width_chars() == 40,
            || {
                format!(
                    "coupure {:?}, largeur max {}",
                    l.ellipsize(),
                    l.max_width_chars()
                )
            },
        )?;
        verifier(l.width_chars() >= 30, || {
            format!("largeur {} : étiquette tronquée", l.width_chars())
        })?;
        let t = titre_fenetre(&b.f);
        verifier(t.starts_with("ADMIN · "), || {
            format!("titre de fenêtre « {t} »")
        })?;
        taper(&o, "exit");
        attendre_genre(&o, Genre::Aucun)
    })();
    b.p.appliquer_config(Ok(config(true, &[])));
    r
}

fn onglet_root_local(b: &Banc) -> Resultat {
    let o = b.nouvel_onglet()?;
    taper(&o, &b.programme("faux-root"));
    attendre_genre(&o, Genre::Root)?;
    let l = etiquette(&b.f, &o).ok_or("étiquette introuvable")?;
    verifier(l.text().starts_with("⚠ ROOT · "), || {
        format!("étiquette « {} »", l.text())
    })?;
    verifier(classes_mode(&l) == ["mode-root"], || {
        format!("classes {:?}", classes_mode(&l))
    })?;
    verifier(o.widget().has_css_class("cadre-root"), || {
        "pas de cadre ROOT autour du terminal".into()
    })?;
    let t = titre_fenetre(&b.f);
    verifier(t.starts_with("ROOT · "), || {
        format!("titre de fenêtre « {t} »")
    })?;
    taper(&o, "exit");
    attendre_genre(&o, Genre::Aucun)?;
    verifier(!o.widget().has_css_class("cadre-root"), || {
        "cadre ROOT resté après exit".into()
    })?;
    verifier(classes_mode(&l).is_empty(), || {
        format!("classes restées : {:?}", classes_mode(&l))
    })?;
    verifier(!l.text().contains("ROOT"), || {
        format!("étiquette « {} »", l.text())
    })?;
    verifier(
        l.ellipsize() == gtk::pango::EllipsizeMode::End
            && l.max_width_chars() == 24
            && l.width_chars() == 8,
        || {
            format!(
                "onglet sans mode : coupure {:?}, largeurs {}..{}",
                l.ellipsize(),
                l.width_chars(),
                l.max_width_chars()
            )
        },
    )?;
    let t = titre_fenetre(&b.f);
    verifier(!t.starts_with("ROOT"), || {
        format!("titre de fenêtre « {t} »")
    })
}

fn root_distant_par_invite(b: &Banc) -> Resultat {
    let o = b.onglet_ssh()?;
    taper(&o, "printf 'root@srv:~# '");
    attendre_genre(&o, Genre::Root)?;
    verifier(o.mode().root_distant, || format!("{:?}", o.mode()))?;
    let l = etiquette(&b.f, &o).ok_or("étiquette introuvable")?;
    verifier(l.text() == "⚠ ROOT · ⇄ serveur-web", || {
        format!("étiquette « {} »", l.text())
    })?;
    verifier(o.widget().has_css_class("cadre-root"), || {
        "pas de cadre ROOT (root distant)".into()
    })?;
    // Une commande root affiche sa sortie : le curseur quitte l'invite, ROOT reste.
    executer(&o, "printf 'total 8\\nfichier\\n'", "fichier");
    patienter(Duration::from_millis(800));
    verifier(o.mode().genre == Genre::Root, || {
        format!("ROOT perdu pendant une commande : {:?}", o.mode())
    })?;
    // Invite de suite du shell (PS2) en root : ROOT reste.
    taper(&o, "printf '\\n> '");
    patienter(Duration::from_millis(800));
    verifier(o.mode().genre == Genre::Root, || {
        format!("ROOT perdu sur l'invite « > » : {:?}", o.mode())
    })?;
    // Programme plein écran lancé en root : ROOT reste.
    taper(&o, "printf '\\033[?1049h plein écran'");
    verifier(attendre(DELAI, || o.terminal().ecran_alterne()), || {
        "écran alterné jamais affiché".into()
    })?;
    patienter(Duration::from_millis(800));
    verifier(o.mode().genre == Genre::Root, || {
        format!("ROOT perdu à l'écran alterné : {:?}", o.mode())
    })?;
    // Retour à l'invite d'un autre compte : ROOT tombe.
    taper(&o, "printf '\\033[?1049l'; printf 'deploy@srv:~$ '");
    attendre_genre(&o, Genre::Ssh)?;
    verifier(!o.widget().has_css_class("cadre-root"), || {
        "cadre ROOT resté".into()
    })?;
    taper(&o, "exit");
    attendre_genre(&o, Genre::Aucun)
}

fn root_distant_ignore_ecran_alterne(b: &Banc) -> Resultat {
    let o = b.onglet_ssh()?;
    taper(&o, "printf '\\033[?1049h root@x # '");
    verifier(attendre(DELAI, || o.terminal().ecran_alterne()), || {
        "écran alterné jamais affiché".into()
    })?;
    patienter(Duration::from_millis(800));
    let m = o.mode();
    taper(&o, "printf '\\033[?1049l'");
    verifier(m.genre == Genre::Ssh, || {
        format!("écran alterné pris pour une invite root : {m:?}")
    })?;
    taper(&o, "exit");
    attendre_genre(&o, Genre::Aucun)
}

fn marques_avant_le_mode(b: &Banc) -> Resultat {
    let o = b.onglet_ssh()?;
    // Fin de commande en échec vue en arrière-plan : ✗ avant le préfixe de mode.
    taper(&o, "sleep 2; printf '\\033]133;D;1\\007'");
    let _autre = b.nouvel_onglet()?;
    verifier(
        attendre(DELAI, || o.indicateur() == Indicateur::Echec),
        || format!("indicateur {:?}", o.indicateur()),
    )?;
    let l = etiquette(&b.f, &o).ok_or("étiquette introuvable")?;
    verifier(l.text() == "✗ ⇄ deploy@serveur-web", || {
        format!("étiquette « {} »", l.text())
    })?;
    let nom = o.nom_accessible();
    verifier(nom.starts_with("deploy@serveur-web, connexion SSH"), || {
        format!("nom accessible « {nom} »")
    })?;
    taper(&o, "exit");
    attendre_genre(&o, Genre::Aucun)
}

fn indiquer_faux(b: &Banc) -> Resultat {
    let o = b.onglet_ssh()?;
    b.p.appliquer_config(Ok(config(false, &[])));
    let r = (|| {
        attendre_genre(&o, Genre::Aucun)?;
        let l = etiquette(&b.f, &o).ok_or("étiquette introuvable")?;
        verifier(!l.text().contains('⇄'), || {
            format!("étiquette « {} »", l.text())
        })?;
        verifier(classes_mode(&l).is_empty(), || {
            format!("classes {:?}", classes_mode(&l))
        })?;
        let nom = o.nom_accessible();
        verifier(!nom.contains("SSH"), || format!("nom accessible « {nom} »"))
    })();
    b.p.appliquer_config(Ok(config(true, &[])));
    r?;
    // Réactivé : la marque revient sans attendre de nouveau message du fond.
    attendre_genre(&o, Genre::Ssh)?;
    taper(&o, "exit");
    attendre_genre(&o, Genre::Aucun)
}

fn couleurs_theme(b: &Banc) -> Resultat {
    let sombre = Config {
        theme: ThemeChoix::ContrasteSombre,
        ..config(true, &[])
    };
    b.p.appliquer_config(Ok(sombre));
    patienter(Duration::from_millis(300));
    let css_sombre = mode::css_actuel();
    let c_sombre = mode::couleurs_actuelles().ok_or("pas de couleurs de mode")?;
    let barre = mode::couleur_barre(Some(b.f.carnet().upcast_ref()), &theme_contraste_sombre());
    verifier(
        c_sombre == couleurs_modes(&theme_contraste_sombre(), barre),
        || "couleurs du thème sombre non conformes à couleurs_modes".into(),
    )?;
    let clair = Config {
        theme: ThemeChoix::Clair,
        ..config(true, &[])
    };
    b.p.appliquer_config(Ok(clair));
    let change = attendre(DELAI, || mode::css_actuel() != css_sombre);
    let c_clair = mode::couleurs_actuelles().ok_or("pas de couleurs de mode")?;
    let barre = mode::couleur_barre(Some(b.f.carnet().upcast_ref()), &theme_clair());
    let css = mode::css_actuel();
    b.p.appliquer_config(Ok(config(true, &[])));
    verifier(change, || "le CSS des modes n'a pas changé".into())?;
    verifier(c_clair == couleurs_modes(&theme_clair(), barre), || {
        format!("couleurs du thème clair non conformes ({c_clair:?}, barre {barre})")
    })?;
    // GTK relit le CSS chargé en `rgb(r,g,b)`.
    let f = c_clair.ssh.fond;
    let ssh = format!("background-color: rgb({},{},{})", f.r, f.g, f.b);
    verifier(css.contains(&ssh), || {
        format!("couleur SSH {f} absente du CSS : {css}")
    })
}

fn mode_suit_detache(b: &Banc) -> Resultat {
    let o = b.nouvel_onglet()?;
    taper(&o, &b.programme("faux-root"));
    attendre_genre(&o, Genre::Root)?;
    b.f.detacher_onglet(o.terminal().id());
    let ok = attendre(DELAI, || {
        fenetre_de(&b.p, &o).is_some_and(|g| g.fenetre() != b.f.fenetre())
    });
    verifier(ok, || "onglet non détaché".into())?;
    let g = fenetre_de(&b.p, &o).ok_or("fenêtre de l'onglet détaché")?;
    let t = titre_fenetre(&g);
    verifier(t.starts_with("ROOT · "), || {
        format!("titre de la nouvelle fenêtre « {t} »")
    })?;
    verifier(o.widget().has_css_class("cadre-root"), || {
        "cadre perdu au détachement".into()
    })?;
    let l = etiquette(&g, &o).ok_or("étiquette introuvable")?;
    verifier(classes_mode(&l) == ["mode-root"], || {
        format!("classes {:?}", classes_mode(&l))
    })?;
    taper(&o, "exit");
    attendre_genre(&o, Genre::Aucun)
}

fn annonces_du_mode(b: &Banc) -> Resultat {
    pupitre::commandes::forcer_fenetre_active(true);
    let r = (|| {
        let o = b.nouvel_onglet()?;
        let avant = o.annonces().len();
        taper(&o, &b.programme("faux-root"));
        attendre_genre(&o, Genre::Root)?;
        taper(&o, "exit");
        attendre_genre(&o, Genre::Aucun)?;
        let a = o.annonces();
        let nouvelles: Vec<&String> = a.iter().skip(avant).filter(|t| t.contains("oot")).collect();
        verifier(
            nouvelles.iter().map(|t| t.as_str()).collect::<Vec<_>>() == ["Root", "Fin de root"],
            || format!("annonces {a:?}"),
        )?;
        // Un onglet en arrière-plan qui change de mode n'annonce rien.
        let fond = b.nouvel_onglet()?;
        let autre = b.nouvel_onglet()?;
        verifier(
            b.f.onglet_actif().is_some_and(|c| Rc::ptr_eq(&c, &autre)),
            || "l'autre onglet devrait être actif".into(),
        )?;
        let n = fond.annonces().len();
        taper(&fond, &b.programme("faux-root"));
        attendre_genre(&fond, Genre::Root)?;
        taper(&fond, "exit");
        attendre_genre(&fond, Genre::Aucun)?;
        verifier(fond.annonces().len() == n, || {
            format!("annonces en arrière-plan : {:?}", fond.annonces())
        })
    })();
    pupitre::commandes::forcer_fenetre_active(false);
    r
}

/// Annonces de mode (root, SSH) parmi celles d'un onglet.
fn annonces_de_mode(o: &Onglet) -> Vec<String> {
    o.annonces()
        .into_iter()
        .filter(|t| t.contains("oot") || t.contains("SSH"))
        .collect()
}

/// `indiquer` coupé puis rétabli (réglages relus) : l'affichage suit, sans annonce (« Fin de
/// root » alors que l'onglet est toujours root serait faux).
fn indiquer_sans_annonce(b: &Banc) -> Resultat {
    pupitre::commandes::forcer_fenetre_active(true);
    let r = (|| {
        let o = b.nouvel_onglet()?;
        taper(&o, &b.programme("faux-root"));
        attendre_genre(&o, Genre::Root)?;
        let n = o.annonces().len();
        b.p.appliquer_config(Ok(config(false, &[])));
        attendre_genre(&o, Genre::Aucun)?;
        b.p.appliquer_config(Ok(config(true, &[])));
        attendre_genre(&o, Genre::Root)?;
        let nouvelles: Vec<String> = o.annonces().into_iter().skip(n).collect();
        verifier(nouvelles.is_empty(), || {
            format!("annonces au changement de réglage : {nouvelles:?}")
        })?;
        taper(&o, "exit");
        attendre_genre(&o, Genre::Aucun)
    })();
    b.p.appliquer_config(Ok(config(true, &[])));
    pupitre::commandes::forcer_fenetre_active(false);
    r
}

/// Reprise (une seconde interface rattache les sessions, comme après un plantage) de deux
/// onglets SSH à l'invite root du serveur, l'un en arrière-plan (terminal non affiché),
/// l'autre affiché : tous deux reviennent ROOT, et l'onglet affiché n'annonce rien.
fn reprise_root_distant(b: &Banc, socket: &Path) -> Resultat {
    let fond = b.onglet_ssh()?;
    taper(&fond, "printf 'root@srv:~# '");
    attendre_genre(&fond, Genre::Root)?;
    let o = b.onglet_ssh()?;
    taper(&o, "printf 'root@srv:~# '");
    attendre_genre(&o, Genre::Root)?;
    pupitre::commandes::forcer_fenetre_active(true);
    let app = gtk::Application::builder()
        .application_id("fr.pupitre.TestModeReprise")
        .flags(gtk::gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.register(gtk::gio::Cancellable::NONE)
        .map_err(|e| e.to_string())?;
    let reprise = Pupitre::demarrer(&app, socket.to_path_buf(), config(true, &[]));
    let r = (|| {
        let trouve = |id| {
            reprise
                .fenetres()
                .into_iter()
                .find_map(|f| f.onglets().into_iter().find(|x| x.terminal().id() == id))
        };
        let (id_fond, id) = (fond.terminal().id(), o.terminal().id());
        verifier(
            attendre(DELAI, || trouve(id_fond).is_some() && trouve(id).is_some()),
            || "onglets non restaurés par la reprise".into(),
        )?;
        let rf = trouve(id_fond).ok_or("onglet restauré introuvable")?;
        let r = trouve(id).ok_or("onglet restauré introuvable")?;
        let f = fenetre_de(&reprise, &r).ok_or("fenêtre de la reprise")?;
        verifier(f.onglet_actif().is_some_and(|c| Rc::ptr_eq(&c, &r)), || {
            "le dernier onglet repris devrait être affiché".into()
        })?;
        attendre_genre(&r, Genre::Root)?;
        attendre_genre(&rf, Genre::Root)?;
        verifier(r.mode().root_distant && rf.mode().root_distant, || {
            format!("{:?} / {:?}", r.mode(), rf.mode())
        })?;
        // Le mode est rétabli en silence, même après le calme qui suit le rejeu.
        patienter(Duration::from_millis(800));
        verifier(
            r.mode().genre == Genre::Root && rf.mode().genre == Genre::Root,
            || {
                format!(
                    "ROOT perdu après la reprise : {:?} / {:?}",
                    r.mode(),
                    rf.mode()
                )
            },
        )?;
        let a = annonces_de_mode(&r);
        verifier(a.is_empty(), || {
            format!("annonces pendant la reprise : {a:?}")
        })?;
        // Une fois la reprise finie, les changements de mode sont de nouveau annoncés.
        taper(&r, "printf 'deploy@srv:~$ '");
        attendre_genre(&r, Genre::Ssh)?;
        let a = annonces_de_mode(&r);
        verifier(a == ["Fin de root"], || {
            format!("annonces après la reprise : {a:?}")
        })?;
        // L'onglet de l'arrière-plan, affiché, reste ROOT une fois le rejeu lu par VTE.
        f.carnet()
            .set_current_page(f.carnet().page_num(&rf.widget()));
        verifier(
            attendre(DELAI, || texte(&rf).contains("root@srv:~# ")),
            || format!("rejeu jamais lu : {:?}", texte(&rf)),
        )?;
        patienter(Duration::from_millis(800));
        verifier(rf.mode().genre == Genre::Root, || {
            format!("ROOT perdu à l'affichage : {:?}", rf.mode())
        })?;
        let a = annonces_de_mode(&rf);
        verifier(a.is_empty(), || format!("annonces à l'affichage : {a:?}"))
    })();
    pupitre::commandes::forcer_fenetre_active(false);
    for g in reprise.fenetres() {
        g.fenetre().destroy();
    }
    drop(reprise);
    r?;
    for x in [&o, &fond] {
        taper(x, "exit");
        attendre_genre(x, Genre::Aucun)?;
    }
    Ok(())
}

fn onglet_ia(b: &Banc) -> Resultat {
    pupitre::commandes::forcer_fenetre_active(true);
    let r = (|| {
        let o = b.nouvel_onglet()?;
        taper(&o, &b.programme("claude"));
        attendre_genre(&o, Genre::Ia)?;
        let l = etiquette(&b.f, &o).ok_or("étiquette introuvable")?;
        verifier(l.text() == "✦ IA · Claude Code", || {
            format!("étiquette « {} »", l.text())
        })?;
        verifier(classes_mode(&l) == ["mode-ia"], || {
            format!("classes {:?}", classes_mode(&l))
        })?;
        taper(&o, "");
        attendre_genre(&o, Genre::Aucun)?;
        let n = o.annonces().len();
        executer(&o, "echo apres-ia", "apres-ia");
        patienter(Duration::from_millis(500));
        let nouvelles: Vec<String> = o
            .annonces()
            .into_iter()
            .skip(n)
            .filter(|t| t.contains("onversation"))
            .collect();
        verifier(nouvelles.is_empty(), || {
            format!("annonces ajoutées : {nouvelles:?}")
        })
    })();
    pupitre::commandes::forcer_fenetre_active(false);
    r
}

fn annonces_ia(b: &Banc) -> Resultat {
    pupitre::commandes::forcer_fenetre_active(true);
    let ia = |o: &Onglet| -> Vec<String> {
        o.annonces()
            .into_iter()
            .filter(|t| t.contains("onversation"))
            .collect()
    };
    let r = (|| {
        let o = b.nouvel_onglet()?;
        taper(&o, &b.programme("claude"));
        attendre_genre(&o, Genre::Ia)?;
        taper(&o, "");
        attendre_genre(&o, Genre::Aucun)?;
        let a = ia(&o);
        verifier(
            a == [
                "Conversation avec Claude Code",
                "Fin de la conversation avec Claude Code",
            ],
            || format!("annonces {a:?}"),
        )?;
        // Un onglet en arrière-plan n'annonce rien.
        let fond = b.nouvel_onglet()?;
        let _autre = b.nouvel_onglet()?;
        taper(&fond, &b.programme("claude"));
        attendre_genre(&fond, Genre::Ia)?;
        taper(&fond, "");
        attendre_genre(&fond, Genre::Aucun)?;
        verifier(ia(&fond).is_empty(), || {
            format!("annonces en arrière-plan : {:?}", ia(&fond))
        })
    })();
    pupitre::commandes::forcer_fenetre_active(false);
    r
}

/// Reprise d'un onglet IA : l'étiquette revient, sans annonce.
fn reprise_ia(b: &Banc, socket: &Path) -> Resultat {
    let o = b.nouvel_onglet()?;
    taper(&o, &b.programme("claude"));
    attendre_genre(&o, Genre::Ia)?;
    pupitre::commandes::forcer_fenetre_active(true);
    let app = gtk::Application::builder()
        .application_id("fr.pupitre.TestModeRepriseIa")
        .flags(gtk::gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.register(gtk::gio::Cancellable::NONE)
        .map_err(|e| e.to_string())?;
    let reprise = Pupitre::demarrer(&app, socket.to_path_buf(), config(true, &[]));
    let r = (|| {
        let id = o.terminal().id();
        let trouve = || {
            reprise
                .fenetres()
                .into_iter()
                .find_map(|f| f.onglets().into_iter().find(|x| x.terminal().id() == id))
        };
        verifier(attendre(DELAI, || trouve().is_some()), || {
            "onglet non restauré par la reprise".into()
        })?;
        let r = trouve().ok_or("onglet restauré introuvable")?;
        attendre_genre(&r, Genre::Ia)?;
        patienter(Duration::from_millis(800));
        let f = fenetre_de(&reprise, &r).ok_or("fenêtre de la reprise")?;
        let l = etiquette(&f, &r).ok_or("étiquette introuvable")?;
        verifier(l.text() == "✦ IA · Claude Code", || {
            format!("étiquette « {} »", l.text())
        })?;
        let a: Vec<String> = r
            .annonces()
            .into_iter()
            .filter(|t| t.contains("onversation"))
            .collect();
        verifier(a.is_empty(), || {
            format!("annonces pendant la reprise : {a:?}")
        })
    })();
    pupitre::commandes::forcer_fenetre_active(false);
    for g in reprise.fenetres() {
        g.fenetre().destroy();
    }
    drop(reprise);
    r?;
    taper(&o, "");
    attendre_genre(&o, Genre::Aucun)
}
