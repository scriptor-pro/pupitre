// SPDX-License-Identifier: GPL-3.0-or-later
//! Mode d'un onglet (root, SSH, admin) côté fenêtre : combinaison du mode envoyé par le fond,
//! de la détection de root distant et de la liste des administrateurs ; textes associés.

use pupitre_config::ReglagesModes;
use pupitre_i18n::{t, ta, ArgI18n};
use pupitre_proto::CibleSsh;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Genre {
    #[default]
    Aucun,
    Ssh,
    Admin,
    Root,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct ModeOnglet {
    pub genre: Genre,
    pub cible: Option<CibleSsh>,
    pub root_distant: bool,
}

/// Combine le mode du fond et la détection de root distant (priorité : SSH d'abord).
pub fn combiner(
    root_local: bool,
    ssh: Option<&CibleSsh>,
    root_distant: bool,
    reglages: &ReglagesModes,
) -> ModeOnglet {
    if !reglages.indiquer {
        return ModeOnglet::default();
    }
    if let Some(c) = ssh {
        let genre = if root_distant {
            Genre::Root
        } else if reglages.est_admin(&c.utilisateur, &c.alias, &c.hote) {
            Genre::Admin
        } else {
            Genre::Ssh
        };
        return ModeOnglet {
            genre,
            cible: Some(c.clone()),
            root_distant,
        };
    }
    ModeOnglet {
        genre: if root_local {
            Genre::Root
        } else {
            Genre::Aucun
        },
        cible: None,
        root_distant: false,
    }
}

/// Heuristique de root distant : titre ou ligne du curseur.
pub fn ressemble_a_root(titre: Option<&str>, ligne_curseur: &str) -> bool {
    if titre.is_some_and(|t| t.starts_with("root@")) {
        return true;
    }
    ligne_curseur.starts_with("root@") || ligne_curseur.trim_end().ends_with('#')
}

fn cible_texte(c: &CibleSsh) -> String {
    format!("{}@{}", c.utilisateur, c.alias)
}

/// Texte de l'étiquette d'onglet ; `renomme` : `titre` est un nom donné par l'utilisateur.
pub fn etiquette(mode: &ModeOnglet, titre: &str, renomme: bool) -> String {
    let sep = t("mode-separateur");
    let mot = |m: &str| t(m);
    match (mode.genre, &mode.cible) {
        (Genre::Aucun, _) => titre.to_string(),
        (Genre::Ssh, Some(c)) => format!(
            "⇄ {}",
            if renomme {
                titre.into()
            } else {
                cible_texte(c)
            }
        ),
        (Genre::Admin, Some(c)) => {
            let reste = if renomme {
                titre.into()
            } else {
                format!("⇄ {}", cible_texte(c))
            };
            format!("⚑ {}{sep}{reste}", mot("mode-mot-admin"))
        }
        (Genre::Root, Some(c)) => {
            let reste = if renomme {
                titre.into()
            } else {
                format!("⇄ {}", c.alias)
            };
            format!("⚠ {}{sep}{reste}", mot("mode-mot-root"))
        }
        (Genre::Root, None) => format!("⚠ {}{sep}{titre}", t("mode-mot-root")),
        // Ssh ou Admin sans cible : ne devrait pas arriver, on retombe sur le titre.
        _ => titre.to_string(),
    }
}

/// Nom accessible : titre affiché sans symboles, puis le mode en mots.
pub fn nom_accessible(mode: &ModeOnglet, titre_affiche: &str) -> String {
    let a = [("titre", ArgI18n::from(titre_affiche))];
    match (mode.genre, mode.root_distant || mode.cible.is_some()) {
        (Genre::Aucun, _) => titre_affiche.to_string(),
        (Genre::Ssh, _) => ta("mode-nom-ssh", &a),
        (Genre::Admin, _) => ta("mode-nom-admin", &a),
        (Genre::Root, true) => ta("mode-nom-root-distant", &a),
        (Genre::Root, false) => ta("mode-nom-root", &a),
    }
}

/// Annonce (Orca) lors d'un changement de mode ; `None` si rien à dire.
pub fn annonce(avant: &ModeOnglet, apres: &ModeOnglet) -> Option<String> {
    if avant == apres {
        return None;
    }
    match (avant.genre, apres.genre) {
        (a, Genre::Root) if a != Genre::Root => Some(t("mode-annonce-root")),
        (Genre::Root, b) if b != Genre::Root => Some(t("mode-annonce-fin-root")),
        (_, Genre::Ssh) if avant.genre != Genre::Ssh || avant.cible != apres.cible => {
            apres.cible.as_ref().map(annonce_ssh)
        }
        (a, Genre::Admin) if a != Genre::Admin => Some(t("mode-annonce-admin")),
        // Admin -> Admin vers une autre cible : comme Ssh -> Ssh.
        (Genre::Admin, Genre::Admin) if avant.cible != apres.cible => {
            apres.cible.as_ref().map(|c| {
                ta(
                    "mode-annonce-admin-ssh",
                    &[("cible", ArgI18n::from(cible_texte(c)))],
                )
            })
        }
        _ => None,
    }
}

fn annonce_ssh(c: &CibleSsh) -> String {
    ta(
        "mode-annonce-ssh",
        &[("cible", ArgI18n::from(cible_texte(c)))],
    )
}

/// Infobulle de l'onglet ; `None` sans mode.
pub fn infobulle(mode: &ModeOnglet, _titre: &str) -> Option<String> {
    let cible = || {
        mode.cible
            .as_ref()
            .map(|c| ArgI18n::from(cible_texte(c)))
            .unwrap_or_else(|| ArgI18n::from(""))
    };
    match mode.genre {
        Genre::Aucun => None,
        Genre::Root => Some(match &mode.cible {
            Some(_) => ta("mode-infobulle-root-distant", &[("cible", cible())]),
            None => t("mode-infobulle-root"),
        }),
        Genre::Ssh => Some(ta("mode-infobulle-ssh", &[("cible", cible())])),
        Genre::Admin => Some(ta("mode-infobulle-admin", &[("cible", cible())])),
    }
}

/// Préfixe du titre de fenêtre (« ROOT · », « ADMIN · » ou rien).
pub fn prefixe_fenetre(genre: Genre) -> String {
    match genre {
        Genre::Root => format!("{}{}", t("mode-mot-root"), t("mode-separateur")),
        Genre::Admin => format!("{}{}", t("mode-mot-admin"), t("mode-separateur")),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cible() -> CibleSsh {
        CibleSsh {
            alias: "serveur-web".into(),
            utilisateur: "deploy".into(),
            hote: "10.0.0.5".into(),
        }
    }
    fn reg(admins: &[&str]) -> ReglagesModes {
        ReglagesModes {
            indiquer: true,
            admins: admins.iter().map(|s| s.to_string()).collect(),
        }
    }
    fn mode(genre: Genre, avec_cible: bool, rd: bool) -> ModeOnglet {
        ModeOnglet {
            genre,
            cible: avec_cible.then(cible),
            root_distant: rd,
        }
    }

    #[test]
    fn combiner_priorites() {
        let c = cible();
        let r = reg(&["deploy"]);
        assert_eq!(combiner(false, None, false, &r).genre, Genre::Aucun);
        assert_eq!(combiner(true, None, false, &r).genre, Genre::Root);
        assert_eq!(combiner(false, Some(&c), false, &r).genre, Genre::Admin);
        assert_eq!(
            combiner(false, Some(&c), false, &reg(&[])).genre,
            Genre::Ssh
        );
        assert_eq!(combiner(false, Some(&c), true, &r).genre, Genre::Root);
        // sudo ssh : root local mais connexion SSH -> Ssh
        let m = combiner(true, Some(&c), false, &reg(&[]));
        assert_eq!(m.genre, Genre::Ssh);
        assert!(m.cible.is_some());
        let mut off = reg(&["deploy"]);
        off.indiquer = false;
        assert_eq!(combiner(true, Some(&c), true, &off), ModeOnglet::default());
    }

    #[test]
    fn detection_root() {
        assert!(ressemble_a_root(None, "root@srv:~# "));
        assert!(!ressemble_a_root(None, "deploy@srv:~$ "));
        assert!(ressemble_a_root(None, "[root@srv ~]#"));
        assert!(ressemble_a_root(Some("root@srv: ~"), ""));
        assert!(!ressemble_a_root(None, ""));
        // Faux positif accepté : une ligne « # » seule.
        assert!(ressemble_a_root(None, "#"));
        assert!(!ressemble_a_root(None, "   "));
        assert!(ressemble_a_root(None, "  root@x:~# "));
    }

    #[test]
    fn etiquettes() {
        assert_eq!(
            etiquette(&mode(Genre::Aucun, false, false), "/etc", false),
            "/etc"
        );
        assert_eq!(
            etiquette(&mode(Genre::Ssh, true, false), "x", false),
            "⇄ deploy@serveur-web"
        );
        assert_eq!(
            etiquette(&mode(Genre::Admin, true, false), "x", false),
            "⚑ ADMIN · ⇄ deploy@serveur-web"
        );
        assert_eq!(
            etiquette(&mode(Genre::Root, false, false), "/etc", false),
            "⚠ ROOT · /etc"
        );
        assert_eq!(
            etiquette(&mode(Genre::Root, true, true), "x", false),
            "⚠ ROOT · ⇄ serveur-web"
        );
        assert_eq!(
            etiquette(&mode(Genre::Ssh, true, false), "Prod", true),
            "⇄ Prod"
        );
        assert_eq!(
            etiquette(&mode(Genre::Admin, true, false), "Prod", true),
            "⚑ ADMIN · Prod"
        );
        assert_eq!(
            etiquette(&mode(Genre::Root, false, false), "Prod", true),
            "⚠ ROOT · Prod"
        );
    }

    #[test]
    fn annonces() {
        let aucun = ModeOnglet::default();
        let root = mode(Genre::Root, false, false);
        let ssh = mode(Genre::Ssh, true, false);
        let admin = mode(Genre::Admin, true, false);
        assert_eq!(annonce(&aucun, &root).as_deref(), Some("Root"));
        assert_eq!(annonce(&root, &aucun).as_deref(), Some("Fin de root"));
        assert_eq!(
            annonce(&aucun, &ssh).as_deref(),
            Some("Connexion SSH à deploy@serveur-web")
        );
        assert_eq!(annonce(&ssh, &aucun), None);
        assert_eq!(annonce(&ssh, &root).as_deref(), Some("Root"));
        assert_eq!(annonce(&root, &ssh).as_deref(), Some("Fin de root"));
        assert_eq!(annonce(&ssh, &admin).as_deref(), Some("Admin"));
        assert_eq!(annonce(&aucun, &admin).as_deref(), Some("Admin"));
        assert_eq!(annonce(&ssh, &ssh), None);
        let mut autre = cible();
        autre.alias = "db".into();
        let ssh2 = ModeOnglet {
            genre: Genre::Ssh,
            cible: Some(autre),
            root_distant: false,
        };
        assert_eq!(
            annonce(&ssh, &ssh2).as_deref(),
            Some("Connexion SSH à deploy@db")
        );
        // Admin -> Admin vers une autre cible : annoncé comme Ssh -> Ssh.
        let admin2 = ModeOnglet {
            genre: Genre::Admin,
            ..ssh2
        };
        assert_eq!(
            annonce(&admin, &admin2).as_deref(),
            Some("Connexion SSH à deploy@db, admin")
        );
        assert_eq!(annonce(&admin, &admin.clone()), None);
    }

    #[test]
    fn noms_accessibles() {
        assert_eq!(
            nom_accessible(&mode(Genre::Ssh, true, false), "serveur-web"),
            "serveur-web, connexion SSH"
        );
        assert_eq!(
            nom_accessible(&mode(Genre::Root, false, false), "/etc"),
            "/etc, root"
        );
        assert_eq!(
            nom_accessible(&mode(Genre::Admin, true, false), "deploy@serveur-web"),
            "deploy@serveur-web, admin, connexion SSH"
        );
        assert_eq!(
            nom_accessible(&mode(Genre::Root, true, true), "serveur-web"),
            "serveur-web, root, connexion SSH"
        );
        assert_eq!(nom_accessible(&ModeOnglet::default(), "/etc"), "/etc");
    }

    #[test]
    fn infobulles_et_prefixes() {
        assert_eq!(infobulle(&ModeOnglet::default(), "x"), None);
        assert_eq!(
            infobulle(&mode(Genre::Root, false, false), "x").as_deref(),
            Some("Root : les commandes s'exécutent avec tous les droits")
        );
        assert_eq!(
            infobulle(&mode(Genre::Admin, true, false), "x").as_deref(),
            Some("Connexion SSH à deploy@serveur-web, compte administrateur")
        );
        assert_eq!(
            infobulle(&mode(Genre::Root, true, true), "x").as_deref(),
            Some("Root sur deploy@serveur-web : les commandes s'exécutent avec tous les droits")
        );
        assert_eq!(prefixe_fenetre(Genre::Root), "ROOT · ");
        assert_eq!(prefixe_fenetre(Genre::Admin), "ADMIN · ");
        assert_eq!(prefixe_fenetre(Genre::Ssh), "");
    }
}
