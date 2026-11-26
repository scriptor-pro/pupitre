// SPDX-License-Identifier: GPL-3.0-or-later
//! Disposition du clavier : indicateur à droite de la barre d'onglets de chaque fenêtre
//! (drapeau du pays, et variante quand la disposition n'est pas celle usuelle du pays), et
//! annonce au lecteur d'écran de chaque changement (même quand le bandeau est masqué). Un seul
//! [`SuiviDisposition`] par application : il écoute le clavier du siège par défaut et met à
//! jour le bandeau de toutes les fenêtres.
//!
//! GDK donne les noms lisibles des dispositions (« French (Dvorak) ») et l'indice de la
//! disposition active. `notify::layout-names` arrive en rafale sans changement réel : seul
//! un changement du nom de la disposition active est annoncé. Sans clavier (Weston sans
//! écran) ou avec une disposition illisible, le bandeau reste caché, sans erreur.

use crate::messages::annoncer;
use gtk::gdk;
use gtk::glib;
use gtk::prelude::*;
pub use pupitre_config::BandeauClavier;
use pupitre_i18n::{t, ta, ArgI18n};
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

/// Abréviations des langues (premier mot du nom de disposition), pour le mode « code ».
const CODES: &[(&str, &str)] = &[
    ("French", "fr"),
    ("English", "en"),
    ("German", "de"),
    ("Spanish", "es"),
    ("Italian", "it"),
    ("Dutch", "nl"),
    ("Portuguese", "pt"),
    ("Catalan", "ca"),
    ("Swedish", "sv"),
    ("Danish", "da"),
    ("Norwegian", "no"),
    ("Finnish", "fi"),
    ("Polish", "pl"),
    ("Czech", "cs"),
    ("Russian", "ru"),
    ("Greek", "el"),
    ("Turkish", "tr"),
    ("Japanese", "ja"),
    ("Korean", "ko"),
    ("Arabic", "ar"),
    ("Hebrew", "he"),
];

/// Pays de la disposition usuelle de chaque langue (premier mot du nom donné par le système).
const PAYS_DES_LANGUES: &[(&str, &str)] = &[
    ("French", "fr"),
    ("English", "us"),
    ("German", "de"),
    ("Italian", "it"),
    ("Spanish", "es"),
    ("Dutch", "nl"),
    ("Belgian", "be"),
    ("Irish", "ie"),
    ("Swedish", "se"),
    ("Danish", "dk"),
    ("Norwegian", "no"),
    ("Finnish", "fi"),
    ("Polish", "pl"),
    ("Ukrainian", "ua"),
    ("Russian", "ru"),
    ("Japanese", "jp"),
];

/// Langue suivie d'une région entre parenthèses (« English (UK) ») : pays de la région.
const REGIONS: &[(&str, &str, &str)] = &[
    ("English", "US", "us"),
    ("English", "UK", "gb"),
    ("German", "Switzerland", "ch"),
    ("French", "Switzerland", "ch"),
    ("German", "Austria", "at"),
];

/// Régions sans drapeau connu (« French (Canada) ») : le nom complet est affiché, plutôt que
/// le drapeau de la langue suivi de la région prise pour une variante.
const REGIONS_SANS_DRAPEAU: &[&str] = &[
    "Canada",
    "Latin American",
    "Brazil",
    "Portugal",
    "Australia",
    "South Africa",
    "India",
    "New Zealand",
    "Cameroon",
    "Morocco",
    "Mali",
    "Togo",
    "Algeria",
    "Democratic Republic of the Congo",
];

/// Variantes tenues pour la disposition usuelle du pays (drapeau seul).
const VARIANTES_USUELLES: &[(&str, &str)] = &[("fr", "AZERTY")];

/// Ce que montre l'indicateur de disposition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Affichage {
    /// Un texte seul (nom complet, code court, ou pays non reconnu).
    Texte(String),
    /// Le drapeau du pays (code ISO en minuscules), suivi de la variante s'il y en a une.
    Drapeau {
        pays: &'static str,
        variante: Option<String>,
    },
}

/// Pays et variante d'un nom de disposition donné par le système ; `None` si le pays n'est
/// pas reconnu.
fn drapeau_de(nom: &str) -> Option<(&'static str, Option<String>)> {
    let (mot, dedans) = match nom.split_once('(') {
        Some((mot, reste)) => (mot.trim(), reste.trim().trim_end_matches(')').trim()),
        None => (nom.trim(), ""),
    };
    // Région en tête des parenthèses : « UK » ou « UK, Dvorak ».
    let tete = |region: &str| {
        dedans == region
            || dedans
                .strip_prefix(region)
                .is_some_and(|r| r.starts_with(','))
    };
    let (pays, variante) =
        if let Some((_, region, pays)) = REGIONS.iter().find(|(l, r, _)| *l == mot && tete(r)) {
            let reste = dedans[region.len()..].trim_start_matches(',').trim();
            (*pays, reste)
        } else if REGIONS_SANS_DRAPEAU.iter().any(|r| tete(r)) {
            return None;
        } else {
            let (_, pays) = PAYS_DES_LANGUES.iter().find(|(l, _)| *l == mot)?;
            (*pays, dedans)
        };
    let usuelle = variante.is_empty() || VARIANTES_USUELLES.contains(&(pays, variante));
    Some((pays, (!usuelle).then(|| variante.to_owned())))
}

/// Ce que montre l'indicateur pour la disposition `actif` de `noms`. `None` : rien à
/// montrer (mode masqué, indice hors de la liste, nom vide).
pub fn affichage_disposition(
    noms: &[String],
    actif: i32,
    mode: BandeauClavier,
) -> Option<Affichage> {
    if mode != BandeauClavier::Drapeau {
        return texte_disposition(noms, actif, mode).map(Affichage::Texte);
    }
    let nom = texte_disposition(noms, actif, BandeauClavier::Nom)?;
    Some(match drapeau_de(&nom) {
        Some((pays, variante)) => Affichage::Drapeau { pays, variante },
        None => Affichage::Texte(nom),
    })
}

/// Dessin simplifié d'un drapeau (couleurs en 0xRRGGBB), lisible à la taille d'un texte.
#[derive(Debug, Clone, Copy)]
pub enum Dessin {
    /// Bandes verticales de même largeur.
    Verticales(&'static [u32]),
    /// Bandes horizontales : couleur et part de la hauteur.
    Horizontales(&'static [(u32, u32)]),
    /// Croix scandinave : fond, croix, liseré éventuel autour de la croix.
    Nordique(u32, u32, Option<u32>),
    Suisse,
    Japon,
    EtatsUnis,
    RoyaumeUni,
}

/// Dessin du drapeau d'un pays reconnu.
pub fn dessin_du_drapeau(pays: &str) -> Option<Dessin> {
    use Dessin::*;
    Some(match pays {
        "fr" => Verticales(&[0x0055A4, 0xFFFFFF, 0xEF4135]),
        "be" => Verticales(&[0x000000, 0xFDDA24, 0xEF3340]),
        "it" => Verticales(&[0x009246, 0xFFFFFF, 0xCE2B37]),
        "ie" => Verticales(&[0x169B62, 0xFFFFFF, 0xFF883E]),
        "de" => Horizontales(&[(0x000000, 1), (0xDD0000, 1), (0xFFCE00, 1)]),
        "nl" => Horizontales(&[(0xAE1C28, 1), (0xFFFFFF, 1), (0x21468B, 1)]),
        "at" => Horizontales(&[(0xC8102E, 1), (0xFFFFFF, 1), (0xC8102E, 1)]),
        "ru" => Horizontales(&[(0xFFFFFF, 1), (0x0039A6, 1), (0xD52B1E, 1)]),
        "pl" => Horizontales(&[(0xFFFFFF, 1), (0xDC143C, 1)]),
        "ua" => Horizontales(&[(0x0057B7, 1), (0xFFD700, 1)]),
        "es" => Horizontales(&[(0xAA151B, 1), (0xF1BF00, 2), (0xAA151B, 1)]),
        "se" => Nordique(0x006AA7, 0xFECC00, None),
        "dk" => Nordique(0xC8102E, 0xFFFFFF, None),
        "no" => Nordique(0xBA0C2F, 0x00205B, Some(0xFFFFFF)),
        "fi" => Nordique(0xFFFFFF, 0x002F6C, None),
        "ch" => Suisse,
        "jp" => Japon,
        "us" => EtatsUnis,
        "gb" => RoyaumeUni,
        _ => return None,
    })
}

/// Largeur et hauteur du drapeau dessiné, en pixels.
const DRAPEAU_LARGEUR: i32 = 21;
const DRAPEAU_HAUTEUR: i32 = 14;

fn couleur(cr: &gtk::cairo::Context, c: u32) {
    let comp = |d: u32| f64::from((c >> d) & 0xFF) / 255.0;
    cr.set_source_rgb(comp(16), comp(8), comp(0));
}

/// Dessine `dessin` dans un rectangle `l` × `h` ; les erreurs de Cairo sont ignorées (un
/// drapeau incomplet ne doit rien empêcher).
fn dessiner(cr: &gtk::cairo::Context, l: f64, h: f64, dessin: Dessin) {
    let rect = |c: u32, x: f64, y: f64, w: f64, hh: f64| {
        couleur(cr, c);
        cr.rectangle(x, y, w, hh);
        let _ = cr.fill();
    };
    match dessin {
        Dessin::Verticales(bandes) => {
            let w = l / bandes.len() as f64;
            for (i, c) in bandes.iter().enumerate() {
                rect(*c, w * i as f64, 0.0, w + 0.5, h);
            }
        }
        Dessin::Horizontales(bandes) => {
            let total: u32 = bandes.iter().map(|(_, p)| p).sum();
            let mut y = 0.0;
            for (c, p) in bandes {
                let hh = h * f64::from(*p) / f64::from(total);
                rect(*c, 0.0, y, l, hh + 0.5);
                y += hh;
            }
        }
        Dessin::Nordique(fond, croix, lisere) => {
            rect(fond, 0.0, 0.0, l, h);
            let (x, e) = (l * 0.3, h * 0.2);
            if let Some(b) = lisere {
                rect(b, x - e * 0.5, 0.0, e * 2.0, h);
                rect(b, 0.0, h / 2.0 - e, l, e * 2.0);
            }
            rect(croix, x, 0.0, e, h);
            rect(croix, 0.0, h / 2.0 - e / 2.0, l, e);
        }
        Dessin::Suisse => {
            rect(0xDA291C, 0.0, 0.0, l, h);
            let (b, e) = (h * 0.6, h * 0.2);
            rect(0xFFFFFF, l / 2.0 - e / 2.0, h / 2.0 - b / 2.0, e, b);
            rect(0xFFFFFF, l / 2.0 - b / 2.0, h / 2.0 - e / 2.0, b, e);
        }
        Dessin::Japon => {
            rect(0xFFFFFF, 0.0, 0.0, l, h);
            couleur(cr, 0xBC002D);
            cr.arc(l / 2.0, h / 2.0, h * 0.3, 0.0, std::f64::consts::TAU);
            let _ = cr.fill();
        }
        Dessin::EtatsUnis => {
            let b = h / 13.0;
            for i in 0..13 {
                let c = if i % 2 == 0 { 0xB22234 } else { 0xFFFFFF };
                rect(c, 0.0, b * f64::from(i), l, b + 0.5);
            }
            rect(0x3C3B6E, 0.0, 0.0, l * 0.4, b * 7.0);
        }
        Dessin::RoyaumeUni => {
            rect(0x012169, 0.0, 0.0, l, h);
            let diagonales = |c: u32, largeur: f64| {
                couleur(cr, c);
                cr.set_line_width(largeur);
                cr.move_to(0.0, 0.0);
                cr.line_to(l, h);
                cr.move_to(l, 0.0);
                cr.line_to(0.0, h);
                let _ = cr.stroke();
            };
            diagonales(0xFFFFFF, h * 0.2);
            diagonales(0xC8102E, h * 0.07);
            let (blanc, rouge) = (h / 3.0, h / 5.0);
            rect(0xFFFFFF, l / 2.0 - blanc / 2.0, 0.0, blanc, h);
            rect(0xFFFFFF, 0.0, h / 2.0 - blanc / 2.0, l, blanc);
            rect(0xC8102E, l / 2.0 - rouge / 2.0, 0.0, rouge, h);
            rect(0xC8102E, 0.0, h / 2.0 - rouge / 2.0, l, rouge);
        }
    }
    // Liseré discret : un drapeau blanc reste visible sur un fond clair.
    cr.set_source_rgba(0.5, 0.5, 0.5, 0.6);
    cr.set_line_width(1.0);
    cr.rectangle(0.5, 0.5, l - 1.0, h - 1.0);
    let _ = cr.stroke();
}

/// Indicateur de disposition d'une fenêtre : le drapeau, puis un texte (variante, ou nom
/// complet). Indicateur seul (ni focus ni action), rôle « status ». GTK 4.18 ne transmet ni
/// nom ni description d'un « status » : c'est l'étiquette qui porte, pour le lecteur
/// d'écran, le nom « Disposition du clavier : French (Dvorak) » ; le drapeau est décoratif.
#[derive(Clone)]
pub struct BandeauDisposition {
    boite: gtk::Box,
    drapeau: gtk::DrawingArea,
    etiquette: gtk::Label,
    pays: Rc<Cell<Option<&'static str>>>,
}

impl BandeauDisposition {
    fn new() -> Self {
        let boite = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(0)
            .accessible_role(gtk::AccessibleRole::Status)
            .margin_start(6)
            .margin_end(2)
            .valign(gtk::Align::Center)
            .focusable(false)
            .can_focus(false)
            .visible(false)
            .build();
        boite.set_tooltip_text(Some(&t("disposition-aide")));
        let drapeau = gtk::DrawingArea::builder()
            .content_width(DRAPEAU_LARGEUR)
            .content_height(DRAPEAU_HAUTEUR)
            .accessible_role(gtk::AccessibleRole::Presentation)
            .valign(gtk::Align::Center)
            .visible(false)
            .build();
        let pays: Rc<Cell<Option<&'static str>>> = Rc::new(Cell::new(None));
        drapeau.set_draw_func({
            let pays = pays.clone();
            move |_, cr, l, h| {
                if let Some(d) = pays.get().and_then(dessin_du_drapeau) {
                    dessiner(cr, f64::from(l), f64::from(h), d);
                }
            }
        });
        let etiquette = gtk::Label::builder()
            .focusable(false)
            .selectable(false)
            .build();
        boite.append(&drapeau);
        boite.append(&etiquette);
        BandeauDisposition {
            boite,
            drapeau,
            etiquette,
            pays,
        }
    }

    /// Le widget à placer dans la barre d'onglets.
    pub fn widget(&self) -> gtk::Widget {
        self.boite.clone().upcast()
    }

    /// Texte montré à côté du drapeau (vide s'il n'y en a pas).
    pub fn texte(&self) -> String {
        self.etiquette.label().to_string()
    }

    /// Pays du drapeau montré.
    pub fn pays(&self) -> Option<&'static str> {
        self.drapeau.is_visible().then(|| self.pays.get()).flatten()
    }

    /// L'indicateur est affiché.
    pub fn est_visible(&self) -> bool {
        self.boite.is_visible()
    }

    fn appliquer(&self, affichage: Option<Affichage>, nom: Option<&str>) {
        let (pays, texte) = match affichage {
            None => {
                self.boite.set_visible(false);
                return;
            }
            Some(Affichage::Texte(t)) => (None, Some(t)),
            Some(Affichage::Drapeau { pays, variante }) => (Some(pays), variante),
        };
        self.pays.set(pays);
        self.drapeau.set_visible(pays.is_some());
        self.drapeau.queue_draw();
        // L'étiquette reste visible même vide : elle porte le nom accessible.
        self.etiquette.set_label(texte.as_deref().unwrap_or(""));
        self.etiquette
            .set_margin_start(if texte.is_some() && pays.is_some() {
                6
            } else {
                0
            });
        if let Some(nom) = nom {
            let nom_accessible = ta("disposition-annonce", &[("nom", ArgI18n::from(nom))]);
            self.etiquette
                .update_property(&[gtk::accessible::Property::Label(&nom_accessible)]);
        }
        self.boite.set_visible(true);
    }
}

/// Nombre maximal d'annonces gardées pour les tests.
const ANNONCES_GARDEES: usize = 32;

/// Texte du bandeau pour la disposition `actif` de `noms`. `None` : rien à montrer (mode
/// masqué, indice hors de la liste, nom vide).
///
/// Mode `Nom` : le nom tel que donné par GTK. Mode `Code` : le mot avant la parenthèse
/// abrégé par `CODES`, suivi de la variante entre parenthèses en minuscules (« fr dvorak ») ;
/// une langue absente de la table garde son nom complet.
pub fn texte_disposition(noms: &[String], actif: i32, mode: BandeauClavier) -> Option<String> {
    if mode == BandeauClavier::Masque {
        return None;
    }
    let nom = noms.get(usize::try_from(actif).ok()?)?.trim();
    if nom.is_empty() {
        return None;
    }
    if matches!(mode, BandeauClavier::Nom | BandeauClavier::Drapeau) {
        return Some(nom.to_owned());
    }
    let (mot, variante) = match nom.split_once('(') {
        Some((mot, reste)) => (mot.trim(), Some(reste.trim_end_matches(')').trim())),
        None => (nom, None),
    };
    let Some((_, code)) = CODES.iter().find(|(m, _)| *m == mot) else {
        return Some(nom.to_owned());
    };
    match variante.filter(|v| !v.is_empty()) {
        Some(v) => Some(format!("{code} {}", v.to_lowercase())),
        None => Some((*code).to_owned()),
    }
}

/// Suivi unique de la disposition du clavier pour toute l'application.
pub struct SuiviDisposition {
    app: gtk::Application,
    mode: Cell<BandeauClavier>,
    noms: RefCell<Vec<String>>,
    actif: Cell<i32>,
    bandeaux: RefCell<Vec<BandeauDisposition>>,
    /// Une écoute est posée sur un clavier (évite d'en poser deux).
    branche: Cell<bool>,
    /// Attente de l'arrivée d'un clavier : siège et écoute de `device-added` (une seule).
    attente: RefCell<Option<(gdk::Seat, glib::SignalHandlerId)>>,
    /// Dernières annonces faites, pour les tests.
    annonces: RefCell<Vec<String>>,
}

impl SuiviDisposition {
    /// Lit la disposition actuelle (sans l'annoncer) et se met à l'écoute des changements.
    pub fn new(app: &gtk::Application, mode: BandeauClavier) -> Rc<Self> {
        let s = Rc::new(SuiviDisposition {
            app: app.clone(),
            mode: Cell::new(mode),
            noms: RefCell::new(Vec::new()),
            actif: Cell::new(-1),
            bandeaux: RefCell::new(Vec::new()),
            branche: Cell::new(false),
            attente: RefCell::new(None),
            annonces: RefCell::new(Vec::new()),
        });
        s.brancher();
        s
    }

    /// Clavier du siège par défaut ; `None` sans clavier (ou sans écran).
    fn clavier() -> Option<gdk::Device> {
        gdk::Display::default()?.default_seat()?.keyboard()
    }

    /// Se met à l'écoute du clavier s'il y en a un ; sinon attend l'arrivée d'un clavier.
    fn brancher(self: &Rc<Self>) {
        if self.branche.get() {
            return;
        }
        let Some(clavier) = Self::clavier() else {
            if self.attente.borrow().is_none() {
                if let Some(siege) = gdk::Display::default().and_then(|d| d.default_seat()) {
                    let faible = Rc::downgrade(self);
                    let id = siege.connect_device_added(move |_, _| {
                        if let Some(s) = faible.upgrade() {
                            s.brancher();
                        }
                    });
                    *self.attente.borrow_mut() = Some((siege, id));
                }
            }
            return;
        };
        self.branche.set(true);
        // Clavier trouvé : plus besoin d'attendre (l'emprunt est relâché avant la déconnexion).
        let attente = self.attente.borrow_mut().take();
        if let Some((siege, id)) = attente {
            siege.disconnect(id);
        }
        self.lire(&clavier, false);
        let faible: Weak<Self> = Rc::downgrade(self);
        clavier.connect_layout_names_notify({
            let faible = faible.clone();
            move |c| {
                if let Some(s) = faible.upgrade() {
                    s.lire(c, true);
                }
            }
        });
        clavier.connect_active_layout_index_notify(move |c| {
            if let Some(s) = faible.upgrade() {
                s.lire(c, true);
            }
        });
    }

    fn lire(&self, clavier: &gdk::Device, annoncer: bool) {
        let noms = clavier
            .layout_names()
            .iter()
            .map(|n| n.to_string())
            .collect();
        self.mettre_a_jour(noms, clavier.active_layout_index(), annoncer);
    }

    /// Nouvelle disposition : met à jour les bandeaux et annonce le changement réel du nom
    /// (jamais d'annonce si le nom ne change pas, si la disposition est illisible, ni si
    /// aucune disposition n'était encore connue : GDK donne parfois une liste vide au
    /// démarrage, puis les noms).
    fn mettre_a_jour(&self, noms: Vec<String>, actif: i32, annoncer: bool) {
        let avant = texte_disposition(&self.noms.borrow(), self.actif.get(), BandeauClavier::Nom);
        let apres = texte_disposition(&noms, actif, BandeauClavier::Nom);
        *self.noms.borrow_mut() = noms;
        self.actif.set(actif);
        self.rafraichir();
        if let (true, true, Some(nom), true) = (annoncer, avant.is_some(), &apres, apres != avant) {
            self.annoncer(nom);
        }
    }

    /// Annonce dans la fenêtre active (sinon la première fenêtre de l'application).
    fn annoncer(&self, nom: &str) {
        let texte = ta("disposition-annonce", &[("nom", ArgI18n::from(nom))]);
        let cible = self
            .app
            .active_window()
            .filter(|w| w.is::<gtk::ApplicationWindow>())
            .or_else(|| {
                self.app
                    .windows()
                    .into_iter()
                    .find(|w| w.is::<gtk::ApplicationWindow>())
            });
        if let Some(w) = cible {
            annoncer(&w, &texte);
        }
        let mut a = self.annonces.borrow_mut();
        if a.len() >= ANNONCES_GARDEES {
            a.remove(0);
        }
        a.push(texte);
    }

    /// Ce que montrent les indicateurs, selon le mode.
    pub fn affichage(&self) -> Option<Affichage> {
        affichage_disposition(&self.noms.borrow(), self.actif.get(), self.mode.get())
    }

    /// Nom complet de la disposition active.
    fn nom(&self) -> Option<String> {
        texte_disposition(&self.noms.borrow(), self.actif.get(), BandeauClavier::Nom)
    }

    /// Change le mode d'affichage (rechargement de la configuration).
    pub fn definir_mode(&self, mode: BandeauClavier) {
        if self.mode.replace(mode) != mode {
            self.rafraichir();
        }
    }

    /// Crée l'indicateur d'une fenêtre, suivi tant que la fenêtre vit.
    pub fn creer_bandeau(&self) -> BandeauDisposition {
        let b = BandeauDisposition::new();
        b.appliquer(self.affichage(), self.nom().as_deref());
        let mut v = self.bandeaux.borrow_mut();
        v.retain(|x| x.boite.root().is_some());
        v.push(b.clone());
        b
    }

    fn rafraichir(&self) {
        // Aucun emprunt pendant les appels GTK : ils peuvent ré-entrer.
        let bandeaux: Vec<BandeauDisposition> = {
            let mut v = self.bandeaux.borrow_mut();
            v.retain(|x| x.boite.root().is_some());
            v.clone()
        };
        let (affichage, nom) = (self.affichage(), self.nom());
        for b in bandeaux {
            b.appliquer(affichage.clone(), nom.as_deref());
        }
    }

    /// Dernières annonces faites, pour les tests.
    pub fn annonces(&self) -> Vec<String> {
        self.annonces.borrow().clone()
    }

    /// Simule un changement de disposition (Xvfb ignore les vrais changements).
    pub fn changer_pour_tests(&self, noms: &[&str], actif: i32) {
        let noms = noms.iter().map(|n| (*n).to_owned()).collect();
        self.mettre_a_jour(noms, actif, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noms(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn texte_disposition_cas() {
        let n = noms(&["French (Dvorak)", "English (US)", "German", "Esperanto"]);
        // Nom : tel que donné par GTK.
        assert_eq!(
            texte_disposition(&n, 0, BandeauClavier::Nom).as_deref(),
            Some("French (Dvorak)")
        );
        assert_eq!(
            texte_disposition(&n, 2, BandeauClavier::Nom).as_deref(),
            Some("German")
        );
        // Code : mot abrégé, variante en minuscules.
        assert_eq!(
            texte_disposition(&n, 0, BandeauClavier::Code).as_deref(),
            Some("fr dvorak")
        );
        assert_eq!(
            texte_disposition(&n, 1, BandeauClavier::Code).as_deref(),
            Some("en us")
        );
        assert_eq!(
            texte_disposition(&n, 2, BandeauClavier::Code).as_deref(),
            Some("de")
        );
        // Langue absente de la table : le nom.
        assert_eq!(
            texte_disposition(&n, 3, BandeauClavier::Code).as_deref(),
            Some("Esperanto")
        );
        // Masqué : rien à afficher.
        assert_eq!(texte_disposition(&n, 0, BandeauClavier::Masque), None);
        // Index hors bornes, liste vide, nom vide : rien, sans erreur.
        assert_eq!(texte_disposition(&n, -1, BandeauClavier::Nom), None);
        assert_eq!(texte_disposition(&n, 4, BandeauClavier::Nom), None);
        assert_eq!(texte_disposition(&[], 0, BandeauClavier::Nom), None);
        assert_eq!(
            texte_disposition(&noms(&["  "]), 0, BandeauClavier::Nom),
            None
        );
    }

    #[test]
    fn codes_des_langues_courantes() {
        for (nom, code) in [
            ("French", "fr"),
            ("English (UK)", "en uk"),
            ("German", "de"),
            ("Spanish", "es"),
            ("Italian", "it"),
            ("Dutch", "nl"),
            ("Portuguese (Brazil)", "pt brazil"),
        ] {
            assert_eq!(
                texte_disposition(&noms(&[nom]), 0, BandeauClavier::Code).as_deref(),
                Some(code),
                "{nom}"
            );
        }
    }

    fn drapeau(pays: &'static str, variante: Option<&str>) -> Option<Affichage> {
        Some(Affichage::Drapeau {
            pays,
            variante: variante.map(str::to_owned),
        })
    }

    #[test]
    fn drapeau_seul_pour_la_disposition_usuelle() {
        for (nom, pays) in [
            ("French", "fr"),
            ("French (AZERTY)", "fr"),
            ("English (US)", "us"),
            ("English (UK)", "gb"),
            ("German", "de"),
            ("German (Switzerland)", "ch"),
            ("French (Switzerland)", "ch"),
            ("German (Austria)", "at"),
            ("Belgian", "be"),
            ("Spanish", "es"),
            ("Italian", "it"),
        ] {
            assert_eq!(
                affichage_disposition(&noms(&[nom]), 0, BandeauClavier::Drapeau),
                drapeau(pays, None),
                "{nom}"
            );
        }
    }

    #[test]
    fn drapeau_et_variante_sinon() {
        for (nom, pays, variante) in [
            ("French (Dvorak)", "fr", "Dvorak"),
            ("French (BEPO)", "fr", "BEPO"),
            ("French (BEPO, AFNOR)", "fr", "BEPO, AFNOR"),
            ("English (Dvorak)", "us", "Dvorak"),
            (
                "English (US, intl., with dead keys)",
                "us",
                "intl., with dead keys",
            ),
            ("English (UK, Dvorak)", "gb", "Dvorak"),
            ("German (Switzerland, no dead keys)", "ch", "no dead keys"),
        ] {
            assert_eq!(
                affichage_disposition(&noms(&[nom]), 0, BandeauClavier::Drapeau),
                drapeau(pays, Some(variante)),
                "{nom}"
            );
        }
    }

    #[test]
    fn nom_complet_si_pays_inconnu() {
        for nom in [
            "Esperanto",
            "French (Canada)",
            "Spanish (Latin American)",
            "Français",
        ] {
            assert_eq!(
                affichage_disposition(&noms(&[nom]), 0, BandeauClavier::Drapeau),
                Some(Affichage::Texte(nom.to_owned())),
                "{nom}"
            );
        }
    }

    #[test]
    fn affichage_des_autres_modes() {
        let n = noms(&["French (Dvorak)"]);
        assert_eq!(
            affichage_disposition(&n, 0, BandeauClavier::Nom),
            Some(Affichage::Texte("French (Dvorak)".into()))
        );
        assert_eq!(
            affichage_disposition(&n, 0, BandeauClavier::Code),
            Some(Affichage::Texte("fr dvorak".into()))
        );
        assert_eq!(affichage_disposition(&n, 0, BandeauClavier::Masque), None);
        assert_eq!(affichage_disposition(&n, 3, BandeauClavier::Drapeau), None);
        assert_eq!(affichage_disposition(&[], 0, BandeauClavier::Drapeau), None);
    }

    /// Chaque pays reconnu a un drapeau dessinable.
    #[test]
    fn chaque_pays_a_son_drapeau() {
        let pays = PAYS_DES_LANGUES
            .iter()
            .map(|(_, p)| *p)
            .chain(REGIONS.iter().map(|(_, _, p)| *p));
        for p in pays {
            assert!(dessin_du_drapeau(p).is_some(), "{p}");
        }
    }
}
