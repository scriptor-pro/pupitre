// SPDX-License-Identifier: GPL-3.0-or-later
//! Thèmes de l'utilisateur en fichier TOML. Tout est facultatif : le thème part d'un thème
//! intégré (`base`, sombre par défaut) et ne change que ce qui est indiqué.
//!
//! ```toml
//! nom = "mon thème"          # sinon : nom du fichier
//! base = "sombre"            # ou "clair", "contraste-sombre", "contraste-clair"
//! minimum = 7               # contraste minimum du texte (4,5 au moins ; sinon celui de la base)
//! fond = "#1e1e2e"
//! texte = "#cdd6f4"
//! curseur = "#f5e0dc"
//! selection_fond = "#45475a"
//! selection_texte = "#cdd6f4"
//! palette = ["#...", …]      # exactement 16 couleurs
//! [couleurs]                 # ou couleur par couleur
//! 8 = "#8a8ea6"
//! [roles]                    # usage d'une couleur : "texte", "fond", "texte et fond"
//! 7 = "fond"
//! ```

use crate::couleur::Rgb;
use crate::fichier::{lire_toml, notre, ErreurConfig};
use crate::theme::{
    theme_clair, theme_contraste_clair, theme_contraste_sombre, theme_sombre, Role, Theme,
    MIN_TEXTE,
};
use pupitre_i18n::{ta, ArgI18n};
use serde::{Deserialize, Deserializer};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ThemeToml {
    nom: Option<String>,
    base: Option<Base>,
    minimum: Option<Minimum>,
    fond: Option<Couleur>,
    texte: Option<Couleur>,
    curseur: Option<Couleur>,
    selection_fond: Option<Couleur>,
    selection_texte: Option<Couleur>,
    palette: Option<Palette>,
    couleurs: Option<BTreeMap<Indice, Couleur>>,
    roles: Option<BTreeMap<Indice, RoleToml>>,
}

struct Couleur(Rgb);
struct Palette([Rgb; 16]);
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Indice(usize);
struct RoleToml(Role);
struct Minimum(f64);
enum Base {
    Sombre,
    Clair,
    ContrasteSombre,
    ContrasteClair,
}

impl<'de> Deserialize<'de> for Couleur {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = String::deserialize(d)?;
        v.trim()
            .parse()
            .map(Couleur)
            .map_err(|e: crate::couleur::ErreurCouleur| notre(e.to_string()))
    }
}

impl<'de> Deserialize<'de> for Palette {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = Vec::<Couleur>::deserialize(d)?;
        let n = v.len();
        let couleurs: Vec<Rgb> = v.into_iter().map(|c| c.0).collect();
        couleurs
            .try_into()
            .map(Palette)
            .map_err(|_| notre(ta("theme-palette-16", &[("n", ArgI18n::from(n))])))
    }
}

impl<'de> Deserialize<'de> for Indice {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = String::deserialize(d)?;
        match v.trim().parse::<usize>() {
            Ok(i) if i < 16 => Ok(Indice(i)),
            _ => Err(notre(ta(
                "theme-numero-couleur",
                &[("v", ArgI18n::from(v))],
            ))),
        }
    }
}

impl<'de> Deserialize<'de> for RoleToml {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = String::deserialize(d)?;
        match v.trim().to_lowercase().as_str() {
            "texte" => Ok(RoleToml(Role::Texte)),
            "fond" => Ok(RoleToml(Role::Fond)),
            "texte et fond" | "texte+fond" | "texte-et-fond" => Ok(RoleToml(Role::TexteEtFond)),
            _ => Err(notre(ta("theme-role-inconnu", &[("v", ArgI18n::from(v))]))),
        }
    }
}

impl<'de> Deserialize<'de> for Minimum {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        // Entier ou décimal : `minimum = 7` comme `minimum = 7.0`.
        let v = f64::deserialize(d)?;
        if v.is_finite() && (MIN_TEXTE..=21.0).contains(&v) {
            Ok(Minimum(v))
        } else {
            Err(notre(ta(
                "theme-minimum",
                &[("v", ArgI18n::Texte(v.to_string()))],
            )))
        }
    }
}

impl<'de> Deserialize<'de> for Base {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = String::deserialize(d)?;
        match v.trim() {
            "sombre" => Ok(Base::Sombre),
            "clair" => Ok(Base::Clair),
            "contraste-sombre" => Ok(Base::ContrasteSombre),
            "contraste-clair" => Ok(Base::ContrasteClair),
            _ => Err(notre(ta("theme-base-inconnue", &[("v", ArgI18n::from(v))]))),
        }
    }
}

/// Lit un thème en fichier. Ne panique jamais ; l'erreur indique la ligne fautive.
/// Le contraste n'est pas vérifié ici (voir [`crate::check_theme`]).
pub fn charger_theme(chemin: &Path) -> Result<Theme, ErreurConfig> {
    let f: ThemeToml = lire_toml(chemin)?;
    let mut t = match f.base {
        Some(Base::Clair) => theme_clair(),
        Some(Base::ContrasteSombre) => theme_contraste_sombre(),
        Some(Base::ContrasteClair) => theme_contraste_clair(),
        Some(Base::Sombre) | None => theme_sombre(),
    };
    if let Some(Minimum(m)) = f.minimum {
        t.minimum = m;
    }
    t.nom = f
        .nom
        .map(|n| n.trim().to_owned())
        .filter(|n| !n.is_empty())
        .or_else(|| chemin.file_stem().map(|s| s.to_string_lossy().into_owned()))
        .unwrap_or_else(|| "personnel".to_owned());
    let champs = [
        (f.fond, &mut t.fond),
        (f.texte, &mut t.texte),
        (f.curseur, &mut t.curseur),
        (f.selection_fond, &mut t.selection_fond),
        (f.selection_texte, &mut t.selection_texte),
    ];
    for (valeur, cible) in champs {
        if let Some(Couleur(c)) = valeur {
            *cible = c;
        }
    }
    if let Some(Palette(p)) = f.palette {
        t.palette = p;
    }
    for (Indice(i), Couleur(c)) in f.couleurs.unwrap_or_default() {
        t.palette[i] = c;
    }
    for (Indice(i), RoleToml(r)) in f.roles.unwrap_or_default() {
        t.roles[i] = r;
    }
    Ok(t)
}
