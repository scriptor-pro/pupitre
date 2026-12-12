// SPDX-License-Identifier: GPL-3.0-or-later
//! Fenêtre « Réglages de Pupitre » : les réglages courants de `pupitre.toml` dans une colonne de
//! champs, chacun avec son étiquette (relation `labelled-by`). Chaque changement est écrit aussitôt
//! dans le fichier (commentaires, ordre et clés inconnues gardés, sauvegarde `.bak`) ; c'est la
//! surveillance du fichier qui l'applique à toutes les fenêtres : celle-ci n'applique rien.
//! Un fichier invalide n'est jamais écrasé : la fenêtre est alors en lecture seule.
//! Une seule fenêtre ; Échap la ferme.

use crate::polices::polices_chasse_fixe;
use crate::shells::{path_courant, shells_proposes};
use gtk::gdk;
use gtk::glib;
use gtk::prelude::*;
use pupitre_config::{
    charger, chemin_config, enregistrer_reglage, AnnonceFin, BandeauClavier, Config, ErreurEdition,
    Invite, ThemeChoix,
};
use pupitre_i18n::t;
use std::cell::RefCell;
use std::rc::Rc;
use toml_edit::Value;

/// Titre de la fenêtre (aussi celui que cherchent les tests).
pub const TITRE_FR: &str = "Réglages de Pupitre";

/// Thèmes proposés : valeur écrite dans `pupitre.toml` et clé du libellé. Un seul endroit : la
/// liste comprend les thèmes à contraste élevé. Un thème fichier est affiché comme
/// « personnalisé » (entrée ajoutée à la volée) et jamais écrasé par la fenêtre.
pub const THEMES: &[(&str, &str)] = &[
    ("systeme", "reglages-theme-systeme"),
    ("sombre", "reglages-theme-sombre"),
    ("clair", "reglages-theme-clair"),
    ("contraste-sombre", "reglages-theme-contraste-sombre"),
    ("contraste-clair", "reglages-theme-contraste-clair"),
];

const INVITES: &[(&str, &str)] = &[
    ("starship", "reglages-invite-starship"),
    ("shell", "reglages-invite-shell"),
];

const ANNONCES: &[(&str, &str)] = &[
    ("longues", "reglages-annonce-longues"),
    ("toutes", "reglages-annonce-toutes"),
    ("aucune", "reglages-annonce-aucune"),
];

const BANDEAUX: &[(&str, &str)] = &[
    ("drapeau", "reglages-bandeau-drapeau"),
    ("nom", "reglages-bandeau-nom"),
    ("code", "reglages-bandeau-code"),
    ("masque", "reglages-bandeau-masque"),
];

/// Les six cases de `[notifications]` : clé du fichier, clé du libellé.
const NOTIFICATIONS: &[(&[&str], &str)] = &[
    (
        &["notifications", "fin_commande_onglet"],
        "reglages-notif-fin-onglet",
    ),
    (
        &["notifications", "fin_commande_bulle"],
        "reglages-notif-fin-bulle",
    ),
    (
        &["notifications", "programme_onglet"],
        "reglages-notif-prog-onglet",
    ),
    (
        &["notifications", "programme_bulle"],
        "reglages-notif-prog-bulle",
    ),
    (
        &["notifications", "presse_papiers"],
        "reglages-notif-presse-papiers",
    ),
    (&["notifications", "cloche_onglet"], "reglages-notif-cloche"),
];

const TAILLE_MIN: f64 = 6.0;
const TAILLE_MAX: f64 = 72.0;
const TAILLE_DEFAUT: f64 = 11.0;
/// Pas du champ Taille : le demi-point.
const PAS_TAILLE: f64 = 0.5;

thread_local! {
    static OUVERTE: RefCell<glib::WeakRef<gtk::Window>> = RefCell::new(glib::WeakRef::new());
}

/// Ouvre la fenêtre de réglages (une seule : la rouvrir la ramène au premier plan).
pub fn ouvrir_reglages(app: &gtk::Application, parent: &gtk::Window) {
    // Sortie du `RefCell` avant `present` : aucun emprunt pendant un rappel ré-entrant.
    let existante = OUVERTE.with(|o| o.borrow().upgrade());
    if let Some(w) = existante.filter(|w| w.is_visible()) {
        w.present();
        return;
    }
    let fenetre = gtk::Window::builder()
        .title(t("reglages-titre"))
        .application(app)
        .transient_for(parent)
        .destroy_with_parent(true)
        .default_width(560)
        .default_height(640)
        .build();
    let colonne = gtk::Box::new(gtk::Orientation::Vertical, 12);
    colonne.set_margin_top(12);
    colonne.set_margin_bottom(12);
    colonne.set_margin_start(12);
    colonne.set_margin_end(12);
    let etat = gtk::Label::new(None);
    etat.set_xalign(0.0);
    etat.set_wrap(true);
    let racine = gtk::Box::new(gtk::Orientation::Vertical, 0);
    match charger(&chemin_config()) {
        Ok(config) => {
            let champs = gtk::Box::new(gtk::Orientation::Vertical, 12);
            remplir(&champs, &config, &etat);
            colonne.append(&champs);
            colonne.append(&etat);
        }
        Err(e) => {
            // Lecture seule : le message, aucun champ.
            let message = ErreurEdition::Invalide(e.ligne).to_string();
            etat.set_text(&message);
            etat.set_focusable(true);
            colonne.append(&etat);
            GtkWindowExt::set_focus(&fenetre, Some(&etat));
            etat.announce(&message, gtk::AccessibleAnnouncementPriority::High);
        }
    }
    let defilement = gtk::ScrolledWindow::new();
    defilement.set_child(Some(&colonne));
    defilement.set_vexpand(true);
    racine.append(&defilement);
    // Ouvre pupitre.toml dans l'éditeur, comme « Modifier la configuration… » du menu : utile
    // pour un réglage absent de cette fenêtre, et pour corriger un fichier invalide.
    let ouvrir = gtk::Button::with_label(&t("reglages-ouvrir-fichier"));
    ouvrir.set_halign(gtk::Align::End);
    ouvrir.set_margin_top(12);
    ouvrir.set_margin_bottom(12);
    ouvrir.set_margin_start(12);
    ouvrir.set_margin_end(12);
    let origine = parent.downgrade();
    ouvrir.connect_clicked(move |_| {
        if let Some(p) = origine.upgrade() {
            let _ = WidgetExt::activate_action(&p, "win.prefs-configuration", None);
        }
    });
    racine.append(&ouvrir);
    fenetre.set_child(Some(&racine));
    // Échap ferme (explicite, comme pour l'aide et « À propos »).
    let clavier = gtk::EventControllerKey::new();
    let faible = fenetre.downgrade();
    clavier.connect_key_pressed(move |_, touche, _, mods| {
        if touche == gdk::Key::Escape && mods.is_empty() {
            if let Some(f) = faible.upgrade() {
                f.close();
            }
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    fenetre.add_controller(clavier);
    OUVERTE.with(|o| o.borrow().set(Some(&fenetre)));
    fenetre.present();
}

/// Écrit un réglage ; sur un fichier devenu invalide (modifié à la main), plus aucune écriture :
/// les champs sont désactivés et le message est affiché.
fn enregistrer(champs: &gtk::Box, etat: &gtk::Label, chemin: &[&str], valeur: Value) {
    let (message, priorite) = match enregistrer_reglage(chemin, valeur) {
        Ok(()) => (
            t("reglages-enregistre"),
            gtk::AccessibleAnnouncementPriority::Medium,
        ),
        Err(e) => {
            if matches!(e, ErreurEdition::Invalide(_)) {
                champs.set_sensitive(false);
            }
            (e.to_string(), gtk::AccessibleAnnouncementPriority::High)
        }
    };
    etat.set_text(&message);
    etat.announce(&message, priorite);
}

/// Une rangée : étiquette puis champ, reliés par `labelled-by` (et par l'accès mnémonique).
fn rangee(champs: &gtk::Box, libelle: &str, controle: &impl IsA<gtk::Widget>) {
    let ligne = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    let etiquette = gtk::Label::new(Some(libelle));
    etiquette.set_xalign(0.0);
    etiquette.set_hexpand(true);
    etiquette.set_wrap(true);
    etiquette.set_mnemonic_widget(Some(controle));
    let controle: &gtk::Widget = controle.upcast_ref();
    controle.update_relation(&[gtk::accessible::Relation::LabelledBy(&[
        etiquette.upcast_ref()
    ])]);
    controle.set_valign(gtk::Align::Center);
    ligne.append(&etiquette);
    ligne.append(controle);
    champs.append(&ligne);
}

/// Liste déroulante sur `choix` (valeur, libellé) ; renvoie aussi la position de `courant`, qui
/// est ajouté en fin de liste (sous `libelle_extra`) s'il n'y figure pas.
fn liste(
    choix: &[(String, String)],
    courant: &str,
    libelle_extra: Option<&str>,
) -> (gtk::DropDown, Vec<String>) {
    let mut valeurs: Vec<String> = choix.iter().map(|(v, _)| v.clone()).collect();
    let mut libelles: Vec<String> = choix.iter().map(|(_, l)| l.clone()).collect();
    let position = match valeurs.iter().position(|v| v == courant) {
        Some(i) => i,
        None => {
            valeurs.push(courant.to_string());
            libelles.push(libelle_extra.unwrap_or(courant).to_string());
            valeurs.len() - 1
        }
    };
    let refs: Vec<&str> = libelles.iter().map(String::as_str).collect();
    let d = gtk::DropDown::from_strings(&refs);
    d.set_selected(u32::try_from(position).unwrap_or(0));
    (d, valeurs)
}

fn choix_i18n(table: &[(&str, &str)]) -> Vec<(String, String)> {
    table
        .iter()
        .map(|(v, c)| ((*v).to_string(), t(c)))
        .collect()
}

/// Liste déroulante dont chaque changement s'écrit sous `cle` (texte). `ignorer` : valeur qui
/// ne s'écrit jamais (thème fichier affiché comme « personnalisé »).
fn liste_ecrite(
    champs: &gtk::Box,
    etat: &gtk::Label,
    cle: &'static str,
    libelle: &str,
    choix: &[(String, String)],
    courant: &str,
    ignorer: Option<(String, String)>,
) {
    let (d, valeurs) = liste(choix, courant, ignorer.as_ref().map(|(_, l)| l.as_str()));
    rangee(champs, libelle, &d);
    let (champs, etat) = (champs.clone(), etat.clone());
    let valeurs = Rc::new(valeurs);
    d.connect_selected_notify(move |d| {
        let Some(v) = valeurs.get(d.selected() as usize) else {
            return;
        };
        if ignorer.as_ref().is_some_and(|(i, _)| i == v) {
            return;
        }
        enregistrer(&champs, &etat, &[cle], Value::from(v.as_str()));
    });
}

fn case_ecrite(
    champs: &gtk::Box,
    etat: &gtk::Label,
    chemin: &'static [&'static str],
    libelle: &str,
    actif: bool,
) {
    let c = gtk::CheckButton::with_label(libelle);
    c.set_active(actif);
    let (champs_c, etat_c) = (champs.clone(), etat.clone());
    c.connect_toggled(move |c| {
        enregistrer(&champs_c, &etat_c, chemin, Value::from(c.is_active()));
    });
    champs.append(&c);
}

/// Sépare « B612 Mono 11 » en famille et taille.
fn police_et_taille(police: &str) -> (String, f64) {
    if let Some((famille, taille)) = police.trim().rsplit_once(' ') {
        if let Ok(t) = taille.parse::<f64>() {
            return (famille.trim().to_string(), t.clamp(TAILLE_MIN, TAILLE_MAX));
        }
    }
    (police.trim().to_string(), TAILLE_DEFAUT)
}

/// Partie de la police changée dans la fenêtre.
#[derive(Clone, Copy, Debug)]
enum ChangementPolice<'a> {
    Famille(&'a str),
    Taille(f64),
}

/// Taille et famille de `police` (« Luciole Mono 12.5 »), la taille gardée telle qu'écrite ;
/// `None` si le dernier mot n'est pas un nombre.
fn decouper_police(police: &str) -> (&str, Option<&str>) {
    let police = police.trim();
    match police.rsplit_once(' ') {
        Some((famille, taille)) if taille.parse::<f64>().is_ok() => (famille.trim(), Some(taille)),
        _ => (police, None),
    }
}

/// Nouvelle valeur de `police` : seule la partie changée remplace celle de `dans_fichier`
/// (la valeur lue dans le fichier au moment d'écrire). Une taille décimale ou une
/// modification faite à la main pendant que la fenêtre est ouverte n'est ainsi jamais
/// écrasée par ce qu'affichait l'autre champ. `None` : rien à écrire — la taille est celle
/// que le champ affiche déjà pour le fichier (une décimale). Sortir du champ fait relire son
/// texte à GTK (« 12,2 » pour 12.25) et émet un changement sans action de l'utilisateur.
fn police_mise_a_jour(dans_fichier: &str, changement: ChangementPolice<'_>) -> Option<String> {
    let (famille, taille) = decouper_police(dans_fichier);
    match changement {
        ChangementPolice::Famille(f) => Some(match taille {
            Some(t) => format!("{f} {t}"),
            None => f.to_string(),
        }),
        ChangementPolice::Taille(t) => {
            // Comparaison sur le texte affiché par le champ (`{:.1}` arrondit comme printf).
            let affichee = |v: f64| format!("{v:.1}");
            if taille
                .and_then(|x| x.parse::<f64>().ok())
                .is_some_and(|x| affichee(x) == affichee(t))
            {
                return None;
            }
            // Une décimale au plus ; `{}` écrit 12 pour 12.0 et 12.5 pour 12.5.
            let t = (t * 10.0).round() / 10.0;
            Some(if famille.is_empty() {
                format!("{t}")
            } else {
                format!("{famille} {t}")
            })
        }
    }
}

fn remplir(champs: &gtk::Box, config: &Config, etat: &gtk::Label) {
    // Police et taille : la police actuelle est ajoutée à la liste si elle n'y est pas.
    let (famille, taille) = police_et_taille(&config.police);
    let familles: Vec<(String, String)> = polices_chasse_fixe()
        .into_iter()
        .map(|f| (f.clone(), f))
        .collect();
    let (dpolice, valeurs) = liste(&familles, &famille, None);
    // Demi-points (12 ; 12,5 ; 13) : une décimale affichée.
    let spin = gtk::SpinButton::with_range(TAILLE_MIN, TAILLE_MAX, PAS_TAILLE);
    spin.set_digits(1);
    // Taille entière affichée (et lue par Orca) « 11 », non « 11,0 » ; une demi-taille garde
    // l'affichage de GTK (« 12,5 », séparateur de la langue).
    spin.connect_output(|s| {
        let v = s.value();
        if v.fract() == 0.0 {
            s.set_text(&format!("{v:.0}"));
            glib::Propagation::Stop
        } else {
            glib::Propagation::Proceed
        }
    });
    spin.set_value(taille);
    rangee(champs, &t("reglages-police"), &dpolice);
    rangee(champs, &t("reglages-taille"), &spin);
    // Les deux champs partagent la clé `police` (« famille taille ») : chacun ne remplace
    // que sa partie, dans la valeur relue du fichier au moment d'écrire.
    let ecrire = {
        let (champs, etat) = (champs.clone(), etat.clone());
        Rc::new(move |changement: ChangementPolice<'_>| {
            let dans_fichier = charger(&chemin_config())
                .map(|c| c.police)
                .unwrap_or_default();
            if let Some(texte) = police_mise_a_jour(&dans_fichier, changement) {
                enregistrer(&champs, &etat, &["police"], Value::from(texte));
            }
        })
    };
    let e = ecrire.clone();
    dpolice.connect_selected_notify(move |d| {
        if let Some(f) = valeurs.get(d.selected() as usize) {
            e(ChangementPolice::Famille(f));
        }
    });
    let e = ecrire;
    spin.connect_value_changed(move |s| e(ChangementPolice::Taille(s.value())));

    // Thème : un thème fichier est montré comme « personnalisé », sans jamais être écrasé.
    let (courant, perso) = match &config.theme {
        ThemeChoix::Systeme => ("systeme".to_string(), None),
        ThemeChoix::Sombre => ("sombre".to_string(), None),
        ThemeChoix::Clair => ("clair".to_string(), None),
        ThemeChoix::ContrasteSombre => ("contraste-sombre".to_string(), None),
        ThemeChoix::ContrasteClair => ("contraste-clair".to_string(), None),
        ThemeChoix::Fichier(_) => ("\u{0}fichier".to_string(), Some("\u{0}fichier".to_string())),
    };
    let perso_libelle = t("reglages-theme-personnalise");
    liste_ecrite(
        champs,
        etat,
        "theme",
        &t("reglages-theme"),
        &choix_i18n(THEMES),
        &courant,
        perso.map(|v| (v, perso_libelle)),
    );

    // Shell : shell de connexion (valeur vide) ou un shell installé.
    let mut shells = vec![(String::new(), t("reglages-shell-connexion"))];
    shells.extend(
        shells_proposes(&path_courant())
            .into_iter()
            .map(|s| (s.nom.clone(), s.nom)),
    );
    liste_ecrite(
        champs,
        etat,
        "shell",
        &t("reglages-shell"),
        &shells,
        &config.shell,
        None,
    );

    let invite = match config.invite {
        Invite::Starship => "starship",
        Invite::Shell => "shell",
    };
    liste_ecrite(
        champs,
        etat,
        "invite",
        &t("reglages-invite"),
        &choix_i18n(INVITES),
        invite,
        None,
    );
    let annonce = match config.annonce_fin_commande {
        AnnonceFin::Longues => "longues",
        AnnonceFin::Toutes => "toutes",
        AnnonceFin::Aucune => "aucune",
    };
    liste_ecrite(
        champs,
        etat,
        "annonce_fin_commande",
        &t("reglages-annonce"),
        &choix_i18n(ANNONCES),
        annonce,
        None,
    );
    case_ecrite(
        champs,
        etat,
        &["copie_selection"],
        &t("reglages-copie-selection"),
        config.copie_selection,
    );
    let bandeau = match config.bandeau_clavier {
        BandeauClavier::Drapeau => "drapeau",
        BandeauClavier::Nom => "nom",
        BandeauClavier::Code => "code",
        BandeauClavier::Masque => "masque",
    };
    liste_ecrite(
        champs,
        etat,
        "bandeau_clavier",
        &t("reglages-bandeau"),
        &choix_i18n(BANDEAUX),
        bandeau,
        None,
    );
    let n = &config.notifications;
    let valeurs = [
        n.fin_commande_onglet,
        n.fin_commande_bulle,
        n.programme_onglet,
        n.programme_bulle,
        n.presse_papiers,
        n.cloche_onglet,
    ];
    for ((chemin, libelle), actif) in NOTIFICATIONS.iter().zip(valeurs) {
        case_ecrite(champs, etat, chemin, &t(libelle), actif);
    }
    case_ecrite(
        champs,
        etat,
        &["modes", "indiquer"],
        &t("reglages-modes-indiquer"),
        config.modes.indiquer,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn police_et_taille_separees() {
        assert_eq!(police_et_taille("B612 Mono 11"), ("B612 Mono".into(), 11.0));
        assert_eq!(police_et_taille("Iosevka"), ("Iosevka".into(), 11.0));
        assert_eq!(police_et_taille("X 200"), ("X".into(), 72.0));
        assert_eq!(police_et_taille("X 2"), ("X".into(), 6.0));
    }

    #[test]
    fn police_seule_partie_changee() {
        use ChangementPolice::{Famille, Taille};
        let m = police_mise_a_jour;
        // Famille changée : la taille du fichier est gardée telle quelle (décimale comprise).
        assert_eq!(
            m("Luciole Mono 12.5", Famille("IBM Plex Mono")).as_deref(),
            Some("IBM Plex Mono 12.5")
        );
        assert_eq!(
            m("Luciole Mono 12.25", Famille("X")).as_deref(),
            Some("X 12.25")
        );
        assert_eq!(
            m("Luciole Mono 14", Famille("Atkinson Hyperlegible Mono")).as_deref(),
            Some("Atkinson Hyperlegible Mono 14")
        );
        // Sans taille dans le fichier : aucune n'est inventée.
        assert_eq!(
            m("Iosevka", Famille("B612 Mono")).as_deref(),
            Some("B612 Mono")
        );
        // Taille changée : la famille du fichier est gardée.
        assert_eq!(
            m("Luciole Mono 14", Taille(12.5)).as_deref(),
            Some("Luciole Mono 12.5")
        );
        assert_eq!(
            m("Luciole Mono 14", Taille(13.0)).as_deref(),
            Some("Luciole Mono 13")
        );
        assert_eq!(m("Iosevka", Taille(12.0)).as_deref(), Some("Iosevka 12"));
        // Une famille dont le nom finit par un nombre n'est pas coupée à tort.
        assert_eq!(
            m("Nordwand Mono 2 11", Taille(12.0)).as_deref(),
            Some("Nordwand Mono 2 12")
        );
        // Valeur vide : la famille choisie seule.
        assert_eq!(m("", Famille("X")).as_deref(), Some("X"));
        // La taille écrite n'a jamais plus d'une décimale.
        assert_eq!(m("X 11", Taille(12.000_000_1)).as_deref(), Some("X 12"));
        assert_eq!(m("X 11", Taille(12.46)).as_deref(), Some("X 12.5"));
        // Taille identique à ce qu'affiche le champ (une décimale) : rien à écrire. Sortir
        // du champ fait relire son texte à GTK (12,2 pour 12.25) sans action de l'utilisateur.
        assert_eq!(m("X 12.25", Taille(12.2)), None);
        assert_eq!(m("X 14", Taille(14.0)), None);
        assert_eq!(m("X 12.5", Taille(12.5)), None);
        // Une vraie modification s'écrit, même petite.
        assert_eq!(m("X 12.25", Taille(12.3)).as_deref(), Some("X 12.3"));
        assert_eq!(m("X 12.25", Taille(12.7)).as_deref(), Some("X 12.7"));
    }

    #[test]
    fn themes_ont_des_valeurs_connues() {
        for (v, _) in THEMES {
            let d = tempfile::tempdir().unwrap();
            let f = d.path().join("pupitre.toml");
            std::fs::write(&f, format!("theme = \"{v}\"\n")).unwrap();
            assert!(charger(&f).is_ok(), "{v}");
        }
    }
}
