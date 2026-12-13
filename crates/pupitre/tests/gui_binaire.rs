// SPDX-License-Identifier: GPL-3.0-or-later
//! Le vrai programme `pupitre` démarre et tient debout. Les autres tests graphiques
//! construisent l'interface dans leur propre processus et ne passent jamais par `main` :
//! une panique au démarrage (appel GTK avant l'initialisation) leur échappait.
//! Lancé par `scripts/test-x11.sh` et `scripts/test-wayland.sh` ; ignoré sinon.
//!
//! Second test : `exit` dans le dernier onglet arrête le programme et son fond, même après
//! une commande en échec (`exit` rend alors le code 1).
//!
//! Dossiers personnels et d'exécution temporaires ; le fond est celui des tests (sans
//! accès au trousseau). À la fin, les sessions sont fermées pour que le fond s'arrête.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod commun;

use commun::*;
use pupitre_proto::{
    read_frame, write_frame, ClientMsg, MarqueCommande, ServerMsg, SessionId, VERSION,
};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

fn main() {
    if !actives() {
        return;
    }
    bus_prive();
    compiler();
    binaire_demarre();
    exit_arrete_pupitre();
}

/// Lance le vrai `pupitre` avec `shell`, dans des dossiers temporaires (gardés par `t`).
/// Rend le processus et le chemin du socket de son fond.
fn lancer(t: &tempfile::TempDir, shell: &str) -> (Child, std::path::PathBuf) {
    let runtime = t.path().join("run");
    std::fs::create_dir(&runtime).unwrap();
    std::fs::set_permissions(&runtime, std::fs::Permissions::from_mode(0o700)).unwrap();
    let socket = runtime.join("pupitre").join("fond.sock");

    let mut commande = Command::new(racine().join("target/debug/pupitre"));
    // Le socket Wayland vit dans le vrai XDG_RUNTIME_DIR : son chemin complet est donné,
    // puisque XDG_RUNTIME_DIR change ci-dessous.
    if let (Some(rt), Some(wd)) = (
        std::env::var_os("XDG_RUNTIME_DIR"),
        std::env::var_os("WAYLAND_DISPLAY"),
    ) {
        commande.env("WAYLAND_DISPLAY", Path::new(&rt).join(wd));
    }
    let pupitre = commande
        .env("HOME", t.path())
        .env("XDG_RUNTIME_DIR", &runtime)
        .env("XDG_CONFIG_HOME", t.path().join("config"))
        .env("XDG_CACHE_HOME", t.path().join("cache"))
        .env("XDG_DATA_HOME", t.path().join("data"))
        .env("TMPDIR", t.path())
        .env("SHELL", shell)
        // Intégration du shell prise dans les sources, pas dans un paquet installé.
        .env("PUPITRE_ASSETS", racine().join("assets"))
        .env_remove("SSH_AUTH_SOCK")
        .spawn()
        .expect("lancement de pupitre");
    (pupitre, socket)
}

fn binaire_demarre() {
    let t = tempfile::tempdir().unwrap();
    let (mut pupitre, socket) = lancer(&t, "/bin/sh");

    // Le programme doit encore tourner après quelques secondes, et avoir joint son fond.
    let limite = Instant::now() + Duration::from_secs(5);
    while Instant::now() < limite {
        if let Some(statut) = pupitre.try_wait().unwrap() {
            fermer_sessions(&socket);
            panic!("pupitre s'est arrêté au démarrage : {statut}");
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let fond_joint = socket.exists();
    let _ = pupitre.kill();
    let _ = pupitre.wait();
    fermer_sessions(&socket);
    assert!(fond_joint, "pupitre n'a pas lancé son processus de fond");
    println!("test binaire_demarre ... ok");
}

/// `false; exit` dans le seul onglet : la fenêtre se ferme, `pupitre` s'arrête de lui-même,
/// et son fond aussi (plus aucune session). Bash, pour que l'invite soit marquée (OSC 133).
fn exit_arrete_pupitre() {
    let t = tempfile::tempdir().unwrap();
    let (mut pupitre, socket) = lancer(&t, "/bin/bash");
    let resultat = (|| {
        let (mut flux, id) = attendre_invite(&socket)?;
        write_frame(
            &mut flux,
            &ClientMsg::Input {
                id,
                data: b"false; exit\n".to_vec(),
            },
        )
        .map_err(|e| e.to_string())?;
        drop(flux);
        let limite = Instant::now() + Duration::from_secs(15);
        while Instant::now() < limite {
            if let Some(statut) = pupitre.try_wait().unwrap() {
                if !statut.success() {
                    return Err(format!("pupitre s'est arrêté en erreur : {statut}"));
                }
                let limite = Instant::now() + Duration::from_secs(10);
                while socket.exists() && Instant::now() < limite {
                    std::thread::sleep(Duration::from_millis(100));
                }
                if socket.exists() {
                    return Err("le processus de fond ne s'est pas arrêté".into());
                }
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        Err("pupitre tourne encore après exit".into())
    })();
    let _ = pupitre.kill();
    let _ = pupitre.wait();
    fermer_sessions(&socket);
    if let Err(e) = resultat {
        panic!("exit_arrete_pupitre : {e}");
    }
    println!("test exit_arrete_pupitre ... ok");
}

/// Se joint au fond une fois là, s'attache à la session de la fenêtre et attend que son
/// shell affiche l'invite (marque A).
fn attendre_invite(socket: &Path) -> Result<(UnixStream, SessionId), String> {
    let limite = Instant::now() + Duration::from_secs(15);
    let mut flux = loop {
        if let Ok(f) = UnixStream::connect(socket) {
            break f;
        }
        if Instant::now() > limite {
            return Err("pas de processus de fond".into());
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    flux.set_read_timeout(Some(Duration::from_secs(15)))
        .map_err(|e| e.to_string())?;
    write_frame(&mut flux, &ClientMsg::Hello { version: VERSION }).map_err(|e| e.to_string())?;
    let id = loop {
        write_frame(&mut flux, &ClientMsg::List).map_err(|e| e.to_string())?;
        let sessions = loop {
            match read_frame::<_, ServerMsg>(&mut flux) {
                Ok(ServerMsg::Sessions(s)) => break s,
                Ok(_) => {}
                Err(e) => return Err(format!("lecture : {e}")),
            }
        };
        if let Some(s) = sessions.first() {
            break s.id;
        }
        if Instant::now() > limite {
            return Err("aucune session ouverte par la fenêtre".into());
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    write_frame(&mut flux, &ClientMsg::Attach { id }).map_err(|e| e.to_string())?;
    loop {
        match read_frame::<_, ServerMsg>(&mut flux) {
            Ok(ServerMsg::ReplayMarque { marques, .. })
                if marques.iter().any(|(_, m)| *m == MarqueCommande::Invite) =>
            {
                return Ok((flux, id))
            }
            Ok(ServerMsg::Marque {
                marque: MarqueCommande::Invite,
                ..
            }) => return Ok((flux, id)),
            Ok(_) => {}
            Err(e) => return Err(format!("pas d'invite : {e}")),
        }
    }
}

/// Ferme toutes les sessions du fond, puis attend qu'il s'arrête (socket retiré).
fn fermer_sessions(socket: &Path) {
    let Ok(mut flux) = UnixStream::connect(socket) else {
        return;
    };
    flux.set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    write_frame(&mut flux, &ClientMsg::Hello { version: VERSION }).unwrap();
    write_frame(&mut flux, &ClientMsg::List).unwrap();
    let sessions = loop {
        match read_frame::<_, ServerMsg>(&mut flux) {
            Ok(ServerMsg::Sessions(s)) => break s,
            Ok(_) => {}
            Err(_) => return,
        }
    };
    for s in sessions {
        let _ = write_frame(&mut flux, &ClientMsg::Close { id: s.id });
    }
    drop(flux);
    let limite = Instant::now() + Duration::from_secs(30);
    while socket.exists() && Instant::now() < limite {
        std::thread::sleep(Duration::from_millis(200));
    }
    assert!(!socket.exists(), "le processus de fond ne s'est pas arrêté");
}
