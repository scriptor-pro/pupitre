// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests graphiques du clavier, du zoom, de la recherche, de la copie, des liens et de la
//! cloche (Task 11). Lancés par `scripts/test-x11.sh` et `scripts/test-wayland.sh`.
//!
//! Les raccourcis passent par `traiter_touche` (même chemin que les vraies frappes) ; sous
//! X11, de vraies frappes sont aussi envoyées par xdotool (disposition QWERTY : Xvfb
//! ignore ici tout changement de disposition ; la fr dvorak est couverte par les tests
//! unitaires de `raccourcis`, avec les symboles du fichier de disposition du système).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod commun;

use commun::*;
use gtk::gdk;
use gtk::glib;
use gtk::prelude::*;
use pupitre::clavier::BandeauClavier;
use pupitre::fenetre::{FenetrePupitre, Onglet, Pupitre};
use pupitre::polices::{dossier_polices, enregistrer_polices_embarquees};
use pupitre_config::Config;
use std::cell::RefCell;
use std::process::Command;
use std::rc::Rc;
use std::time::Duration;
use vte4::prelude::*;

const NOM_APPLI: &str = "pupitre-test-clavier";
const CTRL: gdk::ModifierType = gdk::ModifierType::CONTROL_MASK;
const CTRL_MAJ: gdk::ModifierType =
    gdk::ModifierType::CONTROL_MASK.union(gdk::ModifierType::SHIFT_MASK);

fn main() {
    if !actives() {
        return;
    }
    bus_prive();
    compiler();
    let _perso = isoler_dossiers();
    let x11 = std::env::var("GDK_BACKEND").is_ok_and(|b| b == "x11");
    glib::set_prgname(Some(NOM_APPLI));
    glib::set_application_name(NOM_APPLI);
    assert!(enregistrer_polices_embarquees(&dossier_polices().unwrap()));
    gtk::init().unwrap();

    let dossier = tempfile::tempdir().unwrap();
    let app = gtk::Application::builder()
        .application_id("fr.pupitre.TestClavier")
        .flags(gtk::gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.register(gtk::gio::Cancellable::NONE).unwrap();
    let p = Pupitre::demarrer(
        &app,
        dossier.path().join("pupitre/fond.sock"),
        Config::default(),
    );
    let pret = attendre(Duration::from_secs(10), || {
        p.fenetres().first().is_some_and(|f| {
            f.onglets()
                .first()
                .is_some_and(|o| o.terminal().terminal().is_mapped())
        })
    });
    assert!(pret, "pas de fenêtre au démarrage");
    let f = p.fenetres()[0].clone();

    let mut ex = Executeur::new();
    ex.lancer("zoom_jusqu_a_200", || zoom(&f));
    ex.lancer("alt_chiffre_change_d_onglet", || alt_chiffre(&f));
    if x11 {
        ex.lancer("vraies_frappes", || vraies_frappes(&f));
    } else {
        println!("test vraies_frappes ... ignoré (xdotool : X11 seulement)");
    }
    ex.lancer("onglet_suivant_et_precedent", || suivant_precedent(&f));
    ex.lancer("recherche_trouve_le_texte", || recherche(&f));
    ex.lancer("copier_met_la_selection_dans_le_presse_papiers", || {
        copier(&f)
    });
    ex.lancer("recherche_laisse_le_presse_papiers", || {
        recherche_sans_copie(&f)
    });
    if x11 {
        ex.lancer("selection_a_la_souris_copiee", || selection_souris(&f));
    } else {
        println!("test selection_a_la_souris_copiee ... ignoré (xdotool : X11 seulement)");
    }
    ex.lancer("coller_envoie_au_shell", || coller(&f));
    if x11 {
        ex.lancer("couper_dans_la_commande", || couper(&f));
    } else {
        println!("test couper_dans_la_commande ... ignoré (xdotool : X11 seulement)");
    }
    ex.lancer("couper_hors_commande_refuse", || couper_hors_commande(&f));
    ex.lancer("menu_contextuel_du_terminal", || menu_contextuel(&f));
    ex.lancer("cloches_rapprochees_limitees", || cloches(&f));
    ex.lancer("lien_non_ouvert_sans_ctrl", || lien(&f));
    ex.lancer("animations_reduites", || animations_reduites(&f));
    ex.lancer("plein_ecran", || plein_ecran(&f));
    ex.lancer("bandeau_place_et_texte", || bandeau_place(&p, &f, x11));
    ex.lancer("bandeau_masque", || bandeau_masque(&p, &f));
    ex.lancer("une_annonce_par_changement", || annonce_unique(&p, &f));
    ex.lancer("pas_d_annonce_sans_disposition_connue", || {
        pas_d_annonce_au_debut(&p)
    });
    ex.lancer("un_indicateur_par_fenetre", || bandeau_par_fenetre(&p, &f));
    ex.lancer("bandeau_non_focalisable", || {
        bandeau_non_focalisable(&p, &f)
    });
    ex.lancer("raccourcis_modifiables", || raccourcis_modifiables(&p, &f));
    fermer_sessions(&dossier.path().join("pupitre/fond.sock"));
    ex.conclure();
}

fn actif(f: &FenetrePupitre) -> Rc<Onglet> {
    f.onglet_actif().unwrap()
}

fn texte(o: &Onglet) -> String {
    o.terminal()
        .terminal()
        .text_format(vte4::Format::Text)
        .map(|s| s.to_string())
        .unwrap_or_default()
}

fn executer(o: &Onglet, commande: &str, motif: &str) -> bool {
    o.terminal()
        .terminal()
        .feed_child(format!("{commande}\n").as_bytes());
    attendre(Duration::from_secs(10), || texte(o).contains(motif))
}

fn touche(f: &FenetrePupitre, t: gdk::Key, code: u32, m: gdk::ModifierType) -> bool {
    let r = f.traiter_touche(t, code, m);
    patienter(Duration::from_millis(50));
    r
}

fn zoom(f: &FenetrePupitre) -> Resultat {
    let t = actif(f).terminal().terminal().clone();
    for _ in 0..20 {
        touche(f, gdk::Key::plus, 21, CTRL);
    }
    verifier((t.font_scale() - 2.0).abs() < 1e-9, || {
        format!("après 20 × Ctrl+plus : {}", t.font_scale())
    })?;
    touche(f, gdk::Key::_0, 19, CTRL);
    verifier((t.font_scale() - 1.0).abs() < 1e-9, || {
        format!("après Ctrl+0 : {}", t.font_scale())
    })?;
    for _ in 0..20 {
        touche(f, gdk::Key::minus, 20, CTRL);
    }
    verifier((t.font_scale() - 0.5).abs() < 1e-9, || {
        format!("après 20 × Ctrl+moins : {}", t.font_scale())
    })?;
    touche(f, gdk::Key::_0, 19, CTRL);
    Ok(())
}

fn ouvrir_onglets(f: &FenetrePupitre, n: usize) -> Resultat {
    while f.onglets().len() < n {
        let avant = f.onglets().len();
        touche(f, gdk::Key::T, 28, CTRL_MAJ);
        let ok = attendre(Duration::from_secs(10), || f.onglets().len() == avant + 1);
        verifier(ok, || "Ctrl+Maj+T n'a pas ouvert d'onglet".into())?;
    }
    Ok(())
}

fn indice_actif(f: &FenetrePupitre) -> usize {
    let a = actif(f);
    f.onglets().iter().position(|o| Rc::ptr_eq(o, &a)).unwrap()
}

fn alt_chiffre(f: &FenetrePupitre) -> Resultat {
    ouvrir_onglets(f, 3)?;
    // fr dvorak : la touche « 2 » donne « / » sans Maj.
    touche(f, gdk::Key::slash, 11, gdk::ModifierType::ALT_MASK);
    verifier(indice_actif(f) == 1, || {
        format!("onglet {}", indice_actif(f) + 1)
    })?;
    touche(f, gdk::Key::_1, 10, gdk::ModifierType::ALT_MASK);
    verifier(indice_actif(f) == 0, || {
        format!("onglet {}", indice_actif(f) + 1)
    })?;
    // Alt+9 au-delà du nombre d'onglets : rien ne change, rien ne casse.
    touche(f, gdk::Key::parenright, 18, gdk::ModifierType::ALT_MASK);
    verifier(indice_actif(f) == 0, || "Alt+9 a changé d'onglet".into())
}

/// Vraies frappes (XTEST) : chemin complet contrôleur de la fenêtre → raccourci.
fn vraies_frappes(f: &FenetrePupitre) -> Resultat {
    let xdotool = |args: &[&str]| {
        Command::new("xdotool")
            .args(args)
            .status()
            .is_ok_and(|s| s.success())
    };
    f.fenetre().present();
    patienter(Duration::from_millis(300));
    verifier(xdotool(&["key", "alt+3"]), || "xdotool".into())?;
    let ok = attendre(Duration::from_secs(3), || indice_actif(f) == 2);
    verifier(ok, || format!("Alt+3 → onglet {}", indice_actif(f) + 1))?;
    let avant = f.onglets().len();
    verifier(xdotool(&["key", "ctrl+shift+t"]), || "xdotool".into())?;
    let ok = attendre(Duration::from_secs(10), || f.onglets().len() == avant + 1);
    verifier(ok, || "Ctrl+Maj+T (vraie frappe) sans effet".into())?;
    touche(f, gdk::Key::W, 25, CTRL_MAJ);
    attendre(Duration::from_secs(5), || f.onglets().len() == avant);
    Ok(())
}

fn suivant_precedent(f: &FenetrePupitre) -> Resultat {
    ouvrir_onglets(f, 3)?;
    touche(f, gdk::Key::_1, 10, gdk::ModifierType::ALT_MASK);
    touche(f, gdk::Key::Page_Down, 117, CTRL);
    verifier(indice_actif(f) == 1, || {
        format!("suivant → {}", indice_actif(f) + 1)
    })?;
    touche(f, gdk::Key::Page_Up, 112, CTRL);
    touche(f, gdk::Key::Page_Up, 112, CTRL);
    // Du premier onglet, « précédent » revient au dernier.
    verifier(indice_actif(f) == f.onglets().len() - 1, || {
        format!("précédent depuis le premier → {}", indice_actif(f) + 1)
    })
}

fn recherche(f: &FenetrePupitre) -> Resultat {
    touche(f, gdk::Key::_1, 10, gdk::ModifierType::ALT_MASK);
    let o = actif(f);
    let t = o.terminal().terminal().clone();
    verifier(executer(&o, "echo aig''uille", "aiguille"), || {
        format!("echo sans résultat : {:?}", texte(&o))
    })?;
    touche(f, gdk::Key::F, 41, CTRL_MAJ);
    verifier(f.recherche_ouverte(), || "barre de recherche fermée".into())?;
    let entree = f.entree_recherche();
    // Focus de la fenêtre (la fenêtre peut être inactive sous un compositeur sans écran).
    let focus = GtkWindowExt::focus(f.fenetre());
    verifier(
        focus
            .as_ref()
            .is_some_and(|w| w == entree.upcast_ref::<gtk::Widget>() || w.is_ancestor(&entree)),
        || format!("focus sur {:?}", focus.map(|w| w.type_().name())),
    )?;
    entree.set_text("aiguille");
    entree.emit_by_name::<()>("activate", &[]);
    patienter(Duration::from_millis(200));
    verifier(t.has_selection(), || "« aiguille » non trouvé".into())?;
    // Expression régulière invalide : signalée, sans plantage.
    f.recherche_expression_reguliere(true);
    entree.set_text("aig(");
    patienter(Duration::from_millis(200));
    verifier(entree.has_css_class("error"), || {
        "erreur non signalée".into()
    })?;
    // Seule occurrence déjà sélectionnée : VTE en chercherait une autre. On repart de zéro.
    t.unselect_all();
    entree.set_text("ai.u+ille");
    entree.emit_by_name::<()>("activate", &[]);
    patienter(Duration::from_millis(200));
    verifier(!entree.has_css_class("error") && t.has_selection(), || {
        format!(
            "expression régulière valide : erreur={} sélection={} infobulle={:?}",
            entree.has_css_class("error"),
            t.has_selection(),
            entree.tooltip_text()
        )
    })?;
    f.recherche_expression_reguliere(false);
    // Rien trouvé : dit à l'utilisateur (et au lecteur d'écran).
    entree.set_text("introuvable-xyz");
    entree.emit_by_name::<()>("activate", &[]);
    patienter(Duration::from_millis(200));
    verifier(f.etat_recherche() == "Aucun résultat", || {
        format!("état « {} »", f.etat_recherche())
    })?;
    entree.set_text("aiguille");
    entree.emit_by_name::<()>("activate", &[]);
    patienter(Duration::from_millis(200));
    verifier(f.etat_recherche().is_empty(), || {
        format!("état resté « {} »", f.etat_recherche())
    })?;
    // Échap ferme et rend le focus au terminal.
    f.fermer_recherche();
    patienter(Duration::from_millis(200));
    let focus = GtkWindowExt::focus(f.fenetre());
    verifier(
        !f.recherche_ouverte() && focus.as_ref() == Some(t.upcast_ref::<gtk::Widget>()),
        || {
            format!(
                "Échap : barre ouverte ou focus sur {:?}",
                focus.map(|w| w.type_().name())
            )
        },
    )
}

fn copier(f: &FenetrePupitre) -> Resultat {
    let o = actif(f);
    let t = o.terminal().terminal().clone();
    verifier(executer(&o, "echo copie-$((7*6))", "copie-42"), || {
        "echo".into()
    })?;
    t.select_all();
    touche(f, gdk::Key::C, 54, CTRL_MAJ);
    let lu: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let l = lu.clone();
    t.clipboard()
        .read_text_async(gtk::gio::Cancellable::NONE, move |r| {
            *l.borrow_mut() = Some(r.ok().flatten().map(|s| s.to_string()).unwrap_or_default());
        });
    attendre(Duration::from_secs(3), || lu.borrow().is_some());
    let contenu = lu.borrow().clone().unwrap_or_default();
    t.unselect_all();
    verifier(contenu.contains("copie-42"), || {
        format!("presse-papiers : {contenu:?}")
    })
}

/// Contenu texte du presse-papiers (vide si illisible).
fn lire_presse_papiers(t: &vte4::Terminal) -> String {
    let lu: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let l = lu.clone();
    t.clipboard()
        .read_text_async(gtk::gio::Cancellable::NONE, move |r| {
            *l.borrow_mut() = Some(r.ok().flatten().map(|s| s.to_string()).unwrap_or_default());
        });
    attendre(Duration::from_secs(3), || lu.borrow().is_some());
    let contenu = lu.borrow().clone().unwrap_or_default();
    contenu
}

/// La recherche sélectionne ce qu'elle trouve : cela ne doit pas remplacer le presse-papiers.
fn recherche_sans_copie(f: &FenetrePupitre) -> Resultat {
    let o = actif(f);
    let t = o.terminal().terminal().clone();
    t.clipboard().set_text("temoin-recherche");
    verifier(
        executer(&o, "echo trouvaille-$((3*3))", "trouvaille-9"),
        || "echo".into(),
    )?;
    touche(f, gdk::Key::F, 41, CTRL_MAJ);
    let entree = f.entree_recherche();
    entree.set_text("trouvaille-9");
    entree.emit_by_name::<()>("activate", &[]);
    let selection = attendre(Duration::from_secs(3), || {
        if !t.has_selection() {
            entree.emit_by_name::<()>("activate", &[]);
        }
        t.has_selection()
    });
    f.fermer_recherche();
    t.unselect_all();
    let contenu = lire_presse_papiers(&t);
    verifier(selection, || "la recherche n'a rien sélectionné".into())?;
    verifier(contenu == "temoin-recherche", || {
        format!("presse-papiers remplacé par la recherche : {contenu:?}")
    })
}

/// Vrai glisser de la souris sur tout le terminal (xdotool) : avec `copie_selection`, le
/// texte sélectionné arrive dans le presse-papiers ; sans, le presse-papiers ne change pas.
fn selection_souris(f: &FenetrePupitre) -> Resultat {
    let xdotool = |args: &[&str]| {
        Command::new("xdotool")
            .args(args)
            .status()
            .is_ok_and(|s| s.success())
    };
    let o = actif(f);
    let t = o.terminal().terminal().clone();
    verifier(executer(&o, "echo souris-$((8*8))", "souris-64"), || {
        "echo".into()
    })?;
    f.fenetre().present();
    patienter(Duration::from_millis(300));
    let racine = t.root().ok_or("terminal sans fenêtre")?;
    let haut = t
        .compute_point(&racine, &gtk::graphene::Point::new(2.0, 2.0))
        .ok_or("position du terminal")?;
    let bas = t
        .compute_point(
            &racine,
            &gtk::graphene::Point::new(t.width() as f32 - 2.0, t.height() as f32 - 2.0),
        )
        .ok_or("position du terminal")?;
    let glisser = || {
        let (x0, y0) = (haut.x().round().to_string(), haut.y().round().to_string());
        let (x1, y1) = (bas.x().round().to_string(), bas.y().round().to_string());
        let pid = std::process::id().to_string();
        let fenetre = Command::new("xdotool")
            .args(["search", "--onlyvisible", "--pid", &pid])
            .output()
            .ok()
            .and_then(|s| String::from_utf8(s.stdout).ok())
            .and_then(|s| s.lines().next().map(str::to_owned))
            .unwrap_or_default();
        xdotool(&["mousemove", "--window", &fenetre, &x0, &y0])
            && xdotool(&["mousedown", "1"])
            && xdotool(&["mousemove", "--window", &fenetre, &x1, &y1])
            && xdotool(&["mouseup", "1"])
    };

    t.clipboard().set_text("temoin-souris");
    verifier(glisser(), || "xdotool".into())?;
    let ok = attendre(Duration::from_secs(3), || {
        lire_presse_papiers(&t).contains("souris-64")
    });
    let contenu = lire_presse_papiers(&t);
    t.unselect_all();
    verifier(ok, || format!("sélection non copiée : {contenu:?}"))?;

    // Un simple clic ne recopie pas une sélection restée affichée (ex. celle d'une
    // recherche), même quand un programme capte la souris (tmux, vim) : VTE ne l'efface
    // alors pas, et le clic va au programme.
    let cliquer = || {
        let (x, y) = (
            ((haut.x() + bas.x()) / 2.0).round().to_string(),
            ((haut.y() + bas.y()) / 2.0).round().to_string(),
        );
        let pid = std::process::id().to_string();
        let fenetre = Command::new("xdotool")
            .args(["search", "--onlyvisible", "--pid", &pid])
            .output()
            .ok()
            .and_then(|s| String::from_utf8(s.stdout).ok())
            .and_then(|s| s.lines().next().map(str::to_owned))
            .unwrap_or_default();
        xdotool(&["mousemove", "--window", &fenetre, &x, &y]) && xdotool(&["click", "1"])
    };
    o.terminal().on_output(b"\x1b[?1000h");
    patienter(Duration::from_millis(300));
    t.select_all();
    t.clipboard().set_text("temoin-clic");
    let res = (|| {
        verifier(cliquer(), || "xdotool".into())?;
        patienter(Duration::from_millis(500));
        let contenu = lire_presse_papiers(&t);
        verifier(contenu == "temoin-clic", || {
            format!("un simple clic a recopié la sélection : {contenu:?}")
        })
    })();
    o.terminal().on_output(b"\x1b[?1000l");
    // La sortie est passée à VTE un peu plus tard : laisser le mode souris se refermer.
    patienter(Duration::from_millis(300));
    t.unselect_all();
    res?;

    o.terminal().appliquer(
        &Config {
            copie_selection: false,
            ..Config::default()
        },
        &pupitre_config::theme_sombre(),
    );
    t.clipboard().set_text("temoin-souris");
    let res = (|| {
        verifier(glisser(), || "xdotool".into())?;
        patienter(Duration::from_millis(500));
        let selection = t.has_selection();
        let contenu = lire_presse_papiers(&t);
        verifier(selection, || "le glisser n'a rien sélectionné".into())?;
        verifier(contenu == "temoin-souris", || {
            format!("copie malgré copie_selection = false : {contenu:?}")
        })
    })();
    t.unselect_all();
    o.terminal()
        .appliquer(&Config::default(), &pupitre_config::theme_sombre());
    res
}

fn coller(f: &FenetrePupitre) -> Resultat {
    let o = actif(f);
    let t = o.terminal().terminal().clone();
    t.clipboard().set_text("echo colle-$((5*5))");
    touche(f, gdk::Key::V, 55, CTRL_MAJ);
    patienter(Duration::from_millis(300));
    t.feed_child(b"\n");
    let ok = attendre(Duration::from_secs(10), || texte(&o).contains("colle-25"));
    verifier(ok, || {
        format!("collage non reçu par le shell : {:?}", texte(&o))
    })
}

/// Sélectionne la seule occurrence de `motif` à l'écran, comme le fait la recherche.
fn selectionner(t: &vte4::Terminal, motif: &str) -> Resultat {
    const PCRE2_UTF: u32 = 0x0008_0000;
    const PCRE2_MULTILINE: u32 = 0x0000_0400;
    t.unselect_all();
    let re =
        vte4::Regex::for_search(motif, PCRE2_UTF | PCRE2_MULTILINE).map_err(|e| e.to_string())?;
    t.search_set_regex(Some(&re), 0);
    t.search_set_wrap_around(true);
    t.search_find_previous();
    patienter(Duration::from_millis(100));
    let sel = t
        .text_selected(vte4::Format::Text)
        .map(|s| s.to_string())
        .unwrap_or_default();
    t.search_set_regex(None, 0);
    verifier(sel == motif, || {
        format!("sélection {sel:?} au lieu de {motif:?}")
    })
}

/// Double-clic réel (xdotool) au milieu du mot `mot` de la ligne du curseur : VTE sélectionne
/// le mot. Cellules d'un caractère supposées.
fn double_clic_sur(t: &vte4::Terminal, mot: &str) -> Resultat {
    // Ligne de l'écran visible (les rangs de VTE comptent aussi l'historique).
    let ecran = t
        .text_format(vte4::Format::Text)
        .map(|s| s.to_string())
        .unwrap_or_default();
    let (ligne, texte_ligne) = ecran
        .lines()
        .enumerate()
        .filter(|(_, l)| l.contains(mot))
        .last()
        .map(|(i, l)| (i, l.to_string()))
        .ok_or("mot absent de l'écran")?;
    let octet = texte_ligne
        .find(mot)
        .ok_or("mot absent de la ligne du curseur")?;
    let col = texte_ligne[..octet].chars().count() as f64 + mot.chars().count() as f64 / 2.0;
    let (cw, ch) = (t.char_width() as f64, t.char_height() as f64);
    // Marges intérieures supposées égales de chaque côté.
    let mx = (t.width() as f64 - t.column_count() as f64 * cw) / 2.0;
    let my = (t.height() as f64 - t.row_count() as f64 * ch) / 2.0;
    let x = mx + col * cw;
    let y = my + (ligne as f64 + 0.5) * ch;
    let racine = t.root().ok_or("terminal sans fenêtre")?;
    let p = t
        .compute_point(&racine, &gtk::graphene::Point::new(x as f32, y as f32))
        .ok_or("position du terminal")?;
    let pid = std::process::id().to_string();
    let fenetre = Command::new("xdotool")
        .args(["search", "--onlyvisible", "--pid", &pid])
        .output()
        .ok()
        .and_then(|s| String::from_utf8(s.stdout).ok())
        .and_then(|s| s.lines().next().map(str::to_owned))
        .unwrap_or_default();
    // La fenêtre X inclut l'ombre des décorations côté client, hors du repère de la racine.
    let (dx, dy) = t
        .native()
        .map(|n| n.surface_transform())
        .unwrap_or((0.0, 0.0));
    let (px, py) = (
        (p.x() as f64 + dx).round().to_string(),
        (p.y() as f64 + dy).round().to_string(),
    );
    let ok = Command::new("xdotool")
        .args([
            "mousemove",
            "--window",
            &fenetre,
            &px,
            &py,
            "click",
            "--repeat",
            "2",
            "1",
        ])
        .status()
        .is_ok_and(|s| s.success());
    verifier(ok, || "xdotool".into())?;
    let ok = attendre(Duration::from_secs(2), || {
        t.text_selected(vte4::Format::Text)
            .is_some_and(|s| s == mot)
    });
    verifier(ok, || {
        format!(
            "sélection {:?} au lieu de {mot:?}",
            t.text_selected(vte4::Format::Text)
        )
    })
}

/// Couper un mot de la commande tapée, sélectionné au double-clic (curseur au milieu,
/// caractères accentués) : le presse-papiers le reçoit et le shell exécute la commande sans lui.
fn couper(f: &FenetrePupitre) -> Resultat {
    let o = actif(f);
    let t = o.terminal().terminal().clone();
    verifier(executer(&o, "clear; echo pret-$((3*3))", "pret-9"), || {
        "shell".into()
    })?;
    f.fenetre().present();
    t.feed_child("echo début é COUPÉ après fin".as_bytes());
    let ok = attendre(Duration::from_secs(5), || texte(&o).contains("après fin"));
    verifier(ok, || format!("saisie non affichée : {:?}", texte(&o)))?;
    // Curseur ramené de 4 caractères : il n'est plus en fin de ligne.
    t.feed_child(b"\x1b[D\x1b[D\x1b[D\x1b[D");
    patienter(Duration::from_millis(300));
    t.clipboard().set_text("temoin-couper");
    double_clic_sur(&t, "COUPÉ")?;
    WidgetExt::activate_action(f.fenetre(), "win.couper", None).map_err(|e| e.to_string())?;
    patienter(Duration::from_millis(300));
    let pp = lire_presse_papiers(&t);
    verifier(pp == "COUPÉ", || format!("presse-papiers : {pp:?}"))?;
    t.feed_child(b"\n");
    let ok = attendre(Duration::from_secs(5), || {
        texte(&o).contains("\ndébut é après fin")
    });
    verifier(ok, || format!("commande après Couper : {:?}", texte(&o)))
}

/// Sélection dans la sortie d'une commande (pas dans la saisie) : rien n'est effacé ni copié.
fn couper_hors_commande(f: &FenetrePupitre) -> Resultat {
    let o = actif(f);
    let t = o.terminal().terminal().clone();
    verifier(
        executer(&o, "clear; echo sortie-$((4*4))-ICI", "sortie-16-ICI"),
        || "shell".into(),
    )?;
    t.clipboard().set_text("intact");
    t.feed_child(b"echo garde-tout");
    let ok = attendre(Duration::from_secs(5), || texte(&o).contains("garde-tout"));
    verifier(ok, || "saisie non affichée".into())?;
    selectionner(&t, "16-ICI")?;
    WidgetExt::activate_action(f.fenetre(), "win.couper", None).map_err(|e| e.to_string())?;
    patienter(Duration::from_millis(300));
    let pp = lire_presse_papiers(&t);
    verifier(pp == "intact", || format!("presse-papiers changé : {pp:?}"))?;
    t.unselect_all();
    t.feed_child(b"\n");
    let ok = attendre(Duration::from_secs(5), || {
        texte(&o).contains("\ngarde-tout")
    });
    verifier(ok, || format!("commande modifiée : {:?}", texte(&o)))
}

/// Le menu du clic droit propose Couper, Copier, Coller et Rechercher, reliés à des actions
/// qui existent dans la fenêtre.
fn menu_contextuel(f: &FenetrePupitre) -> Resultat {
    let o = actif(f);
    let menu = o
        .terminal()
        .terminal()
        .context_menu()
        .and_downcast::<gtk::PopoverMenu>()
        .ok_or("pas de menu contextuel")?;
    let modele = menu.menu_model().ok_or("menu sans modèle")?;
    let mut vus = Vec::new();
    for i in 0..modele.n_items() {
        let libelle = modele
            .item_attribute_value(i, "label", None)
            .and_then(|v| v.get::<String>())
            .unwrap_or_default();
        let action = modele
            .item_attribute_value(i, "action", None)
            .and_then(|v| v.get::<String>())
            .unwrap_or_default();
        let nom = action.strip_prefix("win.").unwrap_or(&action);
        verifier(f.fenetre().lookup_action(nom).is_some(), || {
            format!("« {libelle} » : action {action} absente")
        })?;
        vus.push(libelle);
    }
    verifier(
        vus == ["Couper", "Copier", "Coller", "Rechercher…"],
        || format!("entrées : {vus:?}"),
    )
}

fn cloches(f: &FenetrePupitre) -> Resultat {
    let o = actif(f);
    // Dix cloches d'un coup : un seul flash.
    let avant = o.terminal().nombre_flashs();
    o.terminal().on_output(&[7u8; 10]);
    patienter(Duration::from_millis(400));
    let n = o.terminal().nombre_flashs() - avant;
    verifier(n == 1, || format!("{n} flashs pour 10 cloches simultanées"))?;
    // Dix cloches étalées : jamais plus d'un flash par 350 ms (≤ 3 par seconde).
    let avant = o.terminal().nombre_flashs();
    let debut = std::time::Instant::now();
    for _ in 0..10 {
        o.terminal().on_output(b"\x07");
        patienter(Duration::from_millis(100));
    }
    let duree = debut.elapsed().as_millis() as u32;
    let n = o.terminal().nombre_flashs() - avant;
    let maximum = 1 + duree / 350;
    verifier((1..=maximum).contains(&n), || {
        format!("{n} flashs pour 10 cloches en {duree} ms (maximum {maximum})")
    })?;
    // Cloche dans un onglet en arrière-plan : indicateur ● (et texte accessible).
    let autre = f
        .onglets()
        .into_iter()
        .find(|x| !Rc::ptr_eq(x, &o))
        .ok_or("un seul onglet")?;
    autre.terminal().on_output(b"\x07");
    patienter(Duration::from_millis(100));
    verifier(autre.signale(), || {
        "pas d'indicateur sur l'onglet en arrière-plan".into()
    })?;
    verifier(autre.titre_affiche().starts_with("● "), || {
        format!("étiquette « {} »", autre.titre_affiche())
    })?;
    // L'onglet devenu actif perd son indicateur.
    let i = f
        .onglets()
        .iter()
        .position(|x| Rc::ptr_eq(x, &autre))
        .unwrap();
    let chiffre = gdk::Key::from_name((i + 1).to_string()).ok_or("touche")?;
    touche(f, chiffre, 10 + i as u32, gdk::ModifierType::ALT_MASK);
    verifier(!autre.signale(), || {
        "indicateur resté après activation".into()
    })
}

fn lien(f: &FenetrePupitre) -> Resultat {
    let o = actif(f);
    let ouverts: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let ou = ouverts.clone();
    o.terminal().definir_lanceur(Rc::new(move |uri: &str| {
        ou.borrow_mut().push(uri.to_string())
    }));
    let t = o.terminal().terminal().clone();
    o.terminal()
        .on_output(b"\x1b[2J\x1b[Hvoir https://exemple.org/page?x=1 ici\r\n");
    attendre(Duration::from_secs(3), || texte(&o).contains("exemple.org"));
    patienter(Duration::from_millis(200));
    let (cw, ch) = (t.char_width() as f64, t.char_height() as f64);
    // Milieu de la cellule du « e » de « exemple » (colonne 13), première ligne.
    let (x, y) = (13.5 * cw, 0.5 * ch);
    let ouvert = o.terminal().clic(x, y, gdk::ModifierType::empty());
    verifier(!ouvert && ouverts.borrow().is_empty(), || {
        format!("ouvert sans Ctrl : {:?}", ouverts.borrow())
    })?;
    let ouvert = o.terminal().clic(x, y, CTRL);
    verifier(
        ouvert && ouverts.borrow().as_slice() == ["https://exemple.org/page?x=1"],
        || format!("Ctrl+clic : {:?}", ouverts.borrow()),
    )?;
    // Ctrl+clic hors d'un lien : rien.
    let ouvert = o.terminal().clic(0.5 * cw, 0.5 * ch, CTRL);
    verifier(!ouvert && ouverts.borrow().len() == 1, || {
        "ouverture hors lien".into()
    })
}

fn animations_reduites(f: &FenetrePupitre) -> Resultat {
    let reglages = gtk::Settings::default().ok_or("pas de réglages GTK")?;
    let o = actif(f);
    // Même avec le clignotement demandé, le curseur reste fixe quand le bureau demande
    // moins d'animations.
    o.terminal().appliquer(
        &Config {
            curseur_clignote: true,
            ..Config::default()
        },
        &pupitre_config::theme_sombre(),
    );
    verifier(
        o.terminal().terminal().cursor_blink_mode() == vte4::CursorBlinkMode::On,
        || "clignotement demandé non appliqué".into(),
    )?;
    reglages.set_gtk_enable_animations(false);
    patienter(Duration::from_millis(100));
    let res = (|| {
        verifier(
            o.terminal().terminal().cursor_blink_mode() == vte4::CursorBlinkMode::Off,
            || "curseur clignotant malgré la réduction des animations".into(),
        )?;
        let avant = o.terminal().nombre_flashs();
        o.terminal().on_output(b"\x07");
        patienter(Duration::from_millis(400));
        verifier(o.terminal().nombre_flashs() == avant, || {
            "flash malgré la réduction".into()
        })?;
        verifier(o.signale(), || {
            "pas d'indicateur à la place du flash".into()
        })
    })();
    reglages.set_gtk_enable_animations(true);
    o.terminal()
        .appliquer(&Config::default(), &pupitre_config::theme_sombre());
    res
}

fn plein_ecran(f: &FenetrePupitre) -> Resultat {
    if std::env::var("GDK_BACKEND").is_ok_and(|b| b == "x11") {
        // Sous X11, le plein écran est accordé par le gestionnaire de fenêtres ; Xvfb n'en
        // a pas. Vérifié sous Wayland (Weston).
        println!("  (X11 sans gestionnaire de fenêtres : vérifié sous Wayland seulement)");
        return Ok(());
    }
    touche(f, gdk::Key::F11, 95, gdk::ModifierType::empty());
    let ok = attendre(Duration::from_secs(3), || f.fenetre().is_fullscreen());
    verifier(ok, || "F11 : pas de plein écran".into())?;
    touche(f, gdk::Key::F11, 95, gdk::ModifierType::empty());
    let ok = attendre(Duration::from_secs(3), || !f.fenetre().is_fullscreen());
    verifier(ok, || "F11 : plein écran non quitté".into())
}

const FR_DVORAK: &str = "French (Dvorak)";
const EN_US: &str = "English (US)";

/// L'indicateur de disposition est dans la barre d'onglets, à droite, juste avant le menu (il
/// n'occupe plus de ligne à lui ; le « + » suit le dernier onglet) ; par défaut il montre le drapeau, et la
/// variante quand la disposition n'est pas l'usuelle du pays ; son nom accessible est le nom
/// complet. Sans clavier (Weston sans écran), il est caché sans erreur.
fn bandeau_place(p: &Rc<Pupitre>, f: &FenetrePupitre, x11: bool) -> Resultat {
    let b = f.bandeau_clavier();
    let w = b.widget();
    let menu: gtk::Widget = f.bouton_menu().upcast();
    verifier(
        w.next_sibling().as_ref() == Some(&menu)
            && w.parent().as_ref() == menu.parent().as_ref()
            && w.ancestor(gtk::Notebook::static_type()).as_ref() == Some(f.carnet().upcast_ref()),
        || "indicateur pas dans la barre d'onglets, juste avant le menu".into(),
    )?;
    for o in f.onglets() {
        verifier(!w.is_ancestor(&o.widget()), || {
            "indicateur dans la page d'un onglet".into()
        })?;
    }
    verifier(!w.is_focusable() && !w.can_focus(), || {
        "indicateur focalisable".into()
    })?;
    verifier(w.accessible_role() == gtk::AccessibleRole::Status, || {
        format!("rôle {:?} au lieu de Status", w.accessible_role())
    })?;
    if x11 {
        verifier(
            b.est_visible() && p.disposition().affichage().is_some(),
            || "indicateur caché sous X11".into(),
        )?;
    }
    // Disposition illisible : caché, aucune erreur.
    p.disposition().changer_pour_tests(&[], -1);
    verifier(!b.est_visible(), || {
        "indicateur visible sans disposition".into()
    })?;
    // Dvorak : drapeau et variante.
    p.disposition()
        .changer_pour_tests(&[FR_DVORAK, EN_US, "Esperanto"], 0);
    verifier(
        b.est_visible() && b.pays() == Some("fr") && b.texte() == "Dvorak",
        || format!("Dvorak : {:?} {:?}", b.pays(), b.texte()),
    )?;
    // Disposition usuelle : drapeau seul.
    p.disposition()
        .changer_pour_tests(&[FR_DVORAK, EN_US, "Esperanto"], 1);
    verifier(b.pays() == Some("us") && b.texte().is_empty(), || {
        format!("US : {:?} {:?}", b.pays(), b.texte())
    })?;
    // Pays inconnu : le nom complet, sans drapeau.
    p.disposition()
        .changer_pour_tests(&[FR_DVORAK, EN_US, "Esperanto"], 2);
    verifier(b.pays().is_none() && b.texte() == "Esperanto", || {
        format!("Esperanto : {:?} {:?}", b.pays(), b.texte())
    })?;
    p.disposition().changer_pour_tests(&[FR_DVORAK], 0);
    p.disposition().definir_mode(BandeauClavier::Nom);
    let res = verifier(b.pays().is_none() && b.texte() == FR_DVORAK, || {
        format!("mode nom : {:?} {:?}", b.pays(), b.texte())
    })
    .and_then(|()| {
        p.disposition().definir_mode(BandeauClavier::Code);
        verifier(b.texte() == "fr dvorak", || {
            format!("mode code : {:?}", b.texte())
        })
    });
    p.disposition().definir_mode(BandeauClavier::Drapeau);
    res
}

/// Masqué : aucun indicateur, mais le changement est annoncé.
fn bandeau_masque(p: &Rc<Pupitre>, f: &FenetrePupitre) -> Resultat {
    let b = f.bandeau_clavier();
    let s = p.disposition();
    s.changer_pour_tests(&[FR_DVORAK, EN_US], 0);
    s.definir_mode(BandeauClavier::Masque);
    let res = (|| {
        verifier(!b.est_visible(), || {
            "indicateur visible en mode masqué".into()
        })?;
        let avant = s.annonces().len();
        s.changer_pour_tests(&[FR_DVORAK, EN_US], 1);
        verifier(!b.est_visible(), || {
            "indicateur réapparu au changement".into()
        })?;
        verifier(s.annonces().len() == avant + 1, || {
            "changement non annoncé en mode masqué".into()
        })?;
        verifier(
            s.annonces().last().map(String::as_str)
                == Some("Disposition du clavier : English (US)"),
            || format!("annonce : {:?}", s.annonces().last()),
        )
    })();
    s.definir_mode(BandeauClavier::Drapeau);
    s.changer_pour_tests(&[FR_DVORAK], 0);
    res?;
    verifier(b.est_visible(), || "indicateur pas revenu".into())
}

/// Deux fenêtres, un changement : une seule annonce, l'indicateur des deux à jour ; une
/// « notification » sans nouveau nom (rafale de GDK) n'annonce rien.
fn annonce_unique(p: &Rc<Pupitre>, f: &FenetrePupitre) -> Resultat {
    let f2 = p.nouvelle_fenetre();
    patienter(Duration::from_millis(200));
    let s = p.disposition();
    s.changer_pour_tests(&[FR_DVORAK, EN_US], 0);
    let avant = s.annonces().len();
    s.changer_pour_tests(&[FR_DVORAK, EN_US], 1);
    let res = (|| {
        verifier(s.annonces().len() == avant + 1, || {
            format!("{} annonces pour un changement", s.annonces().len() - avant)
        })?;
        for fen in [f, &f2] {
            verifier(fen.bandeau_clavier().pays() == Some("us"), || {
                "indicateur d'une fenêtre pas à jour".into()
            })?;
        }
        s.changer_pour_tests(&[FR_DVORAK, EN_US], 1);
        s.changer_pour_tests(&[FR_DVORAK, EN_US, "German"], 1);
        verifier(s.annonces().len() == avant + 1, || {
            "annonce sans changement réel".into()
        })
    })();
    s.changer_pour_tests(&[FR_DVORAK], 0);
    f2.fenetre().close();
    patienter(Duration::from_millis(200));
    res
}

/// Ctrl+Tab ne s'arrête jamais sur l'indicateur de disposition.
fn bandeau_non_focalisable(p: &Rc<Pupitre>, f: &FenetrePupitre) -> Resultat {
    p.disposition().changer_pour_tests(&[FR_DVORAK], 0);
    let b = f.bandeau_clavier().widget();
    verifier(b.is_visible(), || "indicateur caché".into())?;
    actif(f).terminal().terminal().grab_focus();
    patienter(Duration::from_millis(100));
    for _ in 0..8 {
        f.traiter_touche(gdk::Key::Tab, 23, CTRL);
        patienter(Duration::from_millis(50));
        let sur_bandeau =
            GtkWindowExt::focus(f.fenetre()).is_some_and(|w| w == b || w.is_ancestor(&b));
        verifier(!sur_bandeau, || {
            "focus sur l'indicateur de disposition".into()
        })?;
    }
    actif(f).terminal().terminal().grab_focus();
    Ok(())
}

/// GDK donne parfois d'abord une liste vide, puis les noms : pas d'annonce tant qu'aucune
/// disposition n'était connue.
fn pas_d_annonce_au_debut(p: &Rc<Pupitre>) -> Resultat {
    let s = p.disposition();
    s.changer_pour_tests(&[], -1);
    let avant = s.annonces().len();
    s.changer_pour_tests(&[FR_DVORAK], 0);
    verifier(s.annonces().len() == avant, || {
        "annonce alors qu'aucune disposition n'était connue".into()
    })?;
    // Ensuite, un vrai changement est annoncé.
    s.changer_pour_tests(&[FR_DVORAK, EN_US], 1);
    verifier(s.annonces().len() == avant + 1, || {
        "changement suivant non annoncé".into()
    })?;
    s.changer_pour_tests(&[FR_DVORAK], 0);
    Ok(())
}

/// Un indicateur par fenêtre : un nouvel onglet n'en ajoute pas ; un onglet détaché dans
/// une nouvelle fenêtre y trouve l'indicateur de celle-ci, qui suit les changements.
fn bandeau_par_fenetre(p: &Rc<Pupitre>, f: &FenetrePupitre) -> Resultat {
    let s = p.disposition();
    s.changer_pour_tests(&[FR_DVORAK, EN_US], 0);
    let n0 = f.onglets().len();
    f.ouvrir_session();
    let ok = attendre(Duration::from_secs(10), || f.onglets().len() > n0);
    verifier(ok, || "pas de deuxième onglet".into())?;
    let res = (|| {
        let nouveau = actif(f);
        let b = f.bandeau_clavier();
        verifier(b.pays() == Some("fr") && b.est_visible(), || {
            format!("indicateur après un nouvel onglet : {:?}", b.pays())
        })?;
        let avant = s.annonces().len();
        s.changer_pour_tests(&[FR_DVORAK, EN_US], 1);
        verifier(s.annonces().len() == avant + 1, || {
            "plusieurs annonces avec plusieurs onglets".into()
        })?;
        // Détacher : la nouvelle fenêtre a son propre indicateur, à jour.
        let id = nouveau.terminal().id();
        let avant_detache = f.onglets().len();
        f.detacher_onglet(id);
        patienter(Duration::from_millis(300));
        verifier(f.onglets().len() == avant_detache - 1, || {
            "onglet non détaché".into()
        })?;
        let autre = p
            .fenetres()
            .into_iter()
            .find(|fen| fen.fenetre() != f.fenetre())
            .ok_or("pas de fenêtre pour l'onglet détaché")?;
        verifier(autre.bandeau_clavier().pays() == Some("us"), || {
            "indicateur de la nouvelle fenêtre pas à jour".into()
        })?;
        s.changer_pour_tests(&[FR_DVORAK, EN_US], 0);
        verifier(
            autre.bandeau_clavier().texte() == "Dvorak" && f.bandeau_clavier().texte() == "Dvorak",
            || "un indicateur ne suit pas le changement".into(),
        )
    })();
    for fen in p.fenetres() {
        if fen.fenetre() != f.fenetre() {
            fen.fenetre().close();
        }
    }
    patienter(Duration::from_millis(300));
    s.changer_pour_tests(&[FR_DVORAK], 0);
    res
}

/// `[raccourcis]` : le nouveau raccourci agit (et l'ancien non), le menu l'affiche, une ligne
/// refusée donne un message persistant avec sa ligne sans rien changer d'autre, et le retour
/// à la configuration par défaut remet tout.
fn raccourcis_modifiables(p: &Rc<Pupitre>, f: &FenetrePupitre) -> Resultat {
    use pupitre_config::ReglageRaccourci;
    let reglage = |cle: &str, valeur: &str, ligne| ReglageRaccourci {
        cle: cle.into(),
        valeur: valeur.into(),
        ligne: Some(ligne),
    };
    let t = actif(f).terminal().terminal().clone();
    let agrandir = || {
        f.raccourcis_affiches_du_menu()
            .into_iter()
            .find(|(l, _)| l == &pupitre_i18n::t("menu-agrandir"))
            .and_then(|(_, a)| a)
    };
    verifier(agrandir().as_deref() == Some("<Control>plus"), || {
        format!("menu au départ : {:?}", agrandir())
    })?;
    p.appliquer_config(Ok(Config {
        raccourcis: vec![
            reglage("zoom_plus", "Ctrl+Maj+X", 3),
            reglage("copier", "Ctrl+Truc", 4),
        ],
        ..Config::default()
    }));
    let res = (|| {
        let ancien = t.font_scale();
        verifier(!touche(f, gdk::Key::plus, 21, CTRL), || {
            "l'ancien raccourci Ctrl+plus agit encore".into()
        })?;
        verifier((t.font_scale() - ancien).abs() < 1e-9, || {
            "Ctrl+plus a zoomé".into()
        })?;
        verifier(touche(f, gdk::Key::X, 53, CTRL_MAJ), || {
            "Ctrl+Maj+X non reconnu".into()
        })?;
        verifier(t.font_scale() > ancien, || {
            "Ctrl+Maj+X n'a pas zoomé".into()
        })?;
        verifier(agrandir().as_deref() == Some("<Control><Shift>x"), || {
            format!("menu après configuration : {:?}", agrandir())
        })?;
        let msg = f.messages().join(" ");
        verifier(msg.contains("ligne 4") && msg.contains("Truc"), || {
            format!("pas de message pour la ligne 4 : {msg:?}")
        })?;
        // Copier garde son défaut malgré la valeur refusée.
        verifier(touche(f, gdk::Key::C, 54, CTRL_MAJ), || {
            "Ctrl+Maj+C ne copie plus".into()
        })
    })();
    p.appliquer_config(Ok(Config::default()));
    touche(f, gdk::Key::_0, 19, CTRL);
    res?;
    verifier(agrandir().as_deref() == Some("<Control>plus"), || {
        format!("menu après retour au défaut : {:?}", agrandir())
    })?;
    verifier(
        !f.messages().iter().any(|m| m.contains("[raccourcis]")),
        || "message de raccourcis resté".into(),
    )?;
    let avant = t.font_scale();
    touche(f, gdk::Key::plus, 21, CTRL);
    let r = t.font_scale() > avant;
    touche(f, gdk::Key::_0, 19, CTRL);
    verifier(r, || {
        "Ctrl+plus ne marche plus après retour au défaut".into()
    })
}
