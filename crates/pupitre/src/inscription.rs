// SPDX-License-Identifier: GPL-3.0-or-later
//! Annonce de la fenêtre quand Pupitre s'inscrit tard auprès du lecteur d'écran.
//!
//! GTK n'inscrit l'application sur le bureau AT-SPI qu'une fois sa première fenêtre affichée,
//! et de façon asynchrone. Sur une machine chargée (relance après un plantage, par exemple),
//! la fenêtre peut devenir active **avant** que l'inscription soit faite : Orca reçoit alors
//! l'activation d'une application qu'il ne connaît pas encore, l'ignore, et ne dit rien.
//!
//! Au lancement ordinaire, Orca s'en remet : le shell donne son titre à la fenêtre et Orca
//! annonce ce titre (8 lancements sur 8 sous Orca, inscription 1,5 à 6 s après l'activation).
//! À la **reprise** après un plantage de l'interface, les titres sont rendus d'un coup, avant
//! l'inscription, et Orca reste muet. Pupitre écoute donc le bus d'accessibilité : quand le
//! registre annonce sa propre inscription, si c'est une reprise et qu'une fenêtre était déjà
//! active, il annonce lui-même le titre de la fenêtre active. Une annonce en double reste
//! possible dans ce cas rare ; le silence juste après un plantage serait pire. Sans bus
//! d'accessibilité (aucun lecteur d'écran), rien ne se passe.

use gtk::gio;
use gtk::glib;
use gtk::prelude::*;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::{Duration, Instant};

/// Au-delà, l'écoute s'arrête : l'inscription a eu lieu sans être vue, ou n'aura pas lieu.
const DUREE_ECOUTE: Duration = Duration::from_secs(20);
/// Délai laissé au lecteur d'écran pour prendre connaissance de l'application inscrite.
const DELAI_ANNONCE: Duration = Duration::from_millis(400);
/// Délai maximal de chaque appel au bus.
const DELAI_APPEL_MS: i32 = 2000;

const REGISTRE: &str = "org.a11y.atspi.Registry";
const RACINE: &str = "/org/a11y/atspi/accessible/root";

thread_local! {
    static REPRISE: Cell<bool> = const { Cell::new(false) };
}

/// À appeler quand l'interface rattache des sessions existantes (reprise après plantage).
pub fn signaler_reprise() {
    REPRISE.with(|r| r.set(true));
}

/// Faut-il annoncer la fenêtre active ? Oui pour une reprise dont une fenêtre est devenue
/// active avant l'inscription.
pub fn annonce_necessaire(reprise: bool, activee: Option<Instant>, inscrite: Instant) -> bool {
    reprise && activee.is_some_and(|a| a <= inscrite)
}

/// Démarre l'écoute pour `app` : à appeler au démarrage, avant d'afficher la première fenêtre.
pub fn surveiller(app: &gtk::Application) {
    let activee: Rc<Cell<Option<Instant>>> = Rc::new(Cell::new(None));
    {
        let activee = activee.clone();
        app.connect_window_added(move |_, w| {
            let activee = activee.clone();
            let noter = move |w: &gtk::Window| {
                if w.is_active() && activee.get().is_none() {
                    activee.set(Some(Instant::now()));
                }
            };
            noter(w);
            w.connect_is_active_notify(noter);
        });
    }
    let app = app.downgrade();
    glib::spawn_future_local(async move {
        // Toute erreur (pas de bus d'accessibilité, registre absent…) : rien à faire.
        let _ = ecouter(app, activee).await;
    });
}

async fn ecouter(
    app: glib::WeakRef<gtk::Application>,
    activee: Rc<Cell<Option<Instant>>>,
) -> Result<(), glib::Error> {
    let session = gio::bus_get_future(gio::BusType::Session).await?;
    let adresse = session
        .call_future(
            Some("org.a11y.Bus"),
            "/org/a11y/bus",
            "org.a11y.Bus",
            "GetAddress",
            None,
            Some(glib::VariantTy::new("(s)").map_err(erreur)?),
            gio::DBusCallFlags::NONE,
            DELAI_APPEL_MS,
        )
        .await?;
    let Some((adresse,)) = adresse.get::<(String,)>() else {
        return Ok(());
    };
    let bus = gio::DBusConnection::for_address_future(
        &adresse,
        gio::DBusConnectionFlags::AUTHENTICATION_CLIENT
            | gio::DBusConnectionFlags::MESSAGE_BUS_CONNECTION,
        None,
    )
    .await?;
    let pid = std::process::id();

    // Abonnement d'abord, vérification ensuite : aucune inscription ne passe entre les deux.
    let ajouts = Ajouts::default();
    let file = ajouts.clone();
    let abonnement = bus.subscribe_to_signal(
        Some(REGISTRE),
        Some("org.a11y.atspi.Event.Object"),
        Some("ChildrenChanged"),
        Some(RACINE),
        None,
        gio::DBusSignalFlags::NONE,
        move |signal| {
            let corps = signal.parameters;
            // (siiva{sv}) : détail « add », puis l'enfant ajouté (bus, chemin) dans le v.
            if corps.child_value(0).str() != Some("add") {
                return;
            }
            let enfant = corps
                .child_value(3)
                .as_variant()
                .and_then(|v| v.get::<(String, glib::variant::ObjectPath)>());
            if let Some((nom, _)) = enfant {
                file.ajouter(nom);
            }
        },
    );

    let resultat = async {
        // Déjà inscrite avant que l'écoute soit prête : l'heure de l'inscription est inconnue,
        // elle est prise égale à maintenant (une fenêtre déjà active l'a été avant).
        if deja_inscrite(&bus, pid).await {
            annoncer_si_necessaire(&app, &activee, Instant::now()).await;
            return Ok(());
        }
        let fin = Instant::now() + DUREE_ECOUTE;
        loop {
            let reste = fin.saturating_duration_since(Instant::now());
            if reste.is_zero() {
                return Ok(());
            }
            let Some((nom, quand)) = ajouts.suivant(reste).await else {
                return Ok(());
            };
            if pid_de(&bus, &nom).await == Some(pid) {
                annoncer_si_necessaire(&app, &activee, quand).await;
                return Ok(());
            }
        }
    }
    .await;
    drop(abonnement);
    let _ = bus.close_future().await;
    resultat
}

/// Annonce le titre de la fenêtre active si `annonce_necessaire` (inscription à `inscrite`).
async fn annoncer_si_necessaire(
    app: &glib::WeakRef<gtk::Application>,
    activee: &Cell<Option<Instant>>,
    inscrite: Instant,
) {
    if !annonce_necessaire(REPRISE.with(Cell::get), activee.get(), inscrite) {
        return;
    }
    glib::timeout_future(DELAI_ANNONCE).await;
    let fenetre = app.upgrade().and_then(|a| fenetre_active(&a));
    if let Some((w, titre)) = fenetre.and_then(|w| w.title().map(|t| (w, t))) {
        w.announce(&titre, gtk::AccessibleAnnouncementPriority::Medium);
    }
}

/// Fenêtre active de Pupitre, s'il y en a une.
fn fenetre_active(app: &gtk::Application) -> Option<gtk::Window> {
    app.windows().into_iter().find(|w| w.is_active())
}

/// L'application de PID `pid` est-elle déjà parmi les enfants du bureau AT-SPI ?
async fn deja_inscrite(bus: &gio::DBusConnection, pid: u32) -> bool {
    let Ok(t) = glib::VariantTy::new("(a(so))") else {
        return false;
    };
    let Ok(r) = bus
        .call_future(
            Some(REGISTRE),
            RACINE,
            "org.a11y.atspi.Accessible",
            "GetChildren",
            None,
            Some(t),
            gio::DBusCallFlags::NONE,
            DELAI_APPEL_MS,
        )
        .await
    else {
        return false;
    };
    let Some((enfants,)) = r.get::<(Vec<(String, glib::variant::ObjectPath)>,)>() else {
        return false;
    };
    for (nom, _) in enfants {
        if pid_de(bus, &nom).await == Some(pid) {
            return true;
        }
    }
    false
}

/// PID du processus derrière le nom `nom` sur le bus.
async fn pid_de(bus: &gio::DBusConnection, nom: &str) -> Option<u32> {
    let r = bus
        .call_future(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            "org.freedesktop.DBus",
            "GetConnectionUnixProcessID",
            Some(&(nom,).to_variant()),
            Some(glib::VariantTy::new("(u)").ok()?),
            gio::DBusCallFlags::NONE,
            DELAI_APPEL_MS,
        )
        .await
        .ok()?;
    r.get::<(u32,)>().map(|(p,)| p)
}

fn erreur(e: impl std::fmt::Display) -> glib::Error {
    glib::Error::new(gio::IOErrorEnum::Failed, &e.to_string())
}

/// Applications ajoutées au bureau AT-SPI (nom sur le bus, heure de réception), du rappel du
/// signal à la boucle d'attente. Fil GTK uniquement.
#[derive(Clone, Default)]
struct Ajouts(Rc<RefCell<VecDeque<(String, Instant)>>>);

impl Ajouts {
    fn ajouter(&self, nom: String) {
        self.0.borrow_mut().push_back((nom, Instant::now()));
    }

    /// Prochain ajout, ou `None` après `delai`. La file est relue toutes les 50 ms.
    async fn suivant(&self, delai: Duration) -> Option<(String, Instant)> {
        let fin = Instant::now() + delai;
        loop {
            let prochain = self.0.borrow_mut().pop_front();
            if prochain.is_some() {
                return prochain;
            }
            if Instant::now() >= fin {
                return None;
            }
            glib::timeout_future(Duration::from_millis(50)).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reprise_activee_avant_inscription_annonce() {
        let t = Instant::now();
        assert!(annonce_necessaire(
            true,
            Some(t),
            t + Duration::from_millis(200)
        ));
        assert!(annonce_necessaire(true, Some(t), t));
    }

    #[test]
    fn reprise_inscrite_avant_activation_rien() {
        let t = Instant::now();
        assert!(!annonce_necessaire(
            true,
            Some(t + Duration::from_millis(200)),
            t
        ));
        assert!(!annonce_necessaire(true, None, t));
    }

    #[test]
    fn lancement_ordinaire_jamais() {
        // Orca annonce le titre donné par le shell : une annonce de plus ferait doublon.
        let t = Instant::now();
        assert!(!annonce_necessaire(
            false,
            Some(t),
            t + Duration::from_secs(5)
        ));
    }
}
