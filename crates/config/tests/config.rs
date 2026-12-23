// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests de la Task 3 : couleurs, thèmes, contraste, fichier de configuration.
#![allow(clippy::unwrap_used)]

use pupitre_config::*;
use std::error::Error;
use std::path::PathBuf;

type R = Result<(), Box<dyn Error>>;

#[test]
fn ratios_de_reference() -> R {
    assert!((contrast_ratio("#ffffff".parse()?, "#000000".parse()?) - 21.0).abs() < 0.01);
    assert!((contrast_ratio("#8a8ea6".parse()?, "#1e1e2e".parse()?) - 5.08).abs() < 0.01);
    assert!((contrast_ratio("#252630".parse()?, "#8a8ea6".parse()?) - 4.65).abs() < 0.01);
    // Le ratio ne dépend pas de l'ordre.
    let (a, b) = ("#123456".parse::<Rgb>()?, "#fedcba".parse::<Rgb>()?);
    assert_eq!(contrast_ratio(a, b), contrast_ratio(b, a));
    Ok(())
}

#[test]
fn themes_integres_conformes() {
    assert_eq!(check_theme(&theme_sombre()), vec![]);
    assert_eq!(check_theme(&theme_clair()), vec![]);
}

#[test]
fn mocha_d_origine_signale_le_gris() -> R {
    let mut t = theme_sombre();
    t.palette[0] = "#45475a".parse()?;
    t.palette[8] = "#585b70".parse()?;
    t.palette[15] = "#a6adc8".parse()?;
    let p = check_theme(&t);
    assert!(p.iter().any(
        |x| x.description == "couleur 8 (#585b70) sur le fond (#1e1e2e)"
            && (x.ratio - 2.46).abs() < 0.01
    ));
    assert_eq!(p.len(), 7, "{p:#?}"); // 1/0, 4/0, 9/0, 12/0, 15/0, 8/fond, 8/0
    Ok(())
}

#[test]
fn curseur_peu_visible_signale() -> R {
    let mut t = theme_sombre();
    t.curseur = "#2a2a3a".parse()?;
    let p = check_theme(&t);
    assert_eq!(p.len(), 1);
    assert!(p[0].description.starts_with("curseur"));
    assert_eq!(p[0].minimum, 3.0);
    Ok(())
}

#[test]
fn couleur_invalide_refusee() {
    for mauvais in [
        "#12010", "bleu", "", "#", "#1234567", "123456", "#12345g", "#ééé", "#1é345",
    ] {
        assert!(mauvais.parse::<Rgb>().is_err(), "{mauvais:?} accepté");
    }
}

#[test]
fn couleur_lue_et_affichee() -> R {
    let c: Rgb = "#A6E3a1".parse()?;
    assert_eq!(
        c,
        Rgb {
            r: 0xa6,
            g: 0xe3,
            b: 0xa1
        }
    );
    assert_eq!(c.to_string(), "#a6e3a1");
    Ok(())
}

#[test]
fn config_absente_donne_defauts() -> R {
    let d = tempfile::tempdir()?;
    let chemin = d.path().join("sous/dossier/pupitre.toml");
    assert!(creer_defaut_si_absent(&chemin)?);
    assert!(
        !creer_defaut_si_absent(&chemin)?,
        "ne recrée pas un fichier existant"
    );
    let c = charger(&chemin).map_err(|e| e.message)?;
    assert_eq!(c.police, "Luciole Mono 11");
    assert_eq!(c.historique_lignes, 10_000);
    assert_eq!(c, Config::default());
    Ok(())
}

#[test]
fn fichier_vide_donne_defauts() -> R {
    let d = tempfile::tempdir()?;
    let chemin = d.path().join("pupitre.toml");
    std::fs::write(&chemin, "# rien\n")?;
    assert_eq!(charger(&chemin).map_err(|e| e.message)?, Config::default());
    Ok(())
}

#[test]
fn valeurs_lues() -> R {
    let d = tempfile::tempdir()?;
    let chemin = d.path().join("pupitre.toml");
    std::fs::write(
        &chemin,
        "police = \"Iosevka 13\"\ntheme = \"clair\"\ncurseur_clignote = true\nhistorique_lignes = 500\nzoom_max_pourcent = 300\n",
    )?;
    let c = charger(&chemin).map_err(|e| e.message)?;
    assert_eq!(
        c,
        Config {
            police: "Iosevka 13".into(),
            theme: ThemeChoix::Clair,
            curseur_clignote: true,
            historique_lignes: 500,
            zoom_max_pourcent: 300,
            ..Config::default()
        }
    );
    std::fs::write(&chemin, "theme = \"~/themes/nuit.toml\"\n")?;
    assert!(matches!(
        charger(&chemin).map_err(|e| e.message)?.theme,
        ThemeChoix::Fichier(_)
    ));
    std::fs::write(&chemin, "theme = \"/etc/pupitre/nuit.toml\"\n")?;
    assert_eq!(
        charger(&chemin).map_err(|e| e.message)?.theme,
        ThemeChoix::Fichier(PathBuf::from("/etc/pupitre/nuit.toml"))
    );
    Ok(())
}

fn erreur(contenu: &str) -> ErreurConfig {
    let d = tempfile::tempdir().unwrap();
    let chemin = d.path().join("pupitre.toml");
    std::fs::write(&chemin, contenu).unwrap();
    charger(&chemin).unwrap_err()
}

#[test]
fn toml_invalide_donne_ligne() {
    let e = erreur("police = \"B612 Mono 11\"\nhistorique_lignes = \"beaucoup\"\n");
    assert_eq!(e.ligne, Some(2), "{e:?}");
    assert_eq!(erreur("a = = 1\n").ligne, Some(1));
}

#[test]
fn valeurs_hors_bornes_ou_inconnues_refusees() {
    assert_eq!(erreur("\n\ntheme = \"violet\"\n").ligne, Some(3));
    assert_eq!(erreur("zoom_max_pourcent = 50\n").ligne, Some(1));
    assert_eq!(erreur("police = \"  \"\n").ligne, Some(1));
    assert_eq!(
        erreur("polise = \"B612 Mono 11\"\n").ligne,
        Some(1),
        "clé inconnue (faute de frappe)"
    );
    assert!(erreur("historique_lignes = -3\n").ligne.is_some());
}

#[test]
fn messages_en_francais() {
    let m = |c: &str| erreur(c).message;
    assert_eq!(
        m("historique_lignes = \"beaucoup\"\n"),
        "type incorrect : le texte \"beaucoup\" au lieu de un nombre entier"
    );
    assert_eq!(
        m("curseur_clignote = 3\n"),
        "type incorrect : le nombre 3 au lieu de true ou false"
    );
    assert!(m("polise = \"x\"\n").starts_with("clé inconnue « polise »"));
    assert_eq!(
        m("zoom_max_pourcent = 99999999\n"),
        "zoom maximum 99999999 % hors limites (de 100 à 500)"
    );
    assert_eq!(
        m("historique_lignes = -3\n"),
        "historique de -3 lignes hors limites (de 0 à 1000000)"
    );
    assert!(m("police = \"a\"\npolice = \"b\"\n").starts_with("clé en double"));
    assert!(m("a = = 1\n").starts_with("syntaxe TOML incorrecte"));
    assert!(m("police = \" \"\n").starts_with("police vide"));
    assert!(m("theme = \"violet\"\n").starts_with("thème « violet » inconnu"));
}

#[test]
fn fichier_illisible_donne_erreur_sans_ligne() {
    let d = tempfile::tempdir().unwrap();
    let e = charger(&d.path().join("absent.toml")).unwrap_err();
    assert_eq!(e.ligne, None);
    std::fs::write(d.path().join("binaire.toml"), [0xff, 0xfe, 0x00]).unwrap();
    assert!(charger(&d.path().join("binaire.toml")).is_err());
}

#[test]
fn defaut_commente_est_valide() {
    // Le fichier fourni à l'utilisateur doit donner exactement les valeurs par défaut.
    let c: Config = toml::from_str(CONFIG_DEFAUT).unwrap();
    assert_eq!(c, Config::default());
}

#[test]
fn copie_selection_activee_par_defaut_et_desactivable() -> R {
    assert!(Config::default().copie_selection);
    let d = tempfile::tempdir()?;
    let chemin = d.path().join("pupitre.toml");
    std::fs::write(&chemin, "copie_selection = false\n")?;
    assert!(!charger(&chemin).map_err(|e| e.message)?.copie_selection);
    std::fs::write(&chemin, "copie_selection = \"oui\"\n")?;
    assert_eq!(charger(&chemin).unwrap_err().ligne, Some(1));
    Ok(())
}

#[test]
fn defauts_par_langue_memes_reglages() {
    // Chaque fichier par défaut, quelle que soit sa langue, donne exactement les mêmes clés et
    // valeurs que le français (seuls les commentaires diffèrent).
    let reference: toml::Table = toml::from_str(CONFIG_DEFAUT).unwrap();
    for l in LANGUES_CONFIG {
        let table: toml::Table = toml::from_str(config_defaut(l)).unwrap();
        assert_eq!(table, reference, "langue {l}");
    }
}

#[test]
fn langue_validee_et_lue_sans_tout_charger() -> R {
    let d = tempfile::tempdir()?;
    let chemin = d.path().join("pupitre.toml");
    std::fs::write(&chemin, "langue = \"de\"\n")?;
    assert_eq!(charger(&chemin).map_err(|e| e.message)?.langue, "de");
    assert_eq!(langue_configuree(&chemin).as_deref(), Some("de"));
    std::fs::write(&chemin, "langue = \"klingon\"\n")?;
    let e = charger(&chemin).unwrap_err();
    assert_eq!(e.ligne, Some(1));
    assert!(e.message.contains("klingon"), "{e}");
    assert_eq!(langue_configuree(&chemin), None);
    // Une autre erreur du fichier n'empêche pas de lire la langue.
    std::fs::write(&chemin, "langue = \"nl\"\nzoom_max_pourcent = 9999\n")?;
    assert!(charger(&chemin).is_err());
    assert_eq!(langue_configuree(&chemin).as_deref(), Some("nl"));
    std::fs::write(&chemin, "langue = \"\"\n")?;
    assert_eq!(langue_configuree(&chemin), None);
    assert_eq!(langue_configuree(&d.path().join("absent.toml")), None);
    Ok(())
}

#[test]
fn ecriture_atomique_garde_precedent() -> R {
    let d = tempfile::tempdir()?;
    let f = d.path().join("pupitre.toml");
    ecrire_atomique(&f, b"a")?;
    ecrire_atomique(&f, b"b")?;
    assert_eq!(std::fs::read(&f)?, b"b");
    assert_eq!(
        std::fs::read(d.path().join("pupitre.toml.precedent"))?,
        b"a"
    );
    let mut noms: Vec<_> = std::fs::read_dir(d.path())?
        .map(|e| e.map(|e| e.file_name().to_string_lossy().into_owned()))
        .collect::<Result<_, _>>()?;
    noms.sort();
    assert_eq!(
        noms,
        ["pupitre.toml", "pupitre.toml.precedent"],
        "aucun fichier temporaire restant"
    );
    Ok(())
}

#[test]
fn ecriture_atomique_suit_le_lien_symbolique() -> R {
    // Un fichier de config géré par un outil de dotfiles est souvent un lien : il doit rester un lien.
    let d = tempfile::tempdir()?;
    let vrai = d.path().join("vrai.toml");
    let lien = d.path().join("pupitre.toml");
    std::fs::write(&vrai, "a")?;
    std::os::unix::fs::symlink(&vrai, &lien)?;
    ecrire_atomique(&lien, b"b")?;
    assert!(std::fs::symlink_metadata(&lien)?.file_type().is_symlink());
    assert_eq!(std::fs::read(&vrai)?, b"b");
    Ok(())
}

#[test]
fn ecriture_atomique_garde_les_droits() -> R {
    use std::os::unix::fs::PermissionsExt;
    let d = tempfile::tempdir()?;
    let f = d.path().join("secret.toml");
    std::fs::write(&f, "a")?;
    std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o600))?;
    ecrire_atomique(&f, b"b")?;
    assert_eq!(std::fs::metadata(&f)?.permissions().mode() & 0o777, 0o600);
    Ok(())
}

#[test]
fn ecriture_dans_dossier_absent_echoue_proprement() {
    let d = tempfile::tempdir().unwrap();
    assert!(ecrire_atomique(&d.path().join("absent/x.toml"), b"a").is_err());
}

#[test]
fn chemin_config_suit_xdg() {
    // Seul test qui touche à l'environnement du processus.
    std::env::set_var("XDG_CONFIG_HOME", "/tmp/xdg-essai");
    assert_eq!(
        chemin_config(),
        PathBuf::from("/tmp/xdg-essai/pupitre/pupitre.toml")
    );
    std::env::set_var("XDG_CONFIG_HOME", "relatif/ignore");
    assert!(chemin_config().ends_with(".config/pupitre/pupitre.toml"));
    std::env::remove_var("XDG_CONFIG_HOME");
}

#[test]
fn shells_declares_lus() -> R {
    let d = tempfile::tempdir()?;
    let chemin = d.path().join("pupitre.toml");
    std::fs::write(
        &chemin,
        "shell = \"fish\"\ninvite = \"shell\"\nannonce_fin_commande = \"toutes\"\n\n\
         [[shells]]\nnom = \"Serveur\"\ncommande = [\"ssh\", \"serveur\"]\n\n\
         [[shells]]\nnom = \"Python\"\ncommande = [\"python3\"]\n",
    )?;
    let c = charger(&chemin).map_err(|e| e.message)?;
    assert_eq!(c.shell, "fish");
    assert_eq!(c.invite, Invite::Shell);
    assert_eq!(c.annonce_fin_commande, AnnonceFin::Toutes);
    assert_eq!(c.shells.len(), 2);
    assert_eq!(c.shells[0].nom, "Serveur");
    assert_eq!(c.shells[0].commande, ["ssh", "serveur"]);
    // Valeurs par défaut.
    let c = Config::default();
    assert_eq!(c.shell, "");
    assert_eq!(c.invite, Invite::Starship);
    assert_eq!(c.annonce_fin_commande, AnnonceFin::Longues);
    assert!(c.shells.is_empty());
    Ok(())
}

#[test]
fn commande_vide_refusee() {
    let base = "\n[[shells]]\nnom = \"X\"\n";
    for (commande, ligne) in [
        ("commande = []", 4),
        ("commande = [\"\"]", 4),
        ("commande = [\"-x\"]", 4),
        ("commande = [\"  \", \"a\"]", 4),
    ] {
        let e = erreur(&format!("{base}{commande}\n"));
        assert_eq!(e.ligne, Some(ligne), "{commande} : {e:?}");
    }
    assert_eq!(
        erreur("[[shells]]\nnom = \"\"\ncommande = [\"a\"]\n").ligne,
        Some(2)
    );
    assert!(erreur(&format!("{base}commande = []\n"))
        .message
        .contains("commande"));
}

#[test]
fn valeurs_inconnues_refusees() {
    let e = erreur("\ninvite = \"autre\"\n");
    assert_eq!(e.ligne, Some(2), "{e:?}");
    assert!(e.message.contains("autre"), "{}", e.message);
    let e = erreur("annonce_fin_commande = \"parfois\"\n");
    assert_eq!(e.ligne, Some(1));
    assert!(e.message.contains("parfois"));
    assert_eq!(erreur("shell = 3\n").ligne, Some(1));
}

#[test]
fn notifications_par_defaut() {
    let n = Config::default().notifications;
    assert_eq!(
        n,
        ReglagesNotifications {
            fin_commande_onglet: true,
            fin_commande_bulle: true,
            programme_onglet: true,
            programme_bulle: true,
            presse_papiers: true,
            cloche_onglet: true,
        }
    );
    // Section absente : mêmes valeurs.
    let c: Config = toml::from_str("police = \"B612 Mono 11\"\n").unwrap();
    assert_eq!(c.notifications, n);
}

#[test]
fn notifications_lues() -> R {
    let d = tempfile::tempdir()?;
    let chemin = d.path().join("pupitre.toml");
    std::fs::write(
        &chemin,
        "[notifications]\nfin_commande_bulle = false\npresse_papiers = false\n",
    )?;
    let c = charger(&chemin).map_err(|e| e.message)?;
    assert_eq!(
        c.notifications,
        ReglagesNotifications {
            fin_commande_bulle: false,
            presse_papiers: false,
            ..ReglagesNotifications::default()
        }
    );
    // Les autres réglages ne bougent pas.
    assert_eq!(
        Config {
            notifications: ReglagesNotifications::default(),
            ..c
        },
        Config::default()
    );
    std::fs::write(&chemin, "[notifications]\ncloche_onglet = \"non\"\n")?;
    assert_eq!(charger(&chemin).unwrap_err().ligne, Some(2));
    Ok(())
}

#[test]
fn config_bandeau_clavier() -> R {
    assert_eq!(Config::default().bandeau_clavier, BandeauClavier::Drapeau);
    let d = tempfile::tempdir()?;
    let chemin = d.path().join("pupitre.toml");
    for (texte, attendu) in [
        ("drapeau", BandeauClavier::Drapeau),
        ("nom", BandeauClavier::Nom),
        ("code", BandeauClavier::Code),
        ("masque", BandeauClavier::Masque),
    ] {
        std::fs::write(&chemin, format!("bandeau_clavier = \"{texte}\"\n"))?;
        let c = charger(&chemin).map_err(|e| e.message)?;
        assert_eq!(c.bandeau_clavier, attendu);
    }
    let e = erreur("\nbandeau_clavier = \"gros\"\n");
    assert_eq!(e.ligne, Some(2), "{e:?}");
    assert!(e.message.contains("gros"), "{}", e.message);
    assert!(e.message.contains("masque"), "{}", e.message);
    Ok(())
}

#[test]
fn cle_inconnue_refusee() -> R {
    let d = tempfile::tempdir()?;
    let chemin = d.path().join("pupitre.toml");
    std::fs::write(&chemin, "[notifications]\nbip = true\n")?;
    let e = charger(&chemin).unwrap_err();
    assert_eq!(e.ligne, Some(2));
    assert!(
        e.message.starts_with("clé inconnue « bip »"),
        "{}",
        e.message
    );
    // La liste proposée est celle de la section, pas celle du haut du fichier.
    assert!(e.message.contains("presse_papiers"), "{}", e.message);
    assert!(!e.message.contains("police"), "{}", e.message);
    Ok(())
}

#[test]
fn raccourcis_lus_avec_leur_ligne() -> R {
    assert!(Config::default().raccourcis.is_empty());
    let d = tempfile::tempdir()?;
    let chemin = d.path().join("pupitre.toml");
    std::fs::write(
        &chemin,
        "police = \"Luciole Mono 11\"\n\n[raccourcis]\n# un commentaire\ncopier = \"Ctrl+Maj+X\"\ncoller = \"\"\nplein_ecran = 5\n",
    )?;
    let c = charger(&chemin).map_err(|e| e.message)?;
    let lu = |cle: &str| c.raccourcis.iter().find(|r| r.cle == cle).cloned();
    let copier = lu("copier").unwrap();
    assert_eq!(
        (copier.valeur.as_str(), copier.ligne),
        ("Ctrl+Maj+X", Some(5))
    );
    let coller = lu("coller").unwrap();
    assert_eq!((coller.valeur.as_str(), coller.ligne), ("", Some(6)));
    // Une valeur qui n'est pas du texte n'invalide pas le fichier : elle sera refusée plus tard.
    assert_eq!(lu("plein_ecran").unwrap().ligne, Some(7));
    // Le reste de la configuration ne bouge pas.
    assert_eq!(
        Config {
            raccourcis: Vec::new(),
            ..c
        },
        Config::default()
    );
    Ok(())
}

#[test]
fn raccourcis_cle_inconnue_gardee_avec_sa_ligne() -> R {
    let d = tempfile::tempdir()?;
    let chemin = d.path().join("pupitre.toml");
    std::fs::write(&chemin, "[raccourcis]\ncopie = \"Ctrl+Maj+X\"\n")?;
    // La configuration reste valide : c'est Pupitre qui signale la clé, avec sa ligne.
    let c = charger(&chemin).map_err(|e| e.message)?;
    assert_eq!(c.raccourcis.len(), 1);
    assert_eq!(
        (c.raccourcis[0].cle.as_str(), c.raccourcis[0].ligne),
        ("copie", Some(2))
    );
    Ok(())
}

#[test]
fn fichier_par_defaut_sans_raccourcis_actifs() -> R {
    let c: Config = toml::from_str(CONFIG_DEFAUT)?;
    assert_eq!(c, Config::default());
    // Chaque action est listée (commentée) dans le fichier par défaut.
    for cle in ACTIONS_RACCOURCIS {
        assert!(
            CONFIG_DEFAUT.contains(&format!("# {cle} = \"")),
            "clé non documentée : {cle}"
        );
    }
    Ok(())
}

#[test]
fn config_contraste() -> R {
    let d = tempfile::tempdir()?;
    let f = d.path().join("pupitre.toml");
    std::fs::write(&f, "theme = \"contraste-sombre\"\n")?;
    assert_eq!(charger(&f)?.theme, ThemeChoix::ContrasteSombre);
    std::fs::write(&f, "theme = \"contraste-clair\"\n")?;
    assert_eq!(charger(&f)?.theme, ThemeChoix::ContrasteClair);
    Ok(())
}

#[test]
fn modes_par_defaut() {
    let m = Config::default().modes;
    assert!(m.indiquer);
    assert!(m.admins.is_empty());
    assert!(m.ia.is_empty());
    let c: Config = toml::from_str("police = \"B612 Mono 11\"\n").unwrap();
    assert_eq!(c.modes, m);
}

#[test]
fn modes_lus() -> R {
    let d = tempfile::tempdir()?;
    let chemin = d.path().join("pupitre.toml");
    std::fs::write(
        &chemin,
        "[modes]\nindiquer = false\nadmins = [\"deploy\", \"bob@serveur-web\"]\nia = [\"mistral\"]\n",
    )?;
    let c = charger(&chemin).map_err(|e| e.message)?;
    assert!(!c.modes.indiquer);
    assert_eq!(c.modes.admins, ["deploy", "bob@serveur-web"]);
    assert_eq!(c.modes.ia, ["mistral"]);
    Ok(())
}

#[test]
fn modes_cle_inconnue_refusee_avec_ligne() -> R {
    let d = tempfile::tempdir()?;
    let chemin = d.path().join("pupitre.toml");
    std::fs::write(&chemin, "[modes]\nindiquer = true\nbip = true\n")?;
    let e = charger(&chemin).unwrap_err();
    assert_eq!(e.ligne, Some(3));
    assert!(
        e.message.starts_with("clé inconnue « bip »"),
        "{}",
        e.message
    );
    assert!(e.message.contains("indiquer, admins, ia"), "{}", e.message);
    assert!(!e.message.contains("police"), "{}", e.message);
    Ok(())
}

#[test]
fn modes_est_admin() {
    let m = pupitre_config::ReglagesModes {
        indiquer: true,
        admins: vec![
            "deploy".into(),
            "bob@serveur-web".into(),
            String::new(),
            "@x".into(),
        ],
        ..Default::default()
    };
    assert!(m.est_admin("deploy", "a", "b"));
    assert!(!m.est_admin("Deploy", "a", "b"));
    assert!(m.est_admin("bob", "serveur-web", "10.0.0.1"));
    assert!(m.est_admin("bob", "autre", "SERVEUR-WEB"));
    assert!(!m.est_admin("bob", "autre", "10.0.0.1"));
    assert!(!m.est_admin("", "x", "x"));
    assert!(!m.est_admin("alice", "serveur-web", "serveur-web"));
}

#[test]
fn cle_inconnue_du_haut_liste_modes_et_raccourcis() {
    let e = erreur("bip = 1\n");
    assert_eq!(e.ligne, Some(1));
    assert!(e.message.contains("modes"), "{}", e.message);
    assert!(e.message.contains("raccourcis"), "{}", e.message);
}

#[test]
fn modes_admins_texte_refuse_en_francais() {
    let e = erreur("[modes]\nadmins = \"deploy\"\n");
    assert_eq!(e.ligne, Some(2), "{e:?}");
    assert!(e.message.contains("liste"), "{}", e.message);
    assert!(!e.message.contains("sequence"), "{}", e.message);
}
