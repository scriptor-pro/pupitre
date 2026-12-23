// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests du client : démarrage automatique du processus de fond, partage, perte de connexion.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use pupitre::client::{connect_or_spawn_at, Client};
use pupitre_proto::{ClientMsg, ServerMsg, SessionId};
use std::path::PathBuf;
use std::process::{Child, Command};
use std::sync::Once;
use std::time::{Duration, Instant};

/// Compile pupitre-fond (une fois) et indique son chemin au client.
fn binaire_fond() -> PathBuf {
    static COMPILATION: Once = Once::new();
    let racine = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    COMPILATION.call_once(|| {
        let ok = Command::new(env!("CARGO"))
            .args(["build", "-q", "-p", "pupitre-fond", "--bin", "pupitre-fond"])
            .current_dir(&racine)
            .status()
            .unwrap()
            .success();
        assert!(ok, "compilation de pupitre-fond");
    });
    let b = racine.join("target/debug/pupitre-fond");
    std::env::set_var("PUPITRE_FOND", &b);
    b
}

/// Environnement commun des tests : ni l'agent SSH réel, ni le dossier d'exécution ou le
/// `/tmp` de l'utilisateur ne sont visibles du processus de fond (posé une seule fois).
fn isoler_ssh() -> &'static std::path::Path {
    use std::os::unix::fs::PermissionsExt;
    static BASE: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
    BASE.get_or_init(|| {
        let b = tempfile::tempdir().unwrap();
        for v in ["SSH_AUTH_SOCK", "SSH_ASKPASS", "SSH_ASKPASS_REQUIRE"] {
            std::env::remove_var(v);
        }
        let (run, tmp) = (b.path().join("run"), b.path().join("tmp"));
        std::fs::create_dir_all(&run).unwrap();
        std::fs::set_permissions(&run, std::fs::Permissions::from_mode(0o700)).unwrap();
        std::fs::create_dir_all(&tmp).unwrap();
        std::env::set_var("XDG_RUNTIME_DIR", &run);
        std::env::set_var("TMPDIR", &tmp);
        // Le fond charge les clés mémorisées du trousseau : hors du trousseau jetable des
        // scripts de test, il ne doit voir aucun bus (donc jamais le vrai trousseau).
        if !trousseau_jetable_verifie(std::env::var("PUPITRE_TROUSSEAU_JETABLE").ok()) {
            std::env::set_var(
                "DBUS_SESSION_BUS_ADDRESS",
                "unix:path=/nonexistent/pupitre-test",
            );
        }
        b
    })
    .path()
}

/// Vrai seulement si `marque` (valeur de `PUPITRE_TROUSSEAU_JETABLE`, posée par
/// `scripts/trousseau-test.sh`) est le PID du démon qui possède `org.freedesktop.secrets`
/// sur le bus courant : une variable égarée (shell lancé sous le script, ancienne valeur
/// « 1 ») ne suffit jamais à approcher un trousseau.
fn trousseau_jetable_verifie(marque: Option<String>) -> bool {
    let Some(pid) = marque.filter(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
    else {
        return false;
    };
    std::process::Command::new("busctl")
        .args(["--user", "status", "org.freedesktop.secrets"])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()
        .is_some_and(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .any(|l| l.strip_prefix("PID=") == Some(pid.as_str()))
        })
}

fn dossier() -> (tempfile::TempDir, PathBuf) {
    binaire_fond();
    isoler_ssh();
    // Garde : le fond de ces tests ne voit jamais le trousseau réel de l'utilisateur.
    assert!(
        trousseau_jetable_verifie(std::env::var("PUPITRE_TROUSSEAU_JETABLE").ok())
            || std::env::var("DBUS_SESSION_BUS_ADDRESS").is_ok_and(|a| a.contains("/nonexistent/")),
        "bus D-Bus réel visible par le fond des tests"
    );
    let d = tempfile::tempdir().unwrap();
    let socket = d.path().join("pupitre/fond.sock");
    (d, socket)
}

/// Attend un message accepté par `f` sur le canal du client.
fn attendre<T>(
    rx: &async_channel::Receiver<ServerMsg>,
    mut f: impl FnMut(&ServerMsg) -> Option<T>,
) -> T {
    let limite = Instant::now() + Duration::from_secs(10);
    while Instant::now() < limite {
        match rx.try_recv() {
            Ok(m) => {
                if let Some(t) = f(&m) {
                    return t;
                }
            }
            Err(_) => std::thread::sleep(Duration::from_millis(10)),
        }
    }
    panic!("message attendu non reçu");
}

fn ouvrir(c: &Client, rx: &async_channel::Receiver<ServerMsg>) -> SessionId {
    c.send(ClientMsg::Open {
        argv: Some(vec!["/bin/sh".into()]),
        cwd: None,
        cols: 80,
        rows: 24,
    })
    .unwrap();
    attendre(rx, |m| {
        if let ServerMsg::Opened { id } = m {
            Some(*id)
        } else {
            None
        }
    })
}

#[test]
fn demarre_le_fond_si_absent() {
    let (_d, socket) = dossier();
    assert!(!socket.exists());
    let (_c, rx) = connect_or_spawn_at(&socket).unwrap();
    attendre(&rx, |m| {
        matches!(m, ServerMsg::Welcome { .. }).then_some(())
    });
    assert!(socket.exists());
}

#[test]
fn deux_clients_voient_les_memes_sessions() {
    let (_d, socket) = dossier();
    let (c1, rx1) = connect_or_spawn_at(&socket).unwrap();
    let id = ouvrir(&c1, &rx1);
    let (c2, rx2) = connect_or_spawn_at(&socket).unwrap();
    c2.send(ClientMsg::List).unwrap();
    let v = attendre(&rx2, |m| {
        if let ServerMsg::Sessions(v) = m {
            Some(v.clone())
        } else {
            None
        }
    });
    assert_eq!(v.iter().map(|s| s.id).collect::<Vec<_>>(), vec![id]);
    // Sortie diffusée aux deux clients.
    c2.send(ClientMsg::Input {
        id,
        data: b"echo par''tage\n".to_vec(),
    })
    .unwrap();
    for rx in [&rx1, &rx2] {
        let mut tout = Vec::new();
        attendre(rx, |m| match m {
            ServerMsg::Output { data, .. } => {
                tout.extend(data);
                String::from_utf8_lossy(&tout)
                    .contains("partage")
                    .then_some(())
            }
            _ => None,
        });
    }
    c1.send(ClientMsg::Close { id }).unwrap();
    attendre(&rx1, |m| {
        matches!(m, ServerMsg::Exited { .. }).then_some(())
    });
}

#[test]
fn perte_de_connexion_signalee() {
    let (_d, socket) = dossier();
    let mut fond: Child = Command::new(binaire_fond())
        .arg("--socket")
        .arg(&socket)
        .spawn()
        .unwrap();
    // Attendre que CE processus de fond écoute ; sinon le client en lancerait un second
    // et la mort du premier ne couperait pas la connexion.
    let limite = Instant::now() + Duration::from_secs(10);
    while std::os::unix::net::UnixStream::connect(&socket).is_err() {
        assert!(Instant::now() < limite, "le processus de fond n'écoute pas");
        std::thread::sleep(Duration::from_millis(20));
    }
    let (c, rx) = connect_or_spawn_at(&socket).unwrap();
    fond.kill().unwrap();
    fond.wait().unwrap();
    attendre(&rx, |m| {
        matches!(m, ServerMsg::Error(e) if e == "connexion perdue").then_some(())
    });
    // Envoyer après la perte : une erreur, jamais une panique ni un blocage.
    let limite = Instant::now() + Duration::from_secs(2);
    while c.send(ClientMsg::List).is_ok() {
        assert!(Instant::now() < limite, "l'envoi aurait dû échouer");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn fond_introuvable_donne_une_erreur() {
    let (_d, socket) = dossier();
    // Variable propre à ce test : le chemin du binaire est passé explicitement.
    let r = pupitre::client::connect_or_spawn_with(
        &socket,
        Some(PathBuf::from("/nexiste/pupitre-fond")),
    );
    assert!(r.is_err());
}

#[test]
fn client_v6_negocie_6() {
    let (_d, socket) = dossier();
    let (c, rx) = connect_or_spawn_at(&socket).unwrap();
    assert_eq!(c.version(), 6);
    let v = attendre(&rx, |m| match m {
        ServerMsg::Welcome { version } => Some(*version),
        _ => None,
    });
    assert_eq!(v, 6);
}

/// Faux processus de fond de la version 3 : refuse `Hello { 6 }` à `Hello { 4 }`, accepte `Hello { 3 }` ;
/// l'interface fonctionne sans copie OSC 52 ni notification de programme.
#[test]
fn fond_v3_negocie_v3() {
    use pupitre_proto::{read_frame, write_frame};
    let (_d, socket, ecoute) = faux_socket();
    let serveur = std::thread::spawn(move || {
        let mut vus = Vec::new();
        for _ in 0..4 {
            let (mut f, _) = ecoute.accept().unwrap();
            let ClientMsg::Hello { version } = read_frame(&mut f).unwrap() else {
                panic!("Hello attendu");
            };
            vus.push(version);
            if version == 3 {
                write_frame(&mut f, &ServerMsg::Welcome { version: 3 }).unwrap();
                let _ = read_frame::<_, ClientMsg>(&mut f);
            } else {
                write_frame(&mut f, &ServerMsg::Error("version incompatible".into())).unwrap();
            }
        }
        vus
    });
    let (c, rx) = pupitre::client::connect_or_spawn_with(&socket, None).unwrap();
    assert_eq!(c.version(), 3);
    attendre(&rx, |m| {
        matches!(m, ServerMsg::Welcome { version: 3 }).then_some(())
    });
    drop(c);
    assert_eq!(serveur.join().unwrap(), vec![6, 5, 4, 3]);
}

/// Faux processus de fond de la version 1 : refuse `Hello { 6 }` à `Hello { 2 }`
/// avec le texte exact du vrai serveur puis ferme ; accepte `Hello { 1 }` à la connexion
/// suivante (descente 6, 5, 4, 3, 2, 1).
#[test]
fn repli_v1_face_a_un_fond_ancien() {
    use pupitre_proto::{read_frame, write_frame};
    use std::os::unix::fs::DirBuilderExt;
    use std::os::unix::net::UnixListener;

    let d = tempfile::tempdir().unwrap();
    let dossier = d.path().join("pupitre");
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&dossier)
        .unwrap();
    let socket = dossier.join("fond.sock");
    let ecoute = UnixListener::bind(&socket).unwrap();
    let serveur = std::thread::spawn(move || {
        let mut vus = Vec::new();
        for _ in 0..6 {
            let (mut f, _) = ecoute.accept().unwrap();
            let ClientMsg::Hello { version } = read_frame(&mut f).unwrap() else {
                panic!("Hello attendu");
            };
            vus.push(version);
            if version == 1 {
                write_frame(&mut f, &ServerMsg::Welcome { version: 1 }).unwrap();
                // Garde la connexion ouverte jusqu'à la fin du client.
                let _ = read_frame::<_, ClientMsg>(&mut f);
            } else {
                write_frame(
                    &mut f,
                    &ServerMsg::Error(format!(
                        "version du protocole incompatible : interface {version}, processus de fond 1"
                    )),
                )
                .unwrap();
            }
        }
        vus
    });
    let (c, rx) = pupitre::client::connect_or_spawn_with(&socket, None).unwrap();
    assert_eq!(c.version(), 1);
    attendre(&rx, |m| {
        matches!(m, ServerMsg::Welcome { version: 1 }).then_some(())
    });
    drop(c);
    assert_eq!(serveur.join().unwrap(), vec![6, 5, 4, 3, 2, 1]);
}

#[test]
fn shell_du_fond_voit_un_agent_isole() {
    let (d, socket) = dossier();
    let (c, rx) = connect_or_spawn_at(&socket).unwrap();
    c.send(ClientMsg::Open {
        argv: Some(vec![
            "/bin/sh".into(),
            "-c".into(),
            "printf 'VAL=%s\\n' \"$SSH_AUTH_SOCK\"; sleep 1".into(),
        ]),
        cwd: None,
        cols: 80,
        rows: 24,
    })
    .unwrap();
    let mut tout = Vec::new();
    let val = attendre(&rx, |m| match m {
        ServerMsg::Output { data, .. } => {
            tout.extend(data);
            let t = String::from_utf8_lossy(&tout).into_owned();
            let debut = t.find("VAL=")? + 4;
            let fin = t[debut..].find('\n')?;
            Some(t[debut..debut + fin].trim_end().to_string())
        }
        _ => None,
    });
    // Jamais l'agent réel : vide (pas de ssh-agent) ou propre à ce test.
    assert!(
        val.is_empty() || val.starts_with(d.path().to_str().unwrap()),
        "SSH_AUTH_SOCK inattendu : {val}"
    );
}

#[test]
fn accueil_lent_accepte() {
    // Un fond qui démarre lentement (recherche d'agent, machine chargée) répond au `Hello`
    // après plus de 2 s : l'interface patiente au lieu de le déclarer injoignable.
    use pupitre_proto::{read_frame, write_frame, VERSION};
    let d = tempfile::tempdir().unwrap();
    let socket = d.path().join("fond.sock");
    let ecoute = std::os::unix::net::UnixListener::bind(&socket).unwrap();
    let fond = std::thread::spawn(move || {
        let (mut flux, _) = ecoute.accept().unwrap();
        let hello: ClientMsg = read_frame(&mut flux).unwrap();
        assert!(matches!(hello, ClientMsg::Hello { .. }));
        std::thread::sleep(Duration::from_secs(3));
        write_frame(&mut flux, &ServerMsg::Welcome { version: VERSION }).unwrap();
        flux
    });
    let r = connect_or_spawn_at(&socket);
    assert!(r.is_ok(), "{:?}", r.err());
    drop(fond.join().unwrap());
}

/// Faux dossier de socket (mode 0700) et son écoute.
fn faux_socket() -> (
    tempfile::TempDir,
    std::path::PathBuf,
    std::os::unix::net::UnixListener,
) {
    use std::os::unix::fs::DirBuilderExt;
    let d = tempfile::tempdir().unwrap();
    let dossier = d.path().join("pupitre");
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&dossier)
        .unwrap();
    let socket = dossier.join("fond.sock");
    let ecoute = std::os::unix::net::UnixListener::bind(&socket).unwrap();
    (d, socket, ecoute)
}

/// Faux fond de la version 2 : refuse `Hello { 6 }` à `Hello { 3 }`, accepte `Hello { 2 }` puis rend le
/// premier message d'ouverture reçu.
#[test]
fn ouvrir_v3_ou_open_selon_le_fond() {
    use pupitre_proto::{read_frame, write_frame};
    let (_d, socket, ecoute) = faux_socket();
    let serveur = std::thread::spawn(move || {
        for refusee in [6, 5, 4, 3] {
            let (mut f, _) = ecoute.accept().unwrap();
            assert_eq!(
                read_frame::<_, ClientMsg>(&mut f).unwrap(),
                ClientMsg::Hello { version: refusee }
            );
            write_frame(&mut f, &ServerMsg::Error("version incompatible".into())).unwrap();
        }
        let (mut f, _) = ecoute.accept().unwrap();
        assert_eq!(
            read_frame::<_, ClientMsg>(&mut f).unwrap(),
            ClientMsg::Hello { version: 2 }
        );
        write_frame(&mut f, &ServerMsg::Welcome { version: 2 }).unwrap();
        read_frame::<_, ClientMsg>(&mut f).unwrap()
    });
    let (c, _rx) = pupitre::client::connect_or_spawn_with(&socket, None).unwrap();
    assert_eq!(c.version(), 2);
    c.ouvrir(
        Some(vec!["sh".into()]),
        None,
        80,
        24,
        vec![("A".into(), "1".into())],
    )
    .unwrap();
    // Version 2 : l'ancien `Open`, sans les variables.
    assert_eq!(
        serveur.join().unwrap(),
        ClientMsg::Open {
            argv: Some(vec!["sh".into()]),
            cwd: None,
            cols: 80,
            rows: 24,
        }
    );

    // Vrai fond (version 6) : `Ouvrir`, avec les variables.
    let (_d, socket) = dossier();
    let (c, rx) = connect_or_spawn_at(&socket).unwrap();
    assert_eq!(c.version(), 6);
    c.ouvrir(
        Some(vec![
            "/bin/sh".into(),
            "-c".into(),
            "printf 'VAL=%s\\n' \"$MA_VAR\"; sleep 1".into(),
        ]),
        None,
        80,
        24,
        vec![("MA_VAR".into(), "trois".into())],
    )
    .unwrap();
    let mut tout = Vec::new();
    attendre(&rx, |m| match m {
        ServerMsg::Output { data, .. } => {
            tout.extend(data);
            String::from_utf8_lossy(&tout)
                .contains("VAL=trois")
                .then_some(())
        }
        _ => None,
    });
}

/// Un fond qui ferme la connexion sans refuser explicitement ne fait pas rétrograder :
/// l'erreur est montrée, une seule connexion est tentée.
#[test]
fn pas_de_retrogradation_sur_connexion_fermee() {
    use pupitre_proto::read_frame;
    let (_d, socket, ecoute) = faux_socket();
    let serveur = std::thread::spawn(move || {
        let mut vus = Vec::new();
        // Ferme sans rien répondre, deux fois si le client réessayait.
        ecoute.set_nonblocking(false).unwrap();
        let (mut f, _) = ecoute.accept().unwrap();
        if let ClientMsg::Hello { version } = read_frame(&mut f).unwrap() {
            vus.push(version);
        }
        drop(f);
        ecoute.set_nonblocking(true).unwrap();
        std::thread::sleep(Duration::from_millis(500));
        if let Ok((mut f, _)) = ecoute.accept() {
            f.set_nonblocking(false).unwrap();
            if let Ok(ClientMsg::Hello { version }) = read_frame(&mut f) {
                vus.push(version);
            }
        }
        vus
    });
    let r = pupitre::client::connect_or_spawn_with(&socket, None);
    assert!(r.is_err(), "l'erreur doit être montrée");
    assert_eq!(serveur.join().unwrap(), vec![6]);

    // Une réponse de trame illisible ne fait pas rétrograder non plus.
    let (_d, socket, ecoute) = faux_socket();
    let serveur = std::thread::spawn(move || {
        use std::io::Write;
        let (mut f, _) = ecoute.accept().unwrap();
        let _ = read_frame::<_, ClientMsg>(&mut f);
        f.write_all(&[2, 0, 0, 0, 255, 255]).unwrap();
        drop(f);
        ecoute.set_nonblocking(true).unwrap();
        std::thread::sleep(Duration::from_millis(500));
        ecoute.accept().is_ok()
    });
    assert!(pupitre::client::connect_or_spawn_with(&socket, None).is_err());
    assert!(!serveur.join().unwrap(), "pas de seconde connexion");
}
