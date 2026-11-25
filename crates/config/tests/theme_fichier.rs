// SPDX-License-Identifier: GPL-3.0-or-later
//! Thèmes en fichier TOML : héritage d'un thème intégré, couleurs, rôles, erreurs avec ligne.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use pupitre_config::{charger_theme, check_theme, theme_clair, theme_sombre, Rgb, Role};
use std::io::Write;

fn fichier(contenu: &str) -> tempfile::NamedTempFile {
    let mut f = tempfile::NamedTempFile::new().unwrap();
    f.write_all(contenu.as_bytes()).unwrap();
    f
}

fn rgb(s: &str) -> Rgb {
    s.parse().unwrap()
}

#[test]
fn fichier_vide_donne_le_sombre() {
    let f = fichier("");
    let t = charger_theme(f.path()).unwrap();
    let mut attendu = theme_sombre();
    attendu.nom = t.nom.clone();
    assert_eq!(t, attendu);
}

#[test]
fn base_clair_et_couleur_modifiee() {
    let f = fichier(
        "nom = \"mien\"\nbase = \"clair\"\nfond = \"#ffffff\"\n[couleurs]\n8 = \"#585b70\"\n",
    );
    let t = charger_theme(f.path()).unwrap();
    assert_eq!(t.nom, "mien");
    assert_eq!(t.fond, rgb("#ffffff"));
    assert_eq!(t.palette[8], rgb("#585b70"));
    assert_eq!(t.palette[1], theme_clair().palette[1]);
    assert_eq!(t.roles, theme_clair().roles);
}

#[test]
fn palette_complete_et_roles() {
    let couleurs: Vec<String> = (0..16).map(|i| format!("\"#0000{i:02x}\"")).collect();
    let texte = format!(
        "palette = [{}]\n[roles]\n0 = \"texte\"\n7 = \"fond\"\n8 = \"texte et fond\"\n",
        couleurs.join(", ")
    );
    let t = charger_theme(fichier(&texte).path()).unwrap();
    assert_eq!(t.palette[15], rgb("#00000f"));
    assert_eq!(t.roles[0], Role::Texte);
    assert_eq!(t.roles[7], Role::Fond);
    assert_eq!(t.roles[8], Role::TexteEtFond);
}

#[test]
fn mocha_d_origine_echoue_au_controle() {
    let f = fichier("[couleurs]\n8 = \"#585b70\"\n");
    let t = charger_theme(f.path()).unwrap();
    let p = check_theme(&t);
    assert!(p.iter().any(
        |p| p.description == "couleur 8 (#585b70) sur le fond (#1e1e2e)"
            && (p.ratio - 2.46).abs() < 0.01
    ));
}

#[test]
fn erreurs_avec_ligne() {
    let cas = [
        ("nom = \"x\"\nfond = \"rouge\"\n", 2, "couleur invalide"),
        ("palette = [\"#000000\"]\n", 1, "16 couleurs"),
        ("[couleurs]\n16 = \"#000000\"\n", 2, "de 0 à 15"),
        ("[roles]\n3 = \"decor\"\n", 2, "rôle"),
        ("base = \"rose\"\n", 1, "base"),
        ("inconnu = 1\n", 1, "inconnu"),
    ];
    for (texte, ligne, motif) in cas {
        let e = charger_theme(fichier(texte).path()).unwrap_err();
        assert_eq!(e.ligne, Some(ligne), "{texte:?} → {e}");
        assert!(e.message.contains(motif), "{texte:?} → {e}");
    }
}

#[test]
fn fichier_absent_sans_panique() {
    let e = charger_theme(std::path::Path::new("/nexiste/pas/theme.toml")).unwrap_err();
    assert_eq!(e.ligne, None);
}

#[test]
fn probleme_affiche_en_francais() {
    let f = fichier("[couleurs]\n8 = \"#585b70\"\n");
    let t = charger_theme(f.path()).unwrap();
    let p = check_theme(&t);
    let textes: Vec<String> = p.iter().map(|p| p.to_string()).collect();
    assert!(
        textes.contains(
            &"couleur 8 (#585b70) sur le fond (#1e1e2e) : 2,46:1, minimum 4,5:1".to_string()
        ),
        "{textes:?}"
    );
    let mut curseur = theme_sombre();
    curseur.curseur = rgb("#252630");
    let p = check_theme(&curseur);
    assert!(
        p.iter().any(|p| p.to_string().ends_with(", minimum 3:1")),
        "{p:?}"
    );
}

#[test]
fn themes_contraste_conformes() {
    use pupitre_config::{theme_contraste_clair, theme_contraste_sombre};
    for t in [theme_contraste_sombre(), theme_contraste_clair()] {
        assert_eq!(t.minimum, 7.0, "{}", t.nom);
        assert_eq!(check_theme(&t), vec![], "{}", t.nom);
    }
    // Valeurs validées par le porteur (maquettes/theme-contraste-valeurs.md).
    let s = theme_contraste_sombre();
    assert_eq!(s.nom, "contraste-sombre");
    assert_eq!((s.fond, s.texte), (rgb("#2a2a2a"), rgb("#ffffff")));
    assert_eq!(s.palette[1], rgb("#ff9b9b"));
    assert_eq!(s.palette[4], rgb("#91b7ff"));
    assert_eq!(s.palette[8], rgb("#b6b6b6"));
    assert_eq!(
        (s.selection_fond, s.selection_texte),
        (rgb("#000080"), rgb("#ffffff"))
    );
    assert!(!s.est_clair());
    let c = theme_contraste_clair();
    assert_eq!(c.nom, "contraste-clair");
    assert_eq!((c.fond, c.texte), (rgb("#f5f5f5"), rgb("#000000")));
    assert_eq!(c.palette[1], rgb("#9e0000"));
    assert_eq!(c.palette[2], rgb("#005a00"));
    assert_eq!(c.palette[7], rgb("#eaeaea"));
    assert_eq!(c.palette[15], rgb("#f5f5f5"));
    assert_eq!(
        (c.selection_fond, c.selection_texte),
        (rgb("#b3d4ff"), rgb("#000000"))
    );
    assert_eq!(c.roles[7], Role::Fond);
    assert_eq!(c.roles[15], Role::Fond);
    assert!(c.est_clair());
}

#[test]
fn themes_existants_inchanges() {
    let s = theme_sombre();
    assert_eq!(s.minimum, 4.5);
    assert_eq!((s.fond, s.texte), (rgb("#1e1e2e"), rgb("#cdd6f4")));
    assert_eq!(s.palette[8], rgb("#8a8ea6"));
    assert!(!s.est_clair());
    let c = theme_clair();
    assert_eq!(c.minimum, 4.5);
    assert_eq!((c.fond, c.texte), (rgb("#eff1f5"), rgb("#4c4f69")));
    assert_eq!(c.palette[8], rgb("#5c5f77"));
    assert!(c.est_clair());
}

#[test]
fn minimum_7_signale_le_sombre_ordinaire() {
    let mut t = theme_sombre();
    t.minimum = 7.0;
    let p = check_theme(&t);
    assert!(!p.is_empty());
    assert!(p.iter().all(|p| p.minimum == 7.0 || p.minimum == 3.0));
}

#[test]
fn theme_fichier_minimum() {
    let f = fichier("minimum = 7\n");
    assert_eq!(charger_theme(f.path()).unwrap().minimum, 7.0);
    let f = fichier("minimum = 5.5\n");
    assert_eq!(charger_theme(f.path()).unwrap().minimum, 5.5);
    let f = fichier("");
    assert_eq!(charger_theme(f.path()).unwrap().minimum, 4.5);
    // Une base à contraste élevé garde son minimum, sauf indication contraire.
    let f = fichier("base = \"contraste-sombre\"\n");
    let t = charger_theme(f.path()).unwrap();
    assert_eq!(t.minimum, 7.0);
    assert_eq!(t.fond, rgb("#2a2a2a"));
    let f = fichier("base = \"contraste-clair\"\n");
    assert_eq!(charger_theme(f.path()).unwrap().fond, rgb("#f5f5f5"));
    let f = fichier("\nminimum = 3\n");
    let e = charger_theme(f.path()).unwrap_err().to_string();
    assert!(e.contains("ligne 2"), "{e}");
    assert!(e.contains("4,5"), "{e}");
}
