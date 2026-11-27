// SPDX-License-Identifier: GPL-3.0-or-later
//! Menus et pointeur immobile.
//!
//! GTK 4.18 donne le focus à l'entrée de menu sous le pointeur quand le menu s'ouvre dessous,
//! et de nouveau 80 ms après tout événement de mouvement, même sans déplacement réel
//! (`gtkmodelbutton.c`). Un menu ouvert au clavier avec la souris posée là où il s'affiche
//! perdait donc la main : Flèche bas ramenait le focus sur l'entrée survolée (« Fermer
//! l'onglet », par exemple) et Entrée l'activait. Tant que le pointeur n'a pas vraiment bougé
//! depuis l'ouverture, les entrées du menu l'ignorent ; dès qu'il bouge, tout redevient normal.

use gtk::glib;
use gtk::prelude::*;
use std::cell::Cell;
use std::rc::Rc;

/// Déplacement, en pixels, au-delà duquel le pointeur est tenu pour avoir bougé.
pub const SEUIL_MOUVEMENT: f64 = 4.0;

/// Vrai si le pointeur est passé de `origine` à `position` en bougeant vraiment.
pub fn a_bouge(origine: (f64, f64), position: (f64, f64)) -> bool {
    let (dx, dy) = (position.0 - origine.0, position.1 - origine.1);
    dx.hypot(dy) > SEUIL_MOUVEMENT
}

/// Les entrées de `menu` ignorent le pointeur tant qu'il n'a pas bougé depuis l'ouverture.
pub fn ignorer_pointeur_immobile(menu: &impl IsA<gtk::Popover>) {
    let menu = menu.as_ref();
    // Première position vue depuis l'ouverture (coordonnées de la surface du menu).
    let origine: Rc<Cell<Option<(f64, f64)>>> = Rc::new(Cell::new(None));
    {
        let origine = origine.clone();
        menu.connect_show(move |m| {
            origine.set(None);
            if let Some(contenu) = m.child() {
                contenu.set_can_target(false);
            }
        });
    }
    // Le menu lui-même reste une cible : il reçoit les mouvements (phase de capture) pendant
    // que son contenu les ignore.
    let suivi = gtk::EventControllerLegacy::new();
    suivi.set_propagation_phase(gtk::PropagationPhase::Capture);
    let faible = menu.downgrade();
    suivi.connect_event(move |_, evenement| {
        let mouvement = matches!(
            evenement.event_type(),
            gtk::gdk::EventType::MotionNotify | gtk::gdk::EventType::EnterNotify
        );
        if !mouvement {
            return glib::Propagation::Proceed;
        }
        let (Some(m), Some(position)) = (faible.upgrade(), evenement.position()) else {
            return glib::Propagation::Proceed;
        };
        let Some(contenu) = m.child() else {
            return glib::Propagation::Proceed;
        };
        if contenu.can_target() {
            return glib::Propagation::Proceed;
        }
        match origine.get() {
            None => origine.set(Some(position)),
            Some(o) if a_bouge(o, position) => contenu.set_can_target(true),
            Some(_) => {}
        }
        glib::Propagation::Proceed
    });
    menu.add_controller(suivi);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn immobile_ou_tremblement() {
        assert!(!a_bouge((100.0, 100.0), (100.0, 100.0)));
        assert!(!a_bouge((100.0, 100.0), (102.0, 103.0)));
        assert!(!a_bouge((100.0, 100.0), (100.0, 96.0)));
    }

    #[test]
    fn vrai_mouvement() {
        assert!(a_bouge((100.0, 100.0), (105.0, 100.0)));
        assert!(a_bouge((100.0, 100.0), (97.0, 96.0)));
        assert!(a_bouge((0.0, 0.0), (-10.0, 0.0)));
    }
}
