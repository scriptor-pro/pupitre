// SPDX-License-Identifier: GPL-3.0-or-later
//! Mode d'un onglet (root, SSH, admin, IA) côté fenêtre : combinaison du mode envoyé par le fond,
//! de la détection de root distant et de la liste des administrateurs ; textes associés.

use gtk::prelude::*;
use pupitre_config::{couleurs_modes, CouleursModes, ReglagesModes, Rgb, Theme};
use pupitre_i18n::{t, ta, ArgI18n};
use pupitre_proto::CibleSsh;
use std::cell::RefCell;

/// Classe CSS du drapeau « ⚑ » placé devant le titre, visible sur l'onglet actif seulement.
pub const CLASSE_DRAPEAU_ACTIF: &str = "drapeau-actif";

/// Classe CSS de la boîte qui contient le terminal d'un onglet ROOT (cadre rayé).
pub const CLASSE_CADRE_ROOT: &str = "cadre-root";

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Genre {
    #[default]
    Aucun,
    Ssh,
    Admin,
    Root,
    /// Assistant IA au premier plan, sans autre mode.
    Ia,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct ModeOnglet {
    pub genre: Genre,
    pub cible: Option<CibleSsh>,
    pub root_distant: bool,
    /// Nom affiché de l'assistant IA au premier plan, quel que soit le genre.
    pub ia: Option<String>,
}

/// Noms de processus des assistants IA connus, avec leur nom affiché.
pub const ASSISTANTS: &[(&str, &str)] = &[
    ("claude", "Claude Code"),
    ("codex", "Codex"),
    ("aider", "Aider"),
    ("copilot", "GitHub Copilot"),
    ("opencode", "OpenCode"),
    ("qwen", "Qwen Code"),
    ("toad", "Toad"),
    ("pi", "pi"),
    ("nanobot", "nanobot"),
    ("tiny-agents", "tiny-agents"),
];

/// Nom affiché de l'assistant dont le processus est `programme` : celui de la table, sinon
/// le nom tel quel s'il figure dans `[modes] ia` (le noyau coupe les noms à 15 caractères).
pub fn nom_assistant(programme: &str, reglages: &ReglagesModes) -> Option<String> {
    if let Some((_, nom)) = ASSISTANTS.iter().find(|(p, _)| *p == programme) {
        return Some((*nom).to_string());
    }
    let court = |n: &str| n.chars().take(15).collect::<String>();
    reglages
        .ia
        .iter()
        .find(|e| !e.is_empty() && court(e) == court(programme))
        .cloned()
}

/// Combine le mode du fond, la détection de root distant et le programme au premier plan
/// (priorité : SSH d'abord, l'IA seulement sans autre mode).
pub fn combiner(
    root_local: bool,
    ssh: Option<&CibleSsh>,
    root_distant: bool,
    programme: Option<&str>,
    reglages: &ReglagesModes,
) -> ModeOnglet {
    if !reglages.indiquer {
        return ModeOnglet::default();
    }
    let ia = programme.and_then(|p| nom_assistant(p, reglages));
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
            ia,
        };
    }
    ModeOnglet {
        genre: if root_local {
            Genre::Root
        } else if ia.is_some() {
            Genre::Ia
        } else {
            Genre::Aucun
        },
        cible: None,
        root_distant: false,
        ia,
    }
}

/// Lecture de l'invite d'une session SSH : `Some(true)` si le titre ou la ligne du curseur
/// ressemble à une invite root, `Some(false)` si la ligne est clairement l'invite d'un autre
/// compte (finit par `$` ou `%`, ou commence par `nom@` avec `nom` différent de root),
/// `None` sinon (sortie d'une commande, ligne vide) : l'état précédent est alors gardé, pour
/// que ROOT ne tombe pas pendant chaque commande. Le titre d'un autre compte ne retire jamais
/// le root (`/root/.bashrc` de Debian ne pose pas de titre). `>` n'est pas lu : c'est aussi
/// l'invite de suite du shell (PS2) et celle de programmes (`mysql>`, `>>>`) lancés en root ;
/// un root manqué est pire qu'une fausse alerte.
pub fn evaluer_invite(titre: Option<&str>, ligne: &str) -> Option<bool> {
    if ressemble_a_root(titre, ligne.trim_start()) {
        return Some(true);
    }
    let l = ligne.trim();
    if l.ends_with(['$', '%']) {
        return Some(false);
    }
    let debut = l.strip_prefix('[').unwrap_or(l);
    let utilisateur = debut.split_once('@').map(|(u, _)| u);
    let est_nom = |u: &str| {
        !u.is_empty()
            && u.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
    };
    match utilisateur {
        Some(u) if est_nom(u) && u != "root" => Some(false),
        _ => None,
    }
}

/// Dernière ligne affichée par un rejeu (reprise), sans séquences d'échappement : ce que
/// sera la ligne du curseur une fois le rejeu lu par VTE, dans le cas d'une invite. Sert à
/// rétablir le root distant avant que VTE ait lu le rejeu (onglet non affiché).
pub fn derniere_ligne_du_rejeu(data: &[u8]) -> String {
    let debut = data.iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1);
    let mut texte = Vec::new();
    let mut i = debut;
    while i < data.len() {
        match data[i] {
            0x1b => {
                i += 1;
                match data.get(i) {
                    // CSI : jusqu'à l'octet final (0x40 à 0x7e).
                    Some(b'[') => {
                        i += 1;
                        while i < data.len() && !(0x40..=0x7e).contains(&data[i]) {
                            i += 1;
                        }
                        i += 1;
                    }
                    // OSC, DCS, APC… : jusqu'à BEL ou ESC \.
                    Some(b']' | b'P' | b'_' | b'^' | b'X') => {
                        i += 1;
                        while i < data.len() && data[i] != 0x07 && data[i] != 0x1b {
                            i += 1;
                        }
                        if data.get(i) == Some(&0x1b) {
                            i += 1;
                        }
                        i += 1;
                    }
                    // ESC, octets intermédiaires (0x20 à 0x2f), octet final : `ESC ( B`
                    // (jeu de caractères, émis par `tput sgr0`), `ESC # 8`… ; sans
                    // intermédiaire, ESC suivi d'un seul octet (`ESC =`, `ESC 7`).
                    _ => {
                        while i < data.len() && (0x20..=0x2f).contains(&data[i]) {
                            i += 1;
                        }
                        i += 1;
                    }
                }
            }
            b'\r' => {
                texte.clear();
                i += 1;
            }
            b if b < 0x20 || b == 0x7f => i += 1,
            b => {
                texte.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&texte).into_owned()
}

/// Heuristique de root distant : titre ou ligne du curseur.
pub fn ressemble_a_root(titre: Option<&str>, ligne_curseur: &str) -> bool {
    if titre.is_some_and(|t| t.starts_with("root@")) {
        return true;
    }
    ligne_curseur.starts_with("root@") || ligne_curseur.trim_end().ends_with('#')
}

/// « utilisateur@alias ».
pub fn cible_texte(c: &CibleSsh) -> String {
    format!("{}@{}", c.utilisateur, c.alias)
}

/// Texte de l'étiquette d'onglet ; `renomme` : `titre` est un nom donné par l'utilisateur.
pub fn etiquette(mode: &ModeOnglet, titre: &str, renomme: bool) -> String {
    let sep = t("mode-separateur");
    let mot = |m: &str| t(m);
    if let Some(nom) = &mode.ia {
        // L'étiquette du genre restant porte le nom de l'assistant s'il n'y a pas de nom donné.
        let reste = ModeOnglet {
            genre: if mode.genre == Genre::Ia {
                Genre::Aucun
            } else {
                mode.genre
            },
            ia: None,
            ..mode.clone()
        };
        let titre = if renomme { titre } else { nom };
        return format!(
            "✦ {}{sep}{}",
            mot("mode-mot-ia"),
            etiquette(&reste, titre, renomme)
        );
    }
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
            format!("⚙ {}{sep}{reste}", mot("mode-mot-admin"))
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

/// Titre affiché par l'étiquette, sans symboles ni mot de mode : la cible en SSH et ADMIN,
/// l'alias en root distant, sinon le titre (ou le nom donné par l'utilisateur).
pub fn titre_sans_symboles(mode: &ModeOnglet, titre: &str, renomme: bool) -> String {
    match (&mode.cible, renomme) {
        (None, false) if mode.ia.is_some() => mode.ia.clone().unwrap_or_default(),
        (Some(c), false) if mode.genre == Genre::Root => c.alias.clone(),
        (Some(c), false) if mode.genre != Genre::Aucun => cible_texte(c),
        _ => titre.to_string(),
    }
}

/// Classe CSS de l'étiquette d'onglet pour ce genre.
pub fn classe_css(genre: Genre) -> Option<&'static str> {
    match genre {
        Genre::Aucun => None,
        Genre::Ssh => Some("mode-ssh"),
        Genre::Admin => Some("mode-admin"),
        Genre::Root => Some("mode-root"),
        Genre::Ia => Some("mode-ia"),
    }
}

/// Toutes les classes d'étiquette (pour les retirer).
pub const CLASSES: [&str; 4] = ["mode-ssh", "mode-admin", "mode-root", "mode-ia"];

/// Feuille de style des étiquettes de mode, du cadre ROOT et de l'onglet actif (trait de 4 px
/// et fond du terminal, WCAG 1.4.1 et 1.4.11) ; jamais animée.
pub fn css(c: &CouleursModes) -> String {
    let etiquette = "padding: 1px 8px; border-radius: 4px;";
    format!(
        ".mode-ssh {{ background-color: {}; color: {}; {etiquette} }}\n\
         .mode-admin {{ background-color: {}; color: {}; {etiquette} font-weight: bold; }}\n\
         .mode-root {{ background-color: {}; color: {}; {etiquette} font-weight: bold; \
         border: 2px dashed {}; }}\n\
         .mode-ia {{ background-color: {}; color: {}; {etiquette} font-weight: bold; }}\n\
         .{CLASSE_CADRE_ROOT} {{ padding: 7px; background-image: \
         repeating-linear-gradient(135deg, {a} 0px, {a} 8px, {b} 8px, {b} 16px); }}\n\
         notebook > header.top > tabs > tab:checked {{ box-shadow: inset 0 -4px {actif}; \
         background-color: {fond}; }}\n\
         .{CLASSE_DRAPEAU_ACTIF} {{ opacity: 0; color: {actif}; }}\n\
         notebook > header.top > tabs > tab:checked .{CLASSE_DRAPEAU_ACTIF} {{ opacity: 1; }}\n",
        c.ssh.fond,
        c.ssh.texte,
        c.admin.fond,
        c.admin.texte,
        c.root.fond,
        c.root.texte,
        c.root.texte,
        c.ia.fond,
        c.ia.texte,
        a = c.rayure_a,
        b = c.rayure_b,
        actif = c.actif,
        // `rayure_b` est le fond du terminal : l'onglet actif s'y raccorde.
        fond = c.rayure_b,
    )
}

thread_local! {
    /// Un seul fournisseur pour l'affichage, rechargé à chaque changement de couleurs.
    static STYLE: RefCell<Option<(gtk::CssProvider, CouleursModes)>> = const { RefCell::new(None) };
}

/// Couleur de la barre d'onglets : `window_bg_color` du thème GTK, sinon `theme_bg_color`,
/// sinon le fond du thème de Pupitre.
pub fn couleur_barre(widget: Option<&gtk::Widget>, theme: &Theme) -> Rgb {
    let lue = widget.and_then(|w| {
        // `StyleContext` est déprécié depuis GTK 4.10 sans remplaçant pour les couleurs
        // nommées du thème ; il reste fonctionnel.
        #[allow(deprecated)]
        let contexte = w.style_context();
        #[allow(deprecated)]
        let couleur = contexte
            .lookup_color("window_bg_color")
            .or_else(|| contexte.lookup_color("theme_bg_color"));
        couleur
    });
    match lue {
        Some(c) => {
            let canal = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            Rgb {
                r: canal(c.red()),
                g: canal(c.green()),
                b: canal(c.blue()),
            }
        }
        None => theme.fond,
    }
}

/// Recalcule les couleurs des modes pour `theme` sur la barre `barre` et recharge le style.
pub fn appliquer_couleurs(theme: &Theme, barre: Rgb) {
    let couleurs = couleurs_modes(theme, barre);
    let Some(affichage) = gtk::gdk::Display::default() else {
        return;
    };
    STYLE.with(|s| {
        let mut s = s.borrow_mut();
        if s.as_ref().is_some_and(|(_, c)| *c == couleurs) {
            return;
        }
        let fournisseur = match s.take() {
            Some((f, _)) => f,
            None => {
                let f = gtk::CssProvider::new();
                gtk::style_context_add_provider_for_display(
                    &affichage,
                    &f,
                    gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
                );
                f
            }
        };
        fournisseur.load_from_string(&css(&couleurs));
        *s = Some((fournisseur, couleurs));
    });
}

/// Couleurs des modes en vigueur (observées par les tests).
pub fn couleurs_actuelles() -> Option<CouleursModes> {
    STYLE.with(|s| s.borrow().as_ref().map(|(_, c)| *c))
}

/// Feuille de style des modes chargée dans le fournisseur (observée par les tests).
pub fn css_actuel() -> String {
    STYLE.with(|s| {
        s.borrow()
            .as_ref()
            .map(|(f, _)| f.to_str().to_string())
            .unwrap_or_default()
    })
}

/// Nom accessible : titre affiché sans symboles, puis le mode en mots.
pub fn nom_accessible(mode: &ModeOnglet, titre_affiche: &str) -> String {
    let a = [("titre", ArgI18n::from(titre_affiche))];
    let base = match (mode.genre, mode.root_distant || mode.cible.is_some()) {
        (Genre::Aucun | Genre::Ia, _) => titre_affiche.to_string(),
        (Genre::Ssh, _) => ta("mode-nom-ssh", &a),
        (Genre::Admin, _) => ta("mode-nom-admin", &a),
        (Genre::Root, true) => ta("mode-nom-root-distant", &a),
        (Genre::Root, false) => ta("mode-nom-root", &a),
    };
    match &mode.ia {
        Some(nom) => ta(
            "mode-nom-ia",
            &[
                ("titre", ArgI18n::from(base)),
                ("nom", ArgI18n::from(nom.as_str())),
            ],
        ),
        None => base,
    }
}

/// Nom accessible d'un onglet : en mode IA, `base` est le nom de l'assistant, déjà dit par la
/// formule « conversation avec » ; on garde alors le vrai titre (ou le nom donné).
pub fn nom_accessible_onglet(mode: &ModeOnglet, titre: &str, base: &str) -> String {
    nom_accessible(mode, if mode.ia.is_some() { titre } else { base })
}

/// Annonce (Orca) lors d'un changement de mode ; `None` si rien à dire.
pub fn annonce(avant: &ModeOnglet, apres: &ModeOnglet) -> Option<String> {
    let ia = (avant.ia != apres.ia).then(|| match (&apres.ia, &avant.ia) {
        (Some(nom), _) => ta("mode-annonce-ia", &[("nom", ArgI18n::from(nom.as_str()))]),
        (None, nom) => ta(
            "mode-annonce-fin-ia",
            &[("nom", ArgI18n::from(nom.clone().unwrap_or_default()))],
        ),
    });
    match (annonce_genre(avant, apres), ia) {
        (Some(g), Some(i)) => Some(format!("{g}. {i}")),
        (g, i) => g.or(i),
    }
}

fn annonce_genre(avant: &ModeOnglet, apres: &ModeOnglet) -> Option<String> {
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
    let ia = mode
        .ia
        .as_deref()
        .map(|nom| ta("mode-infobulle-ia", &[("nom", ArgI18n::from(nom))]));
    let genre = match mode.genre {
        Genre::Aucun | Genre::Ia => None,
        Genre::Root => Some(match &mode.cible {
            Some(_) => ta("mode-infobulle-root-distant", &[("cible", cible())]),
            None => t("mode-infobulle-root"),
        }),
        Genre::Ssh => Some(ta("mode-infobulle-ssh", &[("cible", cible())])),
        Genre::Admin => Some(ta("mode-infobulle-admin", &[("cible", cible())])),
    };
    match (genre, ia) {
        (Some(g), Some(i)) => Some(format!("{g}\n{i}")),
        (g, i) => g.or(i),
    }
}

/// Préfixe du titre de fenêtre (« ROOT · », « ADMIN · » ou rien).
pub fn prefixe_fenetre(genre: Genre) -> String {
    match genre {
        Genre::Root => format!("{}{}", t("mode-mot-root"), t("mode-separateur")),
        Genre::Admin => format!("{}{}", t("mode-mot-admin"), t("mode-separateur")),
        Genre::Ia => format!("{}{}", t("mode-mot-ia"), t("mode-separateur")),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derniere_ligne_du_rejeu_lue() {
        assert_eq!(
            derniere_ligne_du_rejeu(b"printf 'root@srv:~# '\r\nroot@srv:~# "),
            "root@srv:~# "
        );
        // Séquences d'échappement (couleurs, titre, marques) retirées ; retour chariot.
        assert_eq!(
            derniere_ligne_du_rejeu(
                b"a\r\n\x1b]0;titre\x07\x1b]133;A\x1b\\\x1b[01;31mroot@srv\x1b[00m:~# "
            ),
            "root@srv:~# "
        );
        assert_eq!(
            derniere_ligne_du_rejeu(b"vieux\rdeploy@srv:~$ "),
            "deploy@srv:~$ "
        );
        // Séquences à octets intermédiaires (`tput sgr0` : ESC ( B ; ESC # 8, ESC ) 0) :
        // retirées entières, octet final compris.
        assert_eq!(
            derniere_ligne_du_rejeu(b"\x1b[1m\x1b(Broot@srv\x1b(B\x1b[m:~# "),
            "root@srv:~# "
        );
        assert_eq!(
            derniere_ligne_du_rejeu(b"\x1b#8\x1b)0root@srv:~# "),
            "root@srv:~# "
        );
        assert_eq!(derniere_ligne_du_rejeu(b"sortie\r\n"), "");
        assert_eq!(derniere_ligne_du_rejeu(b""), "");
        // Invalide en UTF-8, coupé au milieu d'une séquence : sans panique.
        let _ = derniere_ligne_du_rejeu(b"\xff\xfe\x1b[");
        let _ = derniere_ligne_du_rejeu(b"\x1b]0;sans fin");
    }

    #[test]
    fn invite_evaluee() {
        // Invite root (titre ou ligne) : oui.
        assert_eq!(evaluer_invite(None, "root@srv:~# "), Some(true));
        assert_eq!(evaluer_invite(None, "[root@srv ~]#"), Some(true));
        assert_eq!(evaluer_invite(None, "root@srv:~# ls -l"), Some(true));
        assert_eq!(evaluer_invite(Some("root@srv: ~"), "total 8"), Some(true));
        // Invite d'un autre compte : non.
        assert_eq!(evaluer_invite(None, "deploy@srv:~$ "), Some(false));
        assert_eq!(evaluer_invite(None, "deploy@srv:~$ ls"), Some(false));
        assert_eq!(evaluer_invite(None, "[deploy@srv ~]$"), Some(false));
        assert_eq!(evaluer_invite(None, "srv% "), Some(false));
        // `>` n'est pas lu : invite de suite du shell (PS2) et invites de programmes
        // (`mysql>`, `>>>`) lancés en root.
        assert_eq!(evaluer_invite(None, "PS C:\\> "), None);
        assert_eq!(evaluer_invite(None, "> "), None);
        assert_eq!(evaluer_invite(None, "mysql> "), None);
        assert_eq!(evaluer_invite(None, ">>> "), None);
        // Sortie d'une commande, ligne vide : on garde l'état.
        assert_eq!(evaluer_invite(None, ""), None);
        assert_eq!(evaluer_invite(None, "   "), None);
        assert_eq!(evaluer_invite(None, "total 8"), None);
        assert_eq!(
            evaluer_invite(None, "drwxr-xr-x 2 root root 4096 etc"),
            None
        );
        assert_eq!(evaluer_invite(None, "mail: a b@c"), None);
        // Le titre d'un autre compte ne retire pas le root (Debian : /root/.bashrc ne
        // pose pas de titre).
        assert_eq!(evaluer_invite(Some("deploy@srv: ~"), "total 8"), None);
    }

    #[test]
    fn titres_sans_symboles() {
        let t = titre_sans_symboles;
        assert_eq!(t(&ModeOnglet::default(), "/etc", false), "/etc");
        assert_eq!(
            t(&mode(Genre::Ssh, true, false), "x", false),
            "deploy@serveur-web"
        );
        assert_eq!(
            t(&mode(Genre::Admin, true, false), "x", false),
            "deploy@serveur-web"
        );
        assert_eq!(t(&mode(Genre::Root, true, true), "x", false), "serveur-web");
        assert_eq!(t(&mode(Genre::Root, false, false), "/etc", false), "/etc");
        assert_eq!(t(&mode(Genre::Ssh, true, false), "Prod", true), "Prod");
    }

    #[test]
    fn classes_et_css() {
        assert_eq!(classe_css(Genre::Aucun), None);
        assert_eq!(classe_css(Genre::Ssh), Some("mode-ssh"));
        assert_eq!(classe_css(Genre::Admin), Some("mode-admin"));
        assert_eq!(classe_css(Genre::Root), Some("mode-root"));
        let theme = pupitre_config::theme_contraste_sombre();
        let c = pupitre_config::couleurs_modes(&theme, theme.fond);
        let css = css(&c);
        assert!(css.contains(&format!(
            ".mode-ssh {{ background-color: {}; color: {};",
            c.ssh.fond, c.ssh.texte
        )));
        assert!(css.contains(&format!("border: 2px dashed {};", c.root.texte)));
        assert!(css.contains(&format!(
            "repeating-linear-gradient(135deg, {a} 0px, {a} 8px, {b} 8px, {b} 16px)",
            a = c.rayure_a,
            b = c.rayure_b
        )));
        assert!(css.contains(".cadre-root { padding: 7px;"));
        // Jamais animé.
        assert!(!css.contains("animation") && !css.contains("transition"));
    }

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
            ..Default::default()
        }
    }
    fn mode(genre: Genre, avec_cible: bool, rd: bool) -> ModeOnglet {
        ModeOnglet {
            genre,
            cible: avec_cible.then(cible),
            root_distant: rd,
            ia: None,
        }
    }

    #[test]
    fn combiner_priorites() {
        let c = cible();
        let r = reg(&["deploy"]);
        assert_eq!(combiner(false, None, false, None, &r).genre, Genre::Aucun);
        assert_eq!(combiner(true, None, false, None, &r).genre, Genre::Root);
        assert_eq!(
            combiner(false, Some(&c), false, None, &r).genre,
            Genre::Admin
        );
        assert_eq!(
            combiner(false, Some(&c), false, None, &reg(&[])).genre,
            Genre::Ssh
        );
        assert_eq!(combiner(false, Some(&c), true, None, &r).genre, Genre::Root);
        // sudo ssh : root local mais connexion SSH -> Ssh
        let m = combiner(true, Some(&c), false, None, &reg(&[]));
        assert_eq!(m.genre, Genre::Ssh);
        assert!(m.cible.is_some());
        let mut off = reg(&["deploy"]);
        off.indiquer = false;
        assert_eq!(
            combiner(true, Some(&c), true, None, &off),
            ModeOnglet::default()
        );
    }

    fn ia(nom: &str, genre: Genre) -> ModeOnglet {
        ModeOnglet {
            genre,
            ia: Some(nom.into()),
            ..Default::default()
        }
    }

    #[test]
    fn assistants_reconnus() {
        let d = ReglagesModes::default();
        assert_eq!(nom_assistant("claude", &d).as_deref(), Some("Claude Code"));
        assert_eq!(nom_assistant("qwen", &d).as_deref(), Some("Qwen Code"));
        assert_eq!(nom_assistant("wut", &d), None);
        assert_eq!(nom_assistant("ls", &d), None);
        let r = ReglagesModes {
            ia: vec!["".into(), "mistral-chat-tres-long".into()],
            ..Default::default()
        };
        assert_eq!(
            nom_assistant("mistral-chat-tr", &r).as_deref(),
            Some("mistral-chat-tres-long")
        );
        assert_eq!(nom_assistant("", &r), None);
    }

    #[test]
    fn combiner_ia() {
        let r = reg(&[]);
        let m = combiner(true, None, false, Some("claude"), &r);
        assert_eq!(
            (m.genre, m.ia.as_deref()),
            (Genre::Root, Some("Claude Code"))
        );
        let m = combiner(false, None, false, Some("claude"), &r);
        assert_eq!(m.genre, Genre::Ia);
        let mut off = reg(&[]);
        off.indiquer = false;
        assert_eq!(
            combiner(false, None, false, Some("claude"), &off),
            ModeOnglet::default()
        );
    }

    #[test]
    fn textes_ia() {
        let m = ia("Claude Code", Genre::Ia);
        assert_eq!(etiquette(&m, "~", false), "✦ IA · Claude Code");
        assert_eq!(etiquette(&m, "Projet", true), "✦ IA · Projet");
        let root = ia("Claude Code", Genre::Root);
        assert_eq!(etiquette(&root, "~", false), "✦ IA · ⚠ ROOT · Claude Code");
        assert_eq!(titre_sans_symboles(&m, "~", false), "Claude Code");
        assert_eq!(titre_sans_symboles(&m, "Projet", true), "Projet");
        let aucun = ModeOnglet::default();
        assert_eq!(
            annonce(&aucun, &m).as_deref(),
            Some("Conversation avec Claude Code")
        );
        assert_eq!(
            annonce(&m, &aucun).as_deref(),
            Some("Fin de la conversation avec Claude Code")
        );
        assert_eq!(
            annonce(&aucun, &root).as_deref(),
            Some("Root. Conversation avec Claude Code")
        );
        assert_eq!(annonce(&aucun, &aucun.clone()), None);
        assert_eq!(
            infobulle(&m, "~").as_deref(),
            Some("Conversation avec Claude Code (IA)")
        );
        assert_eq!(nom_accessible(&m, "~"), "~, conversation avec Claude Code");
        let base = titre_sans_symboles(&m, "~/projet", false);
        assert_eq!(
            nom_accessible_onglet(&m, "~/projet", &base),
            "~/projet, conversation avec Claude Code"
        );
        let base = titre_sans_symboles(&root, "~/projet", false);
        let nom = nom_accessible_onglet(&root, "~/projet", &base);
        assert_eq!(nom.matches("Claude Code").count(), 1, "{nom}");
        assert!(nom.starts_with("~/projet"), "{nom}");
        assert_eq!(classe_css(Genre::Ia), Some("mode-ia"));
        assert_eq!(prefixe_fenetre(Genre::Ia), "IA · ");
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
            "⚙ ADMIN · ⇄ deploy@serveur-web"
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
            "⚙ ADMIN · Prod"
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
            ia: None,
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
