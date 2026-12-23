// SPDX-License-Identifier: GPL-3.0-or-later
//! Couleurs des modes d'onglet (SSH, ADMIN, ROOT), conformes WCAG 2.2 AA / RGAA 4.1 dans
//! tous les thèmes : un onglet en mode particulier a toujours un fond coloré, dont la
//! luminosité est ajustée au besoin. Calcul pur ; le CSS GTK l'applique ailleurs.

use crate::couleur::{contrast_ratio, Rgb};
use crate::theme::{Theme, MIN_TEXTE};

/// Contraste minimal d'un onglet contre la barre (WCAG 1.4.11, élément non textuel).
const MIN_ONGLET_BARRE: f64 = 3.0;
/// Contraste minimal entre les deux couleurs des rayures du cadre ROOT.
const MIN_RAYURES: f64 = 3.0;

/// Fond et texte d'un onglet en mode particulier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CouleurMode {
    pub fond: Rgb,
    pub texte: Rgb,
}

/// Couleurs des quatre modes et des rayures du cadre ROOT.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CouleursModes {
    pub ssh: CouleurMode,
    pub admin: CouleurMode,
    pub root: CouleurMode,
    pub ia: CouleurMode,
    pub rayure_a: Rgb,
    pub rayure_b: Rgb,
    /// Trait et drapeau de l'onglet actif : au moins 3:1 contre la barre et, dès que le
    /// thème le permet, contre son fond (l'onglet actif prend le fond du terminal).
    pub actif: Rgb,
}

/// Trait de l'onglet actif sur une barre sombre : gris très clair, distinct des modes.
const GRIS_ACTIF: Rgb = Rgb {
    r: 0xf2,
    g: 0xf2,
    b: 0xf2,
};

/// Pas de luminosité (en HSL) de la recherche d'un fond conforme.
const PAS_LUMINOSITE: f64 = 0.02;
/// Nombre maximal de pas : couvre toute la plage de 0 à 100 %.
const PAS_MAX: u32 = 50;

const NOIR: Rgb = Rgb { r: 0, g: 0, b: 0 };
const BLANC: Rgb = Rgb {
    r: 255,
    g: 255,
    b: 255,
};

/// Les quatre modes dotés d'une couleur.
#[derive(Debug, Clone, Copy)]
enum Mode {
    Ssh,
    Admin,
    Root,
    Ia,
}

impl Mode {
    /// Indice, dans la palette, de la teinte de départ.
    fn indice_palette(self) -> usize {
        match self {
            Mode::Ssh => 12,
            Mode::Admin => 11,
            Mode::Root => 9,
            Mode::Ia => 13,
        }
    }

    /// Couleurs fixes de secours : l'une sombre, l'autre claire (le pendant).
    fn secours(self) -> [CouleurMode; 2] {
        let c = |f: u32, t: Rgb| CouleurMode {
            fond: rgb(f),
            texte: t,
        };
        match self {
            Mode::Ssh => [c(0x1f5fbf, BLANC), c(0x9ec1ff, NOIR)],
            Mode::Admin => [c(0xffd75f, NOIR), c(0x7a5c00, BLANC)],
            Mode::Root => [c(0xb00020, BLANC), c(0xff9b9b, NOIR)],
            Mode::Ia => [c(0x7b3fbf, BLANC), c(0xcba6f7, NOIR)],
        }
    }
}

fn rgb(v: u32) -> Rgb {
    Rgb {
        r: (v >> 16) as u8,
        g: (v >> 8) as u8,
        b: v as u8,
    }
}

/// RVB vers (teinte en degrés, saturation, luminosité), ces deux dernières entre 0 et 1.
fn vers_hsl(c: Rgb) -> (f64, f64, f64) {
    let (r, g, b) = (
        f64::from(c.r) / 255.0,
        f64::from(c.g) / 255.0,
        f64::from(c.b) / 255.0,
    );
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    let d = max - min;
    if d == 0.0 {
        return (0.0, 0.0, l);
    }
    let s = d / (1.0 - (2.0 * l - 1.0).abs());
    let h = if max == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    (h * 60.0, s, l)
}

/// (teinte, saturation, luminosité) vers RVB, arrondi au canal le plus proche.
fn depuis_hsl((h, s, l): (f64, f64, f64)) -> Rgb {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0).rem_euclid(2.0) - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = match (h.rem_euclid(360.0) / 60.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let canal = |v: f64| ((v + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    Rgb {
        r: canal(r),
        g: canal(g),
        b: canal(b),
    }
}

/// Cherche, parmi les variantes de `depart` (teinte conservée, luminosité changée par pas de
/// 2 % vers le haut puis vers le bas), la plus proche de l'original que `accepte` valide et
/// qui n'est pas dans `exclus`. `accepte` renvoie la valeur associée (ici, le texte).
fn ajuster<T>(depart: Rgb, exclus: &[Rgb], accepte: impl Fn(Rgb) -> Option<T>) -> Option<(Rgb, T)> {
    let (h, s, l) = vers_hsl(depart);
    let essai = |fond: Rgb| {
        if exclus.contains(&fond) {
            None
        } else {
            accepte(fond).map(|v| (fond, v))
        }
    };
    if let Some(r) = essai(depart) {
        return Some(r);
    }
    for k in 1..=PAS_MAX {
        let delta = f64::from(k) * PAS_LUMINOSITE;
        for l2 in [l + delta, l - delta] {
            if let Some(r) = essai(depuis_hsl((h, s, l2.clamp(0.0, 1.0)))) {
                return Some(r);
            }
        }
    }
    None
}

/// Meilleur texte pour ce fond parmi le fond et le texte du thème, le noir et le blanc.
fn meilleur_texte(theme: &Theme, fond: Rgb) -> (Rgb, f64) {
    [theme.fond, theme.texte, NOIR, BLANC]
        .into_iter()
        .map(|t| (t, contrast_ratio(t, fond)))
        .fold((BLANC, 0.0), |m, c| if c.1 > m.1 { c } else { m })
}

/// Secours : couleurs fixes, puis leur pendant, puis noir ou blanc, la première tenant
/// 3:1 contre la barre et distincte des fonds déjà pris.
fn secours_distinct(mode: Mode, barre: Rgb, exclus: &[Rgb]) -> CouleurMode {
    let (fond, texte) = if contrast_ratio(NOIR, barre) >= contrast_ratio(BLANC, barre) {
        (NOIR, BLANC)
    } else {
        (BLANC, NOIR)
    };
    let dernier = CouleurMode { fond, texte };
    let [sombre, clair] = mode.secours();
    [sombre, clair, dernier]
        .into_iter()
        .find(|c| contrast_ratio(c.fond, barre) >= MIN_ONGLET_BARRE && !exclus.contains(&c.fond))
        .unwrap_or(dernier)
}

#[cfg(test)]
fn secours(mode: Mode, barre: Rgb) -> CouleurMode {
    secours_distinct(mode, barre, &[])
}

/// Couleur d'un mode : teinte de la palette, luminosité ajustée si un seuil n'est pas tenu.
fn couleur_mode(theme: &Theme, barre: Rgb, mode: Mode, exclus: &[Rgb]) -> CouleurMode {
    let seuil = theme.minimum.max(MIN_TEXTE);
    let accepte = |fond: Rgb| {
        let (texte, ratio) = meilleur_texte(theme, fond);
        (ratio >= seuil && contrast_ratio(fond, barre) >= MIN_ONGLET_BARRE).then_some(texte)
    };
    match ajuster(theme.palette[mode.indice_palette()], exclus, accepte) {
        Some((fond, texte)) => CouleurMode { fond, texte },
        None => secours_distinct(mode, barre, exclus),
    }
}

/// Calcule les couleurs des modes pour un thème et la couleur de la barre d'onglets.
///
/// Garanties, pour tout thème et toute barre : texte/fond au moins `max(4,5; minimum du
/// thème)`, fond/barre au moins 3:1, rayures entre elles au moins 3:1, et quatre fonds deux à
/// deux différents. Les teintes du thème sont gardées chaque fois que c'est possible.
pub fn couleurs_modes(theme: &Theme, barre: Rgb) -> CouleursModes {
    let ssh = couleur_mode(theme, barre, Mode::Ssh, &[]);
    let admin = couleur_mode(theme, barre, Mode::Admin, &[ssh.fond]);
    let root = couleur_mode(theme, barre, Mode::Root, &[ssh.fond, admin.fond]);
    let ia = couleur_mode(theme, barre, Mode::Ia, &[ssh.fond, admin.fond, root.fond]);
    let rayure_b = theme.fond;
    let rayure_a = ajuster(theme.palette[11], &[], |a| {
        (contrast_ratio(a, rayure_b) >= MIN_RAYURES).then_some(())
    })
    .map_or_else(
        // Toujours atteignable (le noir ou le blanc tient plus de 4,5:1) ; garde-fou.
        || {
            if contrast_ratio(NOIR, rayure_b) >= contrast_ratio(BLANC, rayure_b) {
                NOIR
            } else {
                BLANC
            }
        },
        |(a, ())| a,
    );
    CouleursModes {
        ssh,
        admin,
        root,
        ia,
        rayure_a,
        rayure_b,
        actif: couleur_actif(theme, barre),
    }
}

/// Trait de l'onglet actif : gris très clair sur une barre sombre, bleu du thème sur une
/// barre claire, luminosité ajustée pour tenir 3:1 contre la barre et contre le fond du
/// thème ; si aucune ne tient les deux, le premier tenant la barre seule.
fn couleur_actif(theme: &Theme, barre: Rgb) -> Rgb {
    let sombre = contrast_ratio(BLANC, barre) > contrast_ratio(NOIR, barre);
    let (prefere, dernier) = if sombre {
        (GRIS_ACTIF, BLANC)
    } else {
        (theme.palette[4], NOIR)
    };
    let tient = |c: Rgb, fond: Rgb| contrast_ratio(c, fond) >= MIN_ONGLET_BARRE;
    ajuster(prefere, &[], |c| {
        (tient(c, barre) && tient(c, theme.fond)).then_some(())
    })
    .map(|(c, ())| c)
    .or_else(|| {
        [prefere, theme.texte]
            .into_iter()
            .find(|c| tient(*c, barre))
    })
    .unwrap_or(dernier)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{
        theme_clair, theme_contraste_clair, theme_contraste_sombre, theme_sombre, Role,
    };

    fn integres() -> Vec<Theme> {
        vec![
            theme_sombre(),
            theme_clair(),
            theme_contraste_sombre(),
            theme_contraste_clair(),
        ]
    }

    fn pathologiques() -> Vec<Theme> {
        let mut gris = theme_sombre();
        gris.nom = "gris".into();
        gris.fond = rgb(0x808080);
        gris.texte = rgb(0x808080);
        gris.palette = [rgb(0x808080); 16];
        gris.roles = [Role::Texte; 16];
        let mut egal = theme_clair();
        egal.nom = "palette-egale-au-fond".into();
        egal.palette = [egal.fond; 16];
        let mut blanc = theme_contraste_clair();
        blanc.nom = "tout-blanc".into();
        blanc.fond = rgb(0xffffff);
        blanc.texte = rgb(0xffffff);
        blanc.palette = [rgb(0xffffff); 16];
        vec![gris, egal, blanc]
    }

    fn verifier(t: &Theme, barre: Rgb) {
        let c = couleurs_modes(t, barre);
        let seuil = t.minimum.max(4.5);
        for (nom, m) in [
            ("ssh", c.ssh),
            ("admin", c.admin),
            ("root", c.root),
            ("ia", c.ia),
        ] {
            let r = contrast_ratio(m.texte, m.fond);
            assert!(
                r >= seuil,
                "{} / {nom} / barre {barre}: texte {r:.2} < {seuil}",
                t.nom
            );
            let r = contrast_ratio(m.fond, barre);
            assert!(
                r >= MIN_ONGLET_BARRE,
                "{} / {nom} / barre {barre}: barre {r:.2}",
                t.nom
            );
        }
        let r = contrast_ratio(c.actif, barre);
        assert!(
            r >= MIN_ONGLET_BARRE,
            "{} / barre {barre}: onglet actif {r:.2}",
            t.nom
        );
        let r = contrast_ratio(c.rayure_a, c.rayure_b);
        assert!(
            r >= MIN_RAYURES,
            "{} / barre {barre}: rayures {r:.2}",
            t.nom
        );
        assert_ne!(c.ssh.fond, c.admin.fond, "{} / barre {barre}", t.nom);
        assert_ne!(c.ssh.fond, c.root.fond, "{} / barre {barre}", t.nom);
        assert_ne!(c.admin.fond, c.root.fond, "{} / barre {barre}", t.nom);
    }

    #[test]
    fn themes_integres_conformes() {
        for t in integres() {
            for barre in [t.fond, rgb(0xffffff), rgb(0x303030)] {
                verifier(&t, barre);
                let r = contrast_ratio(couleurs_modes(&t, barre).actif, t.fond);
                assert!(
                    r >= MIN_ONGLET_BARRE,
                    "{} / barre {barre}: actif/fond {r:.2}",
                    t.nom
                );
            }
        }
    }

    #[test]
    fn themes_pathologiques_conformes() {
        for t in pathologiques() {
            for barre in [
                t.fond,
                rgb(0xffffff),
                rgb(0x303030),
                rgb(0x000000),
                rgb(0x808080),
            ] {
                verifier(&t, barre);
            }
        }
    }

    #[test]
    fn onglet_actif_gris_sur_barre_sombre() {
        assert_eq!(
            couleurs_modes(&theme_sombre(), rgb(0x282828)).actif,
            GRIS_ACTIF
        );
        let clair = theme_clair();
        assert_eq!(
            couleurs_modes(&clair, rgb(0xfafafa)).actif,
            clair.palette[4]
        );
    }

    #[test]
    fn contraste_sombre_inchange() {
        let t = theme_contraste_sombre();
        let c = couleurs_modes(&t, rgb(0x2a2a2a));
        assert_eq!(c.ssh.fond, rgb(0x91b7ff));
        assert_eq!(c.admin.fond, rgb(0xffd75f));
        assert_eq!(c.root.fond, rgb(0xff9b9b));
        assert_eq!(c.rayure_a, rgb(0xffd75f));
        assert_eq!(c.rayure_b, rgb(0x2a2a2a));
    }

    #[test]
    fn fonds_distincts_quand_la_palette_s_effondre() {
        let mut t = theme_sombre();
        t.palette = [rgb(0xffffff); 16];
        verifier(&t, t.fond);
    }

    #[test]
    fn hsl_aller_retour() {
        for v in [
            0x000000, 0xffffff, 0x808080, 0x91b7ff, 0xffd75f, 0xb00020, 0x1f5fbf,
        ] {
            let c = rgb(v);
            assert_eq!(depuis_hsl(vers_hsl(c)), c, "{c}");
        }
    }

    #[test]
    fn secours_conformes_ou_pendant() {
        for barre in [
            rgb(0x000000),
            rgb(0xffffff),
            rgb(0x303030),
            rgb(0x808080),
            rgb(0x1f5fbf),
        ] {
            for mode in [Mode::Ssh, Mode::Admin, Mode::Root, Mode::Ia] {
                let m = secours(mode, barre);
                assert!(contrast_ratio(m.texte, m.fond) >= 4.5);
                assert!(
                    contrast_ratio(m.fond, barre) >= MIN_ONGLET_BARRE,
                    "{mode:?} {barre}"
                );
            }
        }
    }
}
