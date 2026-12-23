// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests graphiques de « À propos de Pupitre » et du bouton « + » de la barre d'onglets.
//! Lancés par `scripts/test-x11.sh` et `scripts/test-wayland.sh` ; ignorés sinon.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod commun;

use commun::*;
use gtk::glib;
use gtk::prelude::*;
use pupitre::fenetre::{FenetrePupitre, Onglet, Pupitre};
use pupitre::polices::{dossier_polices, enregistrer_polices_embarquees, POLICES_EMBARQUEES};
use pupitre_config::Config;
use std::rc::Rc;
use std::time::Duration;
use vte4::prelude::*;

const TITRE: &str = "À propos de Pupitre";

fn main() {
    if !actives() {
        return;
    }
    bus_prive();
    compiler();
    let perso = isoler_dossiers();
    assert!(enregistrer_polices_embarquees(&dossier_polices().unwrap()));
    glib::set_prgname(Some("pupitre-test-apropos"));
    glib::set_application_name("pupitre-test-apropos");
    gtk::init().unwrap();
    pupitre_i18n::init(&["fr".parse().unwrap()]);

    let dossier = tempfile::tempdir().unwrap();
    let socket = dossier.path().join("pupitre/fond.sock");
    let app = gtk::Application::builder()
        .application_id("fr.pupitre.TestApropos")
        .flags(gtk::gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.register(gtk::gio::Cancellable::NONE).unwrap();
    let pupitre = Pupitre::demarrer(&app, socket.clone(), Config::default());

    let mut ex = Executeur::new();
    ex.lancer("apropos_contenu", || apropos_contenu(&pupitre));
    ex.lancer("apropos_unique", || apropos_unique(&pupitre));
    ex.lancer("apropos_echap_ferme", || apropos_echap(&pupitre));
    ex.lancer("menu_se_termine_par_a_propos", || menu_fin(&pupitre));
    ex.lancer("menu_ignore_le_pointeur_immobile", || {
        menu_pointeur_immobile(&pupitre)
    });
    ex.lancer("bouton_nouvel_onglet", || bouton(&pupitre));
    ex.lancer("bouton_apres_le_dernier_onglet", || {
        bouton_apres_dernier_onglet(&pupitre)
    });
    ex.lancer("bouton_dans_le_cycle_ctrl_tab", || cycle(&pupitre));
    // En dernier : laisse une quarantaine d'onglets ouverts.
    ex.lancer("bouton_barre_pleine", || bouton_barre_pleine(&pupitre));
    drop(pupitre);
    fermer_sessions(&socket);
    drop(perso);
    ex.conclure();
}

fn premiere_fenetre(p: &Rc<Pupitre>) -> Result<FenetrePupitre, String> {
    let ok = attendre(Duration::from_secs(10), || {
        p.fenetres()
            .first()
            .is_some_and(|f| !f.onglets().is_empty())
    });
    verifier(ok, || "pas de fenêtre avec un onglet".into())?;
    Ok(p.fenetres()[0].clone())
}

fn fenetres_apropos() -> Vec<gtk::Window> {
    gtk::Window::list_toplevels()
        .into_iter()
        .filter_map(|w| w.downcast::<gtk::Window>().ok())
        .filter(|w| w.is_visible() && w.title().as_deref() == Some(TITRE))
        .collect()
}

fn fermer_apropos() {
    for w in fenetres_apropos() {
        w.destroy();
    }
}

fn ouvrir(f: &FenetrePupitre) -> Result<gtk::Window, String> {
    WidgetExt::activate_action(f.fenetre(), "win.a-propos", None).map_err(|e| e.to_string())?;
    attendre(Duration::from_secs(10), || !fenetres_apropos().is_empty());
    fenetres_apropos()
        .into_iter()
        .next()
        .ok_or_else(|| "fenêtre « À propos de Pupitre » absente".into())
}

/// Tous les textes des étiquettes de la fenêtre, réunis.
fn textes(w: &gtk::Widget, sortie: &mut String) {
    if let Some(l) = w.downcast_ref::<gtk::Label>() {
        sortie.push_str(&l.text());
        sortie.push('\n');
    }
    let mut e = w.first_child();
    while let Some(x) = e {
        e = x.next_sibling();
        textes(&x, sortie);
    }
}

/// Première étiquette dont le texte est `texte`.
fn etiquette(w: &gtk::Widget, texte: &str) -> Option<gtk::Label> {
    if let Some(l) = w.downcast_ref::<gtk::Label>() {
        if l.text() == texte {
            return Some(l.clone());
        }
    }
    let mut e = w.first_child();
    while let Some(x) = e {
        e = x.next_sibling();
        if let Some(l) = etiquette(&x, texte) {
            return Some(l);
        }
    }
    None
}

/// Montre la page « Crédits » : GTK n'en construit le contenu qu'à ce moment.
fn afficher_credits(w: &gtk::Widget) {
    if let Some(pile) = w.downcast_ref::<gtk::Stack>() {
        if pile.child_by_name("credits").is_some() {
            pile.set_visible_child_name("credits");
        }
    }
    let mut e = w.first_child();
    while let Some(x) = e {
        e = x.next_sibling();
        afficher_credits(&x);
    }
}

fn apropos_contenu(p: &Rc<Pupitre>) -> Resultat {
    fermer_apropos();
    let f = premiere_fenetre(p)?;
    let w = ouvrir(&f)?;
    let d = w
        .downcast::<gtk::AboutDialog>()
        .map_err(|_| "pas un GtkAboutDialog")?;
    // Version et licence sur la même ligne.
    let version = d.version().map(|v| v.to_string()).unwrap_or_default();
    verifier(
        version.starts_with("Version ")
            && version.contains(pupitre::apropos::VERSION)
            && version.ends_with(" · Licence GNU GPL 3 ou ultérieure"),
        || format!("version : {version:?}"),
    )?;
    verifier(
        d.website().as_deref() == Some("https://github.com/scriptor-pro/pupitre"),
        || format!("site : {:?}", d.website()),
    )?;
    // Licence mise en valeur : nommée sur la page principale, texte complet embarqué (page
    // « Licence », lisible sans connexion), et non un simple lien vers un site.
    verifier(d.license_type() == gtk::License::Custom, || {
        format!("type de licence : {:?}", d.license_type())
    })?;
    let licence = d.license().map(|l| l.to_string()).unwrap_or_default();
    verifier(
        licence.contains("GNU GENERAL PUBLIC LICENSE") && licence.contains("Version 3"),
        || "texte complet de la GPL 3 absent".into(),
    )?;
    verifier(d.wraps_license(), || "texte de licence non replié".into())?;
    verifier(
        d.comments().as_deref() == Some("Terminal à onglets accessible"),
        || format!("commentaire : {:?}", d.comments()),
    )?;
    // Le lien vers le site est détaché du texte qui le précède.
    let marge = etiquette(d.upcast_ref(), "https://github.com/scriptor-pro/pupitre")
        .map(|l| l.margin_top())
        .ok_or("lien vers le site absent")?;
    verifier(marge >= 12, || format!("marge au-dessus du lien : {marge}"))?;
    verifier(d.transient_for().is_some(), || {
        "pas rattachée à la fenêtre".into()
    })?;
    // Les polices et leur licence sont dans une section de crédits (ouverte par un bouton) :
    // on les cherche dans le texte de la fenêtre, après avoir ouvert les crédits.
    afficher_credits(d.upcast_ref());
    patienter(Duration::from_millis(300));
    let mut t = String::new();
    textes(d.upcast_ref(), &mut t);
    for pol in POLICES_EMBARQUEES {
        verifier(t.contains(pol.famille), || {
            format!("police {} absente de : {t}", pol.famille)
        })?;
    }
    verifier(t.contains("Polices"), || {
        "section « Polices » absente".into()
    })?;
    verifier(t.contains("SIL Open Font License 1.1"), || {
        "licence des polices absente".into()
    })?;
    // Luciole Mono : sa licence et l'attribution qu'elle exige (CC-BY 4.0).
    verifier(
        t.contains("Luciole Mono : Creative Commons Attribution 4.0")
            && t.contains("Laurent Bourcellier et Jonathan Perez"),
        || format!("licence et attribution de Luciole Mono absentes de : {t}"),
    )?;
    fermer_apropos();
    Ok(())
}

fn apropos_unique(p: &Rc<Pupitre>) -> Resultat {
    fermer_apropos();
    let f = premiere_fenetre(p)?;
    ouvrir(&f)?;
    WidgetExt::activate_action(f.fenetre(), "win.a-propos", None).map_err(|e| e.to_string())?;
    patienter(Duration::from_millis(300));
    verifier(fenetres_apropos().len() == 1, || {
        format!("{} fenêtres « À propos »", fenetres_apropos().len())
    })?;
    fermer_apropos();
    Ok(())
}

fn apropos_echap(p: &Rc<Pupitre>) -> Resultat {
    fermer_apropos();
    let f = premiere_fenetre(p)?;
    let w = ouvrir(&f)?;
    let c = w.observe_controllers();
    let traite = (0..c.n_items())
        .filter_map(|i| c.item(i))
        .filter_map(|c| c.downcast::<gtk::EventControllerKey>().ok())
        .any(|c| {
            c.emit_by_name::<bool>(
                "key-pressed",
                &[
                    &gtk::gdk::Key::Escape,
                    &0u32,
                    &gtk::gdk::ModifierType::empty(),
                ],
            )
        });
    verifier(traite, || "Échap non traité".into())?;
    attendre(Duration::from_secs(2), || fenetres_apropos().is_empty());
    verifier(fenetres_apropos().is_empty(), || {
        "Échap n'a pas fermé la fenêtre".into()
    })
}

fn menu_fin(p: &Rc<Pupitre>) -> Resultat {
    let f = premiere_fenetre(p)?;
    fn parcourir(m: &gtk::gio::MenuModel, v: &mut Vec<(String, String)>) {
        for i in 0..m.n_items() {
            let attr = |nom: &str| {
                m.item_attribute_value(i, nom, None)
                    .and_then(|x| x.str().map(String::from))
                    .unwrap_or_default()
            };
            let (libelle, action) = (attr("label"), attr("action"));
            if !libelle.is_empty() {
                v.push((libelle, action));
            }
            if let Some(s) = m.item_link(i, "section") {
                parcourir(&s, v);
            }
        }
    }
    let modele = f.bouton_menu().menu_model().ok_or("pas de menu")?;
    let mut items = Vec::new();
    parcourir(&modele, &mut items);
    let n = items.len();
    verifier(
        n >= 2
            && items[n - 2] == ("Aide".into(), "win.aide".into())
            && items[n - 1] == ("À propos de Pupitre".into(), "win.a-propos".into()),
        || format!("« À propos » devrait suivre « Aide » en fin de menu : {items:?}"),
    )
}

/// Menu ouvert : ses entrées ignorent le pointeur tant qu'il n'a pas bougé (le pointeur posé là
/// où le menu s'affiche ne lui vole pas le focus du clavier).
fn menu_pointeur_immobile(p: &Rc<Pupitre>) -> Resultat {
    let f = premiere_fenetre(p)?;
    let bouton = f.bouton_menu();
    let menu = bouton.popover().ok_or("pas de menu")?;
    let contenu = menu.child().ok_or("menu sans contenu")?;
    contenu.set_can_target(true);
    bouton.popup();
    attendre(Duration::from_secs(5), || menu.is_visible());
    verifier(menu.is_visible(), || "menu non ouvert".into())?;
    let immobile = !contenu.can_target();
    bouton.popdown();
    attendre(Duration::from_secs(5), || !menu.is_visible());
    verifier(immobile, || {
        "entrées du menu sensibles au pointeur dès l'ouverture".into()
    })?;
    // Le menu du clic droit sur un onglet est protégé de même : il est construit à chaque
    // fois, on vérifie la fonction partagée sur un menu neuf.
    let neuf = gtk::PopoverMenu::from_model(Some(&gtk::gio::Menu::new()));
    pupitre::pointeur::ignorer_pointeur_immobile(&neuf);
    neuf.set_parent(f.fenetre());
    neuf.popup();
    attendre(Duration::from_secs(5), || neuf.is_visible());
    let ok = neuf.child().is_some_and(|c| !c.can_target());
    neuf.popdown();
    neuf.unparent();
    verifier(ok, || "fonction partagée sans effet".into())
}

/// Rectangle de `w` dans les coordonnées de la fenêtre.
fn rect(w: &impl IsA<gtk::Widget>, f: &FenetrePupitre) -> Result<gtk::graphene::Rect, String> {
    w.compute_bounds(f.fenetre())
        .ok_or_else(|| "position inconnue".into())
}

/// Onglet du dernier page du carnet (l'élément de la barre, pas son étiquette intérieure).
fn dernier_onglet(f: &FenetrePupitre) -> Result<gtk::Widget, String> {
    let c = f.carnet();
    let page = c
        .nth_page(Some(c.n_pages().saturating_sub(1)))
        .ok_or("carnet vide")?;
    c.tab_label(&page)
        .and_then(|l| l.parent())
        .ok_or_else(|| "onglet sans élément dans la barre".into())
}

/// Le bouton « + » suit le dernier onglet (comme dans un navigateur), à sa droite, sur la
/// même ligne ; il avance quand un onglet s'ajoute et reste à gauche du menu.
fn bouton_apres_dernier_onglet(p: &Rc<Pupitre>) -> Resultat {
    let f = premiere_fenetre(p)?;
    // Sous Weston, la fenêtre ouvre à 512 px : trois onglets avec leur « × » n'y tiennent pas,
    // et le « + » prend alors sa place de barre pleine (voir bouton_barre_pleine).
    f.fenetre().set_default_size(900, 400);
    let large = attendre(Duration::from_secs(5), || f.fenetre().width() >= 900);
    verifier(large, || format!("fenêtre restée à {} px", f.fenetre().width()))?;
    let plus = f.bouton_nouvel_onglet();
    let verifier_place = |quand: &str| -> Resultat {
        patienter(Duration::from_millis(300));
        let (b, o, m) = (
            rect(&plus, &f)?,
            rect(&dernier_onglet(&f)?, &f)?,
            rect(&f.bouton_menu(), &f)?,
        );
        let ecart = b.x() - (o.x() + o.width());
        verifier((0.0..=12.0).contains(&ecart), || {
            format!("{quand} : « + » à {ecart} px du dernier onglet (0 à 12 attendus)")
        })?;
        let centre = |r: &gtk::graphene::Rect| r.y() + r.height() / 2.0;
        verifier((centre(&b) - centre(&o)).abs() <= 4.0, || {
            format!("{quand} : « + » pas sur la ligne des onglets")
        })?;
        verifier(b.x() + b.width() <= m.x(), || {
            format!("{quand} : « + » chevauche le menu")
        })
    };
    verifier_place("au départ")?;
    let avant = f.onglets().len();
    let x_avant = rect(&plus, &f)?.x();
    plus.emit_clicked();
    let ok = attendre(Duration::from_secs(10), || f.onglets().len() == avant + 1);
    verifier(ok, || "le clic n'a pas ouvert d'onglet".into())?;
    verifier_place("après un onglet de plus")?;
    verifier(rect(&plus, &f)?.x() > x_avant, || {
        "« + » n'a pas avancé avec le nouvel onglet".into()
    })
}

/// Barre pleine (onglets masqués, flèches de défilement) : le « + » prend sa place réservée,
/// à droite de tout onglet visible et de la flèche, avant la disposition du clavier.
fn bouton_barre_pleine(p: &Rc<Pupitre>) -> Resultat {
    let f = premiere_fenetre(p)?;
    let plus = f.bouton_nouvel_onglet();
    let c = f.carnet();
    let onglets = |c: &gtk::Notebook| -> Vec<gtk::Widget> {
        (0..c.n_pages())
            .filter_map(|i| c.nth_page(Some(i)))
            .filter_map(|p| c.tab_label(&p).and_then(|l| l.parent()))
            .collect()
    };
    for _ in 0..40 {
        if onglets(&c).iter().any(|o| !o.is_child_visible()) {
            break;
        }
        let avant = f.onglets().len();
        plus.emit_clicked();
        attendre(Duration::from_secs(10), || f.onglets().len() == avant + 1);
    }
    patienter(Duration::from_millis(500));
    verifier(onglets(&c).iter().any(|o| !o.is_child_visible()), || {
        "la barre ne déborde pas après 40 onglets".into()
    })?;
    let b = rect(&plus, &f)?;
    let fin_onglets = onglets(&c)
        .iter()
        .filter(|o| o.is_child_visible())
        .filter_map(|o| rect(o, &f).ok())
        .map(|r| r.x() + r.width())
        .fold(f32::MIN, f32::max);
    // La flèche de défilement de droite (au moins 10 px) sépare le dernier onglet visible du « + ».
    verifier(b.x() >= fin_onglets + 10.0, || {
        format!(
            "« + » à {} px, dernier onglet visible jusqu'à {fin_onglets} px : il recouvre la flèche",
            b.x()
        )
    })?;
    let d = rect(&f.bandeau_clavier().widget(), &f)?;
    verifier(b.x() + b.width() <= d.x() + 0.5 || d.width() == 0.0, || {
        "« + » chevauche la disposition du clavier".into()
    })
}

fn texte(o: &Onglet) -> String {
    o.terminal()
        .terminal()
        .text_format(vte4::Format::Text)
        .map(|s| s.to_string())
        .unwrap_or_default()
}

fn bouton(p: &Rc<Pupitre>) -> Resultat {
    let f = premiere_fenetre(p)?;
    let b = f.bouton_nouvel_onglet();
    let infobulle = b.tooltip_text().map(|s| s.to_string()).unwrap_or_default();
    verifier(infobulle == "Nouvel onglet (Ctrl+Maj+T)", || {
        format!("infobulle : {infobulle:?}")
    })?;
    let (ok, arbre) = sonder_jusqu_a("pupitre-test-apropos", Duration::from_secs(10), |a| {
        a.lines().any(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            c.len() == 4 && c[0] == "button" && c[1] == "Nouvel onglet"
        })
    });
    verifier(ok, || {
        format!("bouton « Nouvel onglet » absent de l'arbre AT-SPI : {arbre}")
    })?;
    // Même shell que l'onglet actif : un onglet sh, puis le bouton.
    let (_, cible) = f
        .entrees_nouvel_onglet_avec()
        .into_iter()
        .find(|(l, _)| l == "sh")
        .ok_or("/bin/sh absent du sous-menu")?;
    let avant = f.onglets().len();
    WidgetExt::activate_action(
        f.fenetre(),
        "win.nouvel-onglet-avec",
        Some(&cible.to_variant()),
    )
    .map_err(|e| e.to_string())?;
    let ok = attendre(Duration::from_secs(10), || f.onglets().len() == avant + 1);
    verifier(ok, || "onglet sh non ouvert".into())?;
    b.emit_clicked();
    let ok = attendre(Duration::from_secs(10), || f.onglets().len() == avant + 2);
    verifier(ok, || "le clic n'a pas ouvert d'onglet".into())?;
    let o = f.onglet_actif().ok_or("aucun onglet actif")?;
    o.terminal()
        .terminal()
        .feed_child(b"echo \"[$(ps -p $$ -o comm=)]\"\n");
    let ok = attendre(Duration::from_secs(10), || texte(&o).contains("[sh]"));
    verifier(ok, || format!("shell non repris : {:?}", texte(&o)))
}

fn cycle(p: &Rc<Pupitre>) -> Resultat {
    let f = premiere_fenetre(p)?;
    let b: gtk::Widget = f.bouton_nouvel_onglet().upcast();
    let menu: gtk::Widget = f.bouton_menu().upcast();
    let carnet: gtk::Widget = f.carnet().upcast();
    let ordre = f.elements_du_cycle();
    let pos = |w: &gtk::Widget| ordre.iter().position(|x| x == w);
    let (Some(ic), Some(ib), Some(im)) = (pos(&carnet), pos(&b), pos(&menu)) else {
        return Err(format!(
            "carnet, bouton + ou menu absent du cycle : {ordre:?}"
        ));
    };
    verifier(ic < ib && ib + 1 == im, || {
        format!("ordre : carnet {ic}, bouton {ib}, menu {im}")
    })
}
