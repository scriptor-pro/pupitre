// SPDX-License-Identifier: GPL-3.0-or-later
//! `relire_polices` ne relit fontconfig que si une police ou sa configuration a changé : une
//! police absente du système (faute de frappe, police désinstallée) ne fait plus relire toute
//! la configuration à chaque rechargement. Une police posée pendant que Pupitre tourne reste
//! vue. Processus à part : les dossiers personnels sont isolés avant le premier appel à
//! fontconfig.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use pupitre::polices::relire_polices;
use std::path::Path;

#[test]
fn fontconfig_relu_seulement_apres_un_changement() {
    let perso = tempfile::tempdir().unwrap();
    let polices = perso.path().join(".local/share/fonts");
    std::fs::create_dir_all(&polices).unwrap();
    std::env::set_var("HOME", perso.path());
    std::env::set_var("XDG_DATA_HOME", perso.path().join(".local/share"));
    std::env::set_var("XDG_CACHE_HOME", perso.path().join(".cache"));
    // Pas de configuration personnelle de fontconfig au démarrage.
    let conf = perso.path().join(".config/fontconfig");
    std::env::set_var("XDG_CONFIG_HOME", perso.path().join(".config"));

    // Premier appel : la configuration est chargée ; aucun changement ensuite.
    relire_polices();
    assert!(!relire_polices(), "fontconfig relu sans aucun changement");
    assert!(
        !relire_polices(),
        "fontconfig relu sans aucun changement (2e fois)"
    );

    // Une police posée dans ~/.local/share/fonts, dans la même seconde que la dernière
    // vérification : vue quand même.
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/fonts/AtkinsonHyperlegibleMono-Regular.ttf");
    let dossier = polices.join("Nouvelle");
    std::fs::create_dir_all(&dossier).unwrap();
    std::fs::copy(&source, dossier.join("Nouvelle-Regular.ttf")).unwrap();
    assert!(
        relire_polices(),
        "police posée pendant l'exécution : fontconfig non relu"
    );
    assert!(
        !relire_polices(),
        "fontconfig relu de nouveau sans changement"
    );

    // Configuration personnelle créée pendant l'exécution (absente au démarrage, donc pas
    // dans la liste des fichiers lus par fontconfig) : vue, puis un conf.d créé ensuite.
    std::fs::create_dir_all(&conf).unwrap();
    std::fs::write(
        conf.join("fonts.conf"),
        "<?xml version=\"1.0\"?>\n<!DOCTYPE fontconfig SYSTEM \"fonts.dtd\">\n<fontconfig/>\n",
    )
    .unwrap();
    assert!(relire_polices(), "fonts.conf créé : fontconfig non relu");
    assert!(!relire_polices());
    std::fs::create_dir_all(conf.join("conf.d")).unwrap();
    assert!(relire_polices(), "conf.d créé : fontconfig non relu");
    assert!(!relire_polices());
}
