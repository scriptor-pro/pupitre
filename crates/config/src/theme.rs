// SPDX-License-Identifier: GPL-3.0-or-later
//! Thèmes de couleurs intégrés et vérificateur de contraste (WCAG AA).

use crate::couleur::{contrast_ratio, Rgb};
use pupitre_i18n::{t as tr, ta, ArgI18n};

/// Usage d'une couleur de la palette : c'est lui qui décide quelles paires sont vérifiées.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Utilisée pour écrire, sur le fond.
    Texte,
    /// Utilisée comme fond (sous du texte des autres couleurs).
    Fond,
    /// Utilisée des deux façons.
    TexteEtFond,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub nom: String,
    pub fond: Rgb,
    pub texte: Rgb,
    pub curseur: Rgb,
    pub selection_fond: Rgb,
    pub selection_texte: Rgb,
    pub palette: [Rgb; 16],
    pub roles: [Role; 16],
    /// Contraste minimum du texte : 4,5:1 (WCAG AA) ou 7:1 pour les thèmes à contraste élevé
    /// (WCAG AAA). Le curseur reste à 3:1.
    pub minimum: f64,
}

impl Theme {
    /// Vrai si le fond est clair (du noir s'y lit mieux que du blanc) : les éléments GTK suivent.
    pub fn est_clair(&self) -> bool {
        let noir = rgb(0x000000);
        let blanc = rgb(0xffffff);
        contrast_ratio(noir, self.fond) > contrast_ratio(blanc, self.fond)
    }
}

/// Une paire de couleurs sous le minimum requis.
#[derive(Debug, Clone, PartialEq)]
pub struct ProblemeContraste {
    /// En français, ex. « couleur 8 (#585b70) sur le fond (#1e1e2e) ».
    pub description: String,
    pub ratio: f64,
    pub minimum: f64,
}

impl std::fmt::Display for ProblemeContraste {
    /// Ex. « couleur 8 (#585b70) sur le fond (#1e1e2e) : 2,46:1, minimum 4,5:1 ».
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&ta(
            "contraste-ligne",
            &[
                ("description", ArgI18n::Texte(self.description.clone())),
                ("ratio", ArgI18n::Texte(nombre_fr(self.ratio, 2))),
                ("minimum", ArgI18n::Texte(nombre_fr(self.minimum, 1))),
            ],
        ))
    }
}

/// Nombre à virgule décimale (écriture française), sans « ,0 » final inutile.
fn nombre_fr(v: f64, decimales: usize) -> String {
    let mut s = format!("{v:.decimales$}");
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    s.replace('.', ",")
}

/// Contraste minimum du texte (WCAG AA, 1.4.3) : celui des thèmes ordinaires.
pub const MIN_TEXTE: f64 = 4.5;
/// Contraste minimum du texte des thèmes à contraste élevé (WCAG AAA, 1.4.6).
pub const MIN_CONTRASTE_ELEVE: f64 = 7.0;
/// Contraste minimum du curseur (élément non textuel, WCAG 1.4.11).
const MIN_CURSEUR: f64 = 3.0;

/// Les valeurs des thèmes intégrés sont des constantes vérifiées par les tests.
const fn rgb(v: u32) -> Rgb {
    Rgb {
        r: (v >> 16) as u8,
        g: (v >> 8) as u8,
        b: v as u8,
    }
}

/// Thème sombre : Catppuccin Mocha retouché (gris 0, 8 et 15 corrigés pour l'AA).
pub fn theme_sombre() -> Theme {
    let mut roles = [Role::Texte; 16];
    roles[0] = Role::Fond;
    roles[8] = Role::TexteEtFond;
    Theme {
        nom: "sombre".into(),
        fond: rgb(0x1e1e2e),
        texte: rgb(0xcdd6f4),
        curseur: rgb(0xf5e0dc),
        selection_fond: rgb(0x45475a),
        selection_texte: rgb(0xcdd6f4),
        palette: [
            rgb(0x252630),
            rgb(0xf38ba8),
            rgb(0xa6e3a1),
            rgb(0xf9e2af),
            rgb(0x89b4fa),
            rgb(0xf5c2e7),
            rgb(0x94e2d5),
            rgb(0xbac2de),
            rgb(0x8a8ea6),
            rgb(0xf38ba8),
            rgb(0xa6e3a1),
            rgb(0xf9e2af),
            rgb(0x89b4fa),
            rgb(0xf5c2e7),
            rgb(0x94e2d5),
            rgb(0xb2b8cf),
        ],
        roles,
        minimum: MIN_TEXTE,
    }
}

/// Thème clair : Catppuccin Latte ajusté pour l'AA.
pub fn theme_clair() -> Theme {
    let mut roles = [Role::Texte; 16];
    roles[7] = Role::Fond;
    roles[15] = Role::Fond;
    roles[8] = Role::TexteEtFond;
    Theme {
        nom: "clair".into(),
        fond: rgb(0xeff1f5),
        texte: rgb(0x4c4f69),
        curseur: rgb(0x4c4f69),
        selection_fond: rgb(0xccd0da),
        selection_texte: rgb(0x4c4f69),
        palette: [
            rgb(0x4c4f69),
            rgb(0xc30e35),
            rgb(0x2d701e),
            rgb(0x895712),
            rgb(0x0a54e7),
            rgb(0xb31b8a),
            rgb(0x116c71),
            rgb(0xdce0e8),
            rgb(0x5c5f77),
            rgb(0xc30e35),
            rgb(0x2d701e),
            rgb(0x895712),
            rgb(0x0a54e7),
            rgb(0xb31b8a),
            rgb(0x116c71),
            rgb(0xffffff),
        ],
        roles,
        minimum: MIN_TEXTE,
    }
}

/// Thème à contraste élevé sombre (7:1) : fond gris très foncé, validé le 2026-11-15.
pub fn theme_contraste_sombre() -> Theme {
    let mut roles = [Role::Texte; 16];
    roles[0] = Role::Fond;
    roles[8] = Role::TexteEtFond;
    Theme {
        nom: "contraste-sombre".into(),
        fond: rgb(0x2a2a2a),
        texte: rgb(0xffffff),
        curseur: rgb(0xffffff),
        selection_fond: rgb(0x000080),
        selection_texte: rgb(0xffffff),
        palette: [
            rgb(0x2a2a2a),
            rgb(0xff9b9b),
            rgb(0x7ee787),
            rgb(0xffd75f),
            rgb(0x91b7ff),
            rgb(0xff9cf5),
            rgb(0x5fe0e0),
            rgb(0xe0e0e0),
            rgb(0xb6b6b6),
            rgb(0xff9b9b),
            rgb(0x7ee787),
            rgb(0xffd75f),
            rgb(0x91b7ff),
            rgb(0xff9cf5),
            rgb(0x5fe0e0),
            rgb(0xffffff),
        ],
        roles,
        minimum: MIN_CONTRASTE_ELEVE,
    }
}

/// Thème à contraste élevé clair (7:1) : fond gris très clair, panneaux #eaeaea, validé le
/// 2026-11-15.
pub fn theme_contraste_clair() -> Theme {
    let mut roles = [Role::Texte; 16];
    roles[7] = Role::Fond;
    roles[15] = Role::Fond;
    roles[8] = Role::TexteEtFond;
    Theme {
        nom: "contraste-clair".into(),
        fond: rgb(0xf5f5f5),
        texte: rgb(0x000000),
        curseur: rgb(0x000000),
        selection_fond: rgb(0xb3d4ff),
        selection_texte: rgb(0x000000),
        palette: [
            rgb(0x000000),
            rgb(0x9e0000),
            rgb(0x005a00),
            rgb(0x6b4200),
            rgb(0x0036b8),
            rgb(0x8e0073),
            rgb(0x00555a),
            rgb(0xeaeaea),
            rgb(0x404040),
            rgb(0x9e0000),
            rgb(0x005a00),
            rgb(0x6b4200),
            rgb(0x0036b8),
            rgb(0x8e0073),
            rgb(0x00555a),
            rgb(0xf5f5f5),
        ],
        roles,
        minimum: MIN_CONTRASTE_ELEVE,
    }
}

/// Liste les paires de couleurs sous le minimum. Paires vérifiées : texte/fond ; sélection ;
/// curseur/fond ; chaque couleur `Texte` ou `TexteEtFond` sur le fond ; chaque `TexteEtFond`
/// sur chaque `Fond` ; chaque `Texte` sur chaque `Fond`. Une paire n'est signalée qu'une fois.
/// Le texte doit atteindre `t.minimum` ; le curseur, 3:1.
pub fn check_theme(t: &Theme) -> Vec<ProblemeContraste> {
    let min_texte = t.minimum;
    let mut problemes = Vec::new();
    let mut verifier = |avant: (String, Rgb), arriere: (String, Rgb), minimum: f64| {
        let ratio = contrast_ratio(avant.1, arriere.1);
        let description = ta(
            "contraste-description",
            &[
                ("avant", ArgI18n::Texte(avant.0)),
                ("couleur_avant", ArgI18n::Texte(avant.1.to_string())),
                ("arriere", ArgI18n::Texte(arriere.0)),
                ("couleur_arriere", ArgI18n::Texte(arriere.1.to_string())),
            ],
        );
        if ratio < minimum
            && !problemes
                .iter()
                .any(|p: &ProblemeContraste| p.description == description)
        {
            problemes.push(ProblemeContraste {
                description,
                ratio,
                minimum,
            });
        }
    };
    let fond = || (tr("contraste-le-fond"), t.fond);
    let numero = |i: usize| ArgI18n::Nombre(i64::try_from(i).unwrap_or(0));
    let couleur = |i: usize| (ta("contraste-couleur", &[("n", numero(i))]), t.palette[i]);
    let sur_couleur = |i: usize| {
        (
            ta("contraste-sur-couleur", &[("n", numero(i))]),
            t.palette[i],
        )
    };

    verifier((tr("contraste-texte"), t.texte), fond(), min_texte);
    verifier(
        (tr("contraste-texte-selectionne"), t.selection_texte),
        (tr("contraste-la-selection"), t.selection_fond),
        min_texte,
    );
    verifier((tr("contraste-curseur"), t.curseur), fond(), MIN_CURSEUR);

    for (i, role) in t.roles.iter().enumerate() {
        if matches!(role, Role::Texte | Role::TexteEtFond) {
            verifier(couleur(i), fond(), min_texte);
        }
    }
    let indices = |r: Role| (0..16).filter(move |&i| t.roles[i] == r);
    for i in indices(Role::TexteEtFond) {
        for j in indices(Role::Fond) {
            verifier(couleur(i), sur_couleur(j), min_texte);
        }
    }
    for j in indices(Role::Fond) {
        for i in indices(Role::Texte) {
            verifier(couleur(i), sur_couleur(j), min_texte);
        }
    }
    problemes
}
