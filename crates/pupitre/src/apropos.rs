// SPDX-License-Identifier: GPL-3.0-or-later
//! « À propos de Pupitre » : version, site, licence et polices embarquées. Une seule fenêtre :
//! la rouvrir la ramène au premier plan. Échap la ferme.

use crate::polices::POLICES_EMBARQUEES;
use gtk::gdk;
use gtk::glib;
use gtk::prelude::*;
use pupitre_i18n::{t, ta, ArgI18n};
use std::cell::RefCell;

/// Version de Pupitre, celle du paquet (voir `docs/versions.md`) : `scripts/construire-deb.sh`
/// la donne par `PUPITRE_VERSION` (« 0.4.0 », ou « 0.4.0~git20261209.412.93cee3d » pour un
/// paquet d'essai). Compilé hors du script : version du `Cargo.toml` suivie de « -dev ».
pub const VERSION: &str = match option_env!("PUPITRE_VERSION") {
    Some(v) => v,
    None => concat!(env!("CARGO_PKG_VERSION"), "-dev"),
};
/// Site du projet (`repository` du `Cargo.toml`).
pub const DEPOT: &str = env!("CARGO_PKG_REPOSITORY");
/// Texte complet de la licence de Pupitre (GPL 3), embarqué dans l'exécutable.
const LICENCE: &str = include_str!("../../../LICENSE");

/// Espace au-dessus du lien vers le site, en pixels.
const MARGE_LIEN: i32 = 12;

/// Première étiquette de `w` (ou de ses descendants) dont le texte est `texte`.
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

thread_local! {
    static OUVERTE: RefCell<glib::WeakRef<gtk::AboutDialog>> =
        RefCell::new(glib::WeakRef::new());
}

/// Ouvre « À propos de Pupitre » devant `parent` ; si elle est déjà ouverte, la ramène au
/// premier plan.
pub fn ouvrir_apropos(parent: &gtk::Window) {
    // La fenêtre est sortie du `RefCell` avant d'être présentée : aucun emprunt pendant un
    // rappel ré-entrant.
    let existante = OUVERTE.with(|o| o.borrow().upgrade());
    if let Some(d) = existante.filter(|d| d.is_visible()) {
        d.present();
        return;
    }
    let d = gtk::AboutDialog::new();
    d.set_program_name(Some(&t("fenetre-nom")));
    // Après le nom du programme, qui donnerait sinon son propre titre.
    d.set_title(Some(&t("apropos-titre")));
    // La licence est nommée sur la ligne de la version, et son texte complet (embarqué, lisible
    // sans connexion) forme la page « Licence » : plus visible qu'un simple lien vers un site.
    d.set_version(Some(&ta(
        "apropos-version",
        &[("version", ArgI18n::from(VERSION))],
    )));
    d.set_comments(Some(&t("apropos-commentaire")));
    d.set_website(Some(DEPOT));
    d.set_website_label(DEPOT);
    // Le lien vers le site est détaché du texte qui le précède (GTK l'y colle).
    if let Some(lien) = etiquette(d.upcast_ref(), DEPOT) {
        lien.set_margin_top(MARGE_LIEN);
    }
    d.set_license(Some(LICENCE));
    d.set_wrap_license(true);
    d.set_logo_icon_name(Some("fr.pupitre.Pupitre"));
    d.set_transient_for(Some(parent));
    d.set_destroy_with_parent(true);
    if let Some(app) = parent.application() {
        d.set_application(Some(&app));
    }
    let polices: Vec<String> = POLICES_EMBARQUEES
        .iter()
        .map(|p| {
            ta(
                "apropos-licence-polices",
                &[
                    ("famille", ArgI18n::from(p.famille)),
                    ("licence", ArgI18n::from(t(p.licence_nom))),
                ],
            )
        })
        .collect();
    let refs: Vec<&str> = polices.iter().map(String::as_str).collect();
    d.add_credit_section(&t("apropos-polices"), &refs);
    // Échap ferme (explicite pour ne pas dépendre du comportement par défaut de GTK).
    let clavier = gtk::EventControllerKey::new();
    let faible = d.downgrade();
    clavier.connect_key_pressed(move |_, touche, _, mods| {
        if touche == gdk::Key::Escape && mods.is_empty() {
            if let Some(d) = faible.upgrade() {
                d.close();
            }
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    d.add_controller(clavier);
    OUVERTE.with(|o| o.borrow().set(Some(&d)));
    d.present();
}
