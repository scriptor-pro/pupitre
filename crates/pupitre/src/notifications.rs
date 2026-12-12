// SPDX-License-Identifier: GPL-3.0-or-later
//! Notifications : indicateurs d'onglet (✓, ✗, ●) et bulles du bureau.
//!
//! Tout est silencieux. Une bulle est toujours doublée d'un indicateur d'onglet ou d'un
//! message dans la fenêtre ; le mode « Ne pas déranger » est celui du bureau (aucune urgence
//! « critique »). Les bulles passent par les notifications de GIO (locales, sans réseau).

use gtk::gio;
use gtk::prelude::*;
use pupitre_i18n::{ta, ArgI18n};
use pupitre_proto::SessionId;
use std::rc::Rc;
use std::time::{Duration, Instant};

/// Au plus une bulle par onglet pendant cet intervalle.
pub const INTERVALLE_BULLES: Duration = Duration::from_secs(10);

/// Une commande n'est signalée par une bulle qu'au-delà de cette durée (en millisecondes).
pub const SEUIL_BULLE_COMMANDE_MS: u64 = 10_000;

/// Icône de la bulle : celle de l'application (voir `scripts/installer-bureau.sh`).
const ICONE: &str = "fr.pupitre.Pupitre";

/// Ce qu'un onglet non affiché signale à l'utilisateur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Indicateur {
    #[default]
    Aucun,
    /// Commande finie avec succès (✓).
    Reussi,
    /// Commande finie en échec (✗).
    Echec,
    /// Notification d'un programme ou cloche (●).
    Signale,
}

impl Indicateur {
    /// Marque placée devant le titre de l'onglet (vide pour `Aucun`).
    pub fn marque(self) -> &'static str {
        match self {
            Indicateur::Aucun => "",
            Indicateur::Reussi => "✓ ",
            Indicateur::Echec => "✗ ",
            Indicateur::Signale => "● ",
        }
    }

    /// Indicateur dont `texte` porte la marque, et le texte sans la marque.
    pub fn separer(texte: &str) -> (Indicateur, &str) {
        for i in [Indicateur::Reussi, Indicateur::Echec, Indicateur::Signale] {
            if let Some(reste) = texte.strip_prefix(i.marque()) {
                return (i, reste);
            }
        }
        (Indicateur::Aucun, texte)
    }

    /// Nom accessible de l'onglet : « titre, commande réussie », « titre, commande en
    /// échec », « titre, notification » (« titre, cloche » pour la cloche, voir `Onglet`).
    pub fn nom_accessible(self, titre: &str) -> String {
        let cle = match self {
            Indicateur::Aucun => return titre.to_string(),
            Indicateur::Reussi => "onglet-nom-reussi",
            Indicateur::Echec => "onglet-nom-echec",
            Indicateur::Signale => "onglet-nom-notification",
        };
        ta(cle, &[("titre", ArgI18n::from(titre))])
    }

    /// Infobulle de l'étiquette de l'onglet.
    pub fn infobulle(self, titre: &str) -> String {
        let cle = match self {
            Indicateur::Aucun => return titre.to_string(),
            Indicateur::Reussi => "onglet-infobulle-reussi",
            Indicateur::Echec => "onglet-infobulle-echec",
            Indicateur::Signale => "onglet-infobulle-notification",
        };
        ta(cle, &[("titre", ArgI18n::from(titre))])
    }
}

/// Une bulle de bureau à envoyer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bulle {
    /// Identifiant de la notification : `onglet-<session>` (une nouvelle bulle du même
    /// onglet remplace la précédente).
    pub id: String,
    pub session: SessionId,
    pub titre: String,
    pub corps: String,
}

/// Fonction d'envoi des bulles (remplaçable par les tests).
pub type EnvoiBulle = Rc<dyn Fn(&Bulle)>;

/// Une bulle est permise si aucune n'est partie de cet onglet depuis `INTERVALLE_BULLES`.
pub fn bulle_permise(dernier: Option<Instant>, maintenant: Instant) -> bool {
    dernier.is_none_or(|d| {
        maintenant
            .checked_duration_since(d)
            .is_none_or(|ecoule| ecoule >= INTERVALLE_BULLES)
    })
}

/// Identifiant de la bulle d'un onglet.
pub fn id_bulle(session: SessionId) -> String {
    format!("onglet-{session}")
}

/// Délai accordé à chaque question posée au bus pour savoir si le démon de notifications
/// interprète le balisage (une seule fois, à la première bulle).
const DELAI_DEMON_MS: i32 = 500;

/// Corps tel qu'envoyé au démon : échappé (`&lt;`…) s'il interprète le balisage, sinon tel
/// quel. Le texte vient souvent d'un programme (OSC 9/777, y compris d'un serveur distant) :
/// il ne doit pas pouvoir mettre en forme la bulle ni y glisser un lien cliquable.
pub fn corps_pour_demon(corps: &str, balisage: bool) -> String {
    if balisage {
        gtk::glib::markup_escape_text(corps).to_string()
    } else {
        corps.to_string()
    }
}

/// GIO passe par le portail (bac à sable, ou `GIO_USE_PORTALS=1`) : corps en texte brut.
fn portail_utilise() -> bool {
    std::env::var_os("GIO_USE_PORTALS").is_some_and(|v| v == "1")
        || std::path::Path::new("/.flatpak-info").exists()
        || std::env::var_os("SNAP").is_some()
}

/// Le démon qui recevra les bulles de GIO interprète-t-il le balisage du corps ? Vrai
/// seulement si GIO lui parle directement (ni portail, ni `org.gtk.Notifications` de GNOME
/// Shell, qui reçoit du texte brut) et qu'il annonce `body-markup` (xfce4-notifyd, par
/// exemple). Le titre est du texte brut pour tous (spécification ; vérifié avec
/// xfce4-notifyd 0.9.7) : il n'est jamais échappé. Faux en cas d'erreur.
pub fn demon_interprete_le_balisage(bus: &gio::DBusConnection) -> bool {
    if portail_utilise() {
        return false;
    }
    let appel = |dest: &str, chemin: &str, iface: &str, methode: &str, args, retour: &str| {
        bus.call_sync(
            Some(dest),
            chemin,
            iface,
            methode,
            args,
            Some(gtk::glib::VariantTy::new(retour).ok()?),
            gio::DBusCallFlags::NONE,
            DELAI_DEMON_MS,
            gio::Cancellable::NONE,
        )
        .ok()
    };
    let nom_gtk = ("org.gtk.Notifications",).to_variant();
    let gtk_present = appel(
        "org.freedesktop.DBus",
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
        "NameHasOwner",
        Some(&nom_gtk),
        "(b)",
    )
    .and_then(|v| v.get::<(bool,)>());
    if gtk_present != Some((false,)) {
        return false;
    }
    appel(
        "org.freedesktop.Notifications",
        "/org/freedesktop/Notifications",
        "org.freedesktop.Notifications",
        "GetCapabilities",
        None,
        "(as)",
    )
    .and_then(|v| v.get::<(Vec<String>,)>())
    .is_some_and(|(c,)| c.iter().any(|x| x == "body-markup"))
}

/// Envoi réel : notification GIO, avec pour action par défaut `app.montrer-onglet` (le clic
/// sur la bulle montre la fenêtre et l'onglet). Le corps est échappé si le démon interprète
/// le balisage (question posée à la première bulle, puis gardée).
pub fn envoi_reel(app: &gtk::Application) -> EnvoiBulle {
    let app = app.downgrade();
    let balisage: std::cell::Cell<Option<bool>> = std::cell::Cell::new(None);
    Rc::new(move |b: &Bulle| {
        let Some(app) = app.upgrade() else { return };
        let avec_balisage = balisage.get().unwrap_or_else(|| {
            let v = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE)
                .is_ok_and(|bus| demon_interprete_le_balisage(&bus));
            balisage.set(Some(v));
            v
        });
        let n = gio::Notification::new(&b.titre);
        n.set_body(Some(&corps_pour_demon(&b.corps, avec_balisage)));
        n.set_icon(&gio::ThemedIcon::new(ICONE));
        n.set_priority(gio::NotificationPriority::Normal);
        n.set_default_action_and_target_value("app.montrer-onglet", Some(&b.session.to_variant()));
        app.send_notification(Some(&b.id), &n);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corps_echappe_si_balisage() {
        assert_eq!(
            corps_pour_demon("a <b>x</b> & \"c\"", true),
            "a &lt;b&gt;x&lt;/b&gt; &amp; &quot;c&quot;"
        );
        assert_eq!(corps_pour_demon("a <b>x</b> & c", false), "a <b>x</b> & c");
        assert_eq!(
            corps_pour_demon("Commande terminée", true),
            "Commande terminée"
        );
    }

    #[test]
    fn bulle_permise_intervalle() {
        let t0 = Instant::now();
        assert!(bulle_permise(None, t0), "première bulle");
        assert!(!bulle_permise(Some(t0), t0), "même instant");
        assert!(!bulle_permise(Some(t0), t0 + Duration::from_secs(9)));
        assert!(!bulle_permise(
            Some(t0),
            t0 + INTERVALLE_BULLES - Duration::from_millis(1)
        ));
        assert!(bulle_permise(Some(t0), t0 + INTERVALLE_BULLES));
        assert!(bulle_permise(Some(t0), t0 + Duration::from_secs(60)));
        // Horloge qui « recule » (instant antérieur) : pas de plantage, bulle permise.
        assert!(bulle_permise(Some(t0 + Duration::from_secs(5)), t0));
    }

    #[test]
    fn marques_separees() {
        assert_eq!(
            Indicateur::separer("✓ essai"),
            (Indicateur::Reussi, "essai")
        );
        assert_eq!(Indicateur::separer("✗ essai"), (Indicateur::Echec, "essai"));
        assert_eq!(
            Indicateur::separer("● essai"),
            (Indicateur::Signale, "essai")
        );
        assert_eq!(Indicateur::separer("essai"), (Indicateur::Aucun, "essai"));
    }

    #[test]
    fn identifiant_par_onglet() {
        assert_eq!(id_bulle(7), "onglet-7");
    }
}
