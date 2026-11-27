// SPDX-License-Identifier: GPL-3.0-or-later
//! Détection pure du mode d'une session : root local, cible `ssh` interactive.
//! La lecture de `/proc` est isolée derrière le trait `Processus` pour pouvoir tester sans processus réels.

use pupitre_proto::CibleSsh;

/// Processus d'élévation de privilèges (leur présence sans descendant root signale une élévation en attente).
pub const ELEVATEURS: &[&str] = &["sudo", "su", "doas", "run0", "pkexec"];

/// Assistants d'authentification à l'uid réel 0 pendant la vérification du mot de passe : ignorés.
/// Comparés à `comm`, tronqué par le noyau à 15 caractères.
pub const AIDES_AUTHENTIFICATION: &[&str] =
    &["unix_chkpwd", "unix_update", "polkit-agent-helper-1"];

/// Vue sur la table des processus.
pub trait Processus {
    fn enfants(&self, pid: i32) -> Vec<i32>;
    fn membres_du_groupe(&self, pgid: i32) -> Vec<i32>;
    fn uid_reel(&self, pid: i32) -> Option<u32>;
    fn comm(&self, pid: i32) -> Option<String>;
    fn cmdline(&self, pid: i32) -> Option<Vec<String>>;
}

/// Implémentation lisant `/proc`.
pub struct ProcReel;

/// Résultat de la détection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detection {
    pub root_local: bool,
    /// Pid du `ssh` interactif et son argv sans « ssh ».
    pub ssh: Option<(i32, Vec<String>)>,
    pub elevation_en_attente: bool,
    /// Un élévateur (sudo, su...) a été vu dans le parcours, même si le shell root est déjà
    /// lancé : il reste alors au premier plan, et un `ssh` ou un `exit` dedans ne change
    /// pas de groupe.
    pub elevateur_present: bool,
}

/// Nombre maximal de processus examinés par détection.
const MAX_PROCESSUS: usize = 64;

/// Longueur maximale de `comm` côté noyau.
const LONGUEUR_COMM: usize = 15;

fn prefixe_comm(nom: &str) -> String {
    nom.chars().take(LONGUEUR_COMM).collect()
}

fn est_aide_authentification(comm: &str) -> bool {
    AIDES_AUTHENTIFICATION
        .iter()
        .any(|n| prefixe_comm(n) == prefixe_comm(comm))
}

/// Parcourt (largeur d'abord, 64 processus au plus) les membres du groupe puis leurs descendants.
pub fn detecter(pgid: i32, p: &impl Processus) -> Detection {
    let mut file: std::collections::VecDeque<i32> = p.membres_du_groupe(pgid).into();
    let mut vus: Vec<i32> = Vec::new();
    let mut d = Detection {
        root_local: false,
        ssh: None,
        elevation_en_attente: false,
        elevateur_present: false,
    };
    let mut elevateur = false;
    while let Some(pid) = file.pop_front() {
        if vus.contains(&pid) {
            continue;
        }
        if vus.len() >= MAX_PROCESSUS {
            break;
        }
        vus.push(pid);
        let comm = p.comm(pid).unwrap_or_default();
        if est_aide_authentification(&comm) {
            continue;
        }
        if p.uid_reel(pid) == Some(0) {
            d.root_local = true;
        }
        if ELEVATEURS.contains(&comm.as_str()) {
            elevateur = true;
        }
        if d.ssh.is_none() && comm == "ssh" {
            if let Some(argv) = p.cmdline(pid) {
                let args: Vec<String> = argv.into_iter().skip(1).collect();
                if alias_interactif(&args).is_some() {
                    d.ssh = Some((pid, args));
                }
            }
        }
        file.extend(p.enfants(pid));
    }
    d.elevateur_present = elevateur;
    d.elevation_en_attente = elevateur && !d.root_local;
    d
}

/// Options de `ssh` qui prennent une valeur.
const OPTIONS_A_VALEUR: &str = "BbcDEeFIiJLlmOoPpQRSWw";
/// Options qui excluent une session interactive.
const OPTIONS_NON_INTERACTIVES: &str = "NfWOGVQ";

/// Hôte visé par une ligne `ssh` interactive (argv sans `ssh`), sinon `None`.
pub fn alias_interactif(argv: &[String]) -> Option<String> {
    let mut i = 0;
    let mut hote: Option<&String> = None;
    while i < argv.len() {
        let a = &argv[i];
        i += 1;
        if hote.is_some() {
            return None; // commande distante
        }
        if a == "--" {
            hote = argv.get(i);
            i += 1;
            continue;
        }
        if let Some(opts) = a.strip_prefix('-').filter(|o| !o.is_empty()) {
            for (k, c) in opts.char_indices() {
                if OPTIONS_NON_INTERACTIVES.contains(c) {
                    return None;
                }
                if OPTIONS_A_VALEUR.contains(c) {
                    if k + c.len_utf8() >= opts.len() {
                        i += 1; // la valeur est l'argument suivant
                    }
                    break;
                }
            }
        } else {
            hote = Some(a);
        }
    }
    hote.cloned()
}

/// Lit `user` et `hostname` dans la sortie de `ssh -G`.
pub fn cible_depuis_ssh_g(sortie: &str, alias: &str) -> Option<CibleSsh> {
    let mut utilisateur = None;
    let mut hote = None;
    for ligne in sortie.lines() {
        let mut mots = ligne.splitn(2, ' ');
        match (mots.next(), mots.next()) {
            (Some("user"), Some(v)) if utilisateur.is_none() => {
                utilisateur = Some(v.trim().to_string())
            }
            (Some("hostname"), Some(v)) if hote.is_none() => hote = Some(v.trim().to_string()),
            _ => {}
        }
    }
    Some(CibleSsh {
        alias: alias.to_string(),
        utilisateur: utilisateur.filter(|u| !u.is_empty())?,
        hote: hote.filter(|h| !h.is_empty())?,
    })
}

/// Cible de secours lue sur la ligne de commande, quand `ssh -G` n'est pas disponible.
pub fn cible_depuis_ligne(argv: &[String], alias: &str, utilisateur_local: &str) -> CibleSsh {
    let mut option_l: Option<String> = None;
    let mut option_user: Option<String> = None;
    let mut i = 0;
    while i < argv.len() {
        let a = argv[i].as_str();
        i += 1;
        if a == "--" {
            break;
        }
        if a == "-l" {
            option_l = argv.get(i).cloned();
        } else if let Some(v) = a.strip_prefix("-l").filter(|v| !v.is_empty()) {
            option_l = Some(v.to_string());
        } else if a == "-o" || a.starts_with("-o") {
            let valeur = if a == "-o" {
                argv.get(i).map(String::as_str)
            } else {
                a.strip_prefix("-o")
            };
            if let Some(u) = valeur.and_then(|v| v.strip_prefix("User=")) {
                option_user = Some(u.to_string());
            }
        }
        if a.strip_prefix('-')
            .is_some_and(|c| c.len() == 1 && OPTIONS_A_VALEUR.contains(c))
        {
            i += 1;
        }
    }
    let (user_alias, hote) = match alias.rsplit_once('@') {
        Some((u, h)) => (Some(u.to_string()), h.to_string()),
        None => (None, alias.to_string()),
    };
    CibleSsh {
        alias: alias.to_string(),
        utilisateur: user_alias
            .or(option_l)
            .or(option_user)
            .unwrap_or_else(|| utilisateur_local.to_string()),
        hote,
    }
}

fn lire_entiers(chemin: &str) -> Vec<i32> {
    std::fs::read_to_string(chemin)
        .map(|s| {
            s.split_whitespace()
                .filter_map(|n| n.parse().ok())
                .collect()
        })
        .unwrap_or_default()
}

impl Processus for ProcReel {
    fn enfants(&self, pid: i32) -> Vec<i32> {
        let Ok(taches) = std::fs::read_dir(format!("/proc/{pid}/task")) else {
            return Vec::new();
        };
        taches
            .flatten()
            .flat_map(|t| lire_entiers(&format!("{}/children", t.path().display())))
            .collect()
    }

    fn membres_du_groupe(&self, pgid: i32) -> Vec<i32> {
        // Chemin peu coûteux : le chef du groupe (pid == pgid, cas d'un travail lancé par un
        // shell) existe encore ; ses descendants sont parcourus par `detecter`.
        if std::path::Path::new(&format!("/proc/{pgid}")).exists() {
            return vec![pgid];
        }
        // Repli : le chef est parti, on cherche les membres dans toute la table.
        let Ok(proc) = std::fs::read_dir("/proc") else {
            return Vec::new();
        };
        proc.flatten()
            .filter_map(|e| e.file_name().to_str()?.parse::<i32>().ok())
            .filter(|&pid| {
                // Champ 5 de `stat`, après la parenthèse fermante de `comm` (qui peut contenir des espaces).
                std::fs::read_to_string(format!("/proc/{pid}/stat"))
                    .ok()
                    .and_then(|s| {
                        let reste = s.get(s.rfind(')')? + 1..)?;
                        reste.split_whitespace().nth(2)?.parse::<i32>().ok()
                    })
                    == Some(pgid)
            })
            .collect()
    }

    fn uid_reel(&self, pid: i32) -> Option<u32> {
        #[cfg(debug_assertions)]
        {
            if let Ok(cible) = std::env::var("PUPITRE_FOND_ROOT_COMM") {
                if !cible.is_empty() && self.comm(pid).as_deref() == Some(cible.as_str()) {
                    return Some(0);
                }
            }
        }
        let statut = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
        let ligne = statut.lines().find(|l| l.starts_with("Uid:"))?;
        ligne.split_whitespace().nth(1)?.parse().ok()
    }

    fn comm(&self, pid: i32) -> Option<String> {
        let c = std::fs::read_to_string(format!("/proc/{pid}/comm")).ok()?;
        Some(c.trim_end_matches('\n').to_string())
    }

    fn cmdline(&self, pid: i32) -> Option<Vec<String>> {
        let brut = std::fs::read(format!("/proc/{pid}/cmdline")).ok()?;
        Some(
            brut.split(|&b| b == 0)
                .filter(|m| !m.is_empty())
                .map(|m| String::from_utf8_lossy(m).into_owned())
                .collect(),
        )
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[derive(Default)]
    struct Faux {
        // pid -> (pgid, parent, uid, comm, argv)
        t: HashMap<i32, (i32, i32, u32, String, Vec<String>)>,
    }
    impl Faux {
        fn ajoute(
            &mut self,
            pid: i32,
            pgid: i32,
            parent: i32,
            uid: u32,
            comm: &str,
            argv: &[&str],
        ) {
            self.t.insert(
                pid,
                (
                    pgid,
                    parent,
                    uid,
                    comm.into(),
                    argv.iter().map(|s| s.to_string()).collect(),
                ),
            );
        }
    }
    impl Processus for Faux {
        fn enfants(&self, pid: i32) -> Vec<i32> {
            let mut v: Vec<i32> = self
                .t
                .iter()
                .filter(|(_, e)| e.1 == pid)
                .map(|(k, _)| *k)
                .collect();
            v.sort();
            v
        }
        fn membres_du_groupe(&self, pgid: i32) -> Vec<i32> {
            let mut v: Vec<i32> = self
                .t
                .iter()
                .filter(|(_, e)| e.0 == pgid)
                .map(|(k, _)| *k)
                .collect();
            v.sort();
            v
        }
        fn uid_reel(&self, pid: i32) -> Option<u32> {
            self.t.get(&pid).map(|e| e.2)
        }
        fn comm(&self, pid: i32) -> Option<String> {
            self.t.get(&pid).map(|e| e.3.clone())
        }
        fn cmdline(&self, pid: i32) -> Option<Vec<String>> {
            self.t.get(&pid).map(|e| e.4.clone())
        }
    }

    fn v(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn shell_seul_ni_root_ni_ssh() {
        let mut f = Faux::default();
        f.ajoute(10, 10, 1, 1000, "bash", &["bash"]);
        let d = detecter(10, &f);
        assert!(!d.root_local && d.ssh.is_none() && !d.elevation_en_attente);
    }

    #[test]
    fn sudo_en_attente_pas_root() {
        let mut f = Faux::default();
        f.ajoute(10, 10, 1, 1000, "bash", &["bash"]);
        f.ajoute(11, 11, 10, 1000, "sudo", &["sudo", "-i"]);
        let d = detecter(11, &f);
        assert!(!d.root_local);
        assert!(d.elevation_en_attente);
    }

    #[test]
    fn elevateur_present_meme_une_fois_root() {
        let mut f = Faux::default();
        f.ajoute(11, 11, 10, 1000, "sudo", &["sudo", "-i"]);
        f.ajoute(12, 11, 11, 0, "bash", &["bash"]);
        let d = detecter(11, &f);
        assert!(d.root_local && d.elevateur_present);
        // Un shell root lancé directement : pas d'élévateur, pas de contrôle périodique.
        let mut g = Faux::default();
        g.ajoute(20, 20, 1, 0, "bash", &["bash"]);
        let d = detecter(20, &g);
        assert!(d.root_local && !d.elevateur_present);
    }

    #[test]
    fn sudo_authentifie_root() {
        let mut f = Faux::default();
        f.ajoute(11, 11, 10, 1000, "sudo", &["sudo", "-i"]);
        f.ajoute(12, 11, 11, 0, "bash", &["bash"]);
        let d = detecter(11, &f);
        assert!(d.root_local);
        assert!(!d.elevation_en_attente);
    }

    #[test]
    fn pkexec_meme_pid_uid0() {
        let mut f = Faux::default();
        f.ajoute(11, 11, 10, 0, "pkexec", &["pkexec", "bash"]);
        let d = detecter(11, &f);
        assert!(d.root_local);
        assert!(!d.elevation_en_attente);
    }

    #[test]
    fn unix_chkpwd_ignore() {
        let mut f = Faux::default();
        f.ajoute(11, 11, 10, 1000, "sudo", &["sudo", "-i"]);
        f.ajoute(12, 11, 11, 0, "unix_chkpwd", &["unix_chkpwd"]);
        let d = detecter(11, &f);
        assert!(!d.root_local);
        assert!(d.elevation_en_attente);
    }

    #[test]
    fn assistant_polkit_tronque_ignore() {
        let mut f = Faux::default();
        f.ajoute(11, 11, 10, 1000, "run0", &["run0", "sleep", "4"]);
        f.ajoute(12, 11, 11, 0, "polkit-agent-he", &["polkit-agent-helper-1"]);
        let d = detecter(11, &f);
        assert!(!d.root_local);
        assert!(d.elevation_en_attente);
    }

    #[test]
    fn ssh_descendant_de_sudo() {
        let mut f = Faux::default();
        f.ajoute(11, 11, 10, 1000, "sudo", &["sudo", "-i"]);
        f.ajoute(12, 11, 11, 0, "bash", &["bash"]);
        f.ajoute(13, 13, 12, 0, "ssh", &["ssh", "serveur"]);
        let d = detecter(11, &f);
        assert!(d.root_local);
        assert_eq!(d.ssh, Some((13, v(&["serveur"]))));
    }

    #[test]
    fn ssh_avec_commande_distante_ignore() {
        let mut f = Faux::default();
        f.ajoute(10, 10, 1, 1000, "bash", &["bash"]);
        f.ajoute(13, 10, 10, 1000, "ssh", &["ssh", "serveur", "ls"]);
        assert!(detecter(10, &f).ssh.is_none());
    }

    #[test]
    fn connexion_interactive() {
        let a = |x: &[&str]| alias_interactif(&v(x));
        assert_eq!(a(&["serveur"]), Some("serveur".into()));
        assert_eq!(a(&["-p", "2200", "-l", "u", "--", "h"]), Some("h".into()));
        assert_eq!(a(&["-o", "User=x", "h"]), Some("h".into()));
        assert_eq!(a(&["-p2200", "h"]), Some("h".into()));
        assert_eq!(a(&["-tt", "h"]), Some("h".into()));
        assert_eq!(a(&["-lbob", "h"]), Some("h".into()));
        assert_eq!(a(&["é"]), Some("é".into()));
        let _ = a(&["-é"]);
        let _ = a(&["-é", "h"]);
    }

    #[test]
    fn connexion_non_interactive() {
        let a = |x: &[&str]| alias_interactif(&v(x));
        assert_eq!(a(&["serveur", "ls"]), None);
        assert_eq!(a(&["-N", "h"]), None);
        assert_eq!(a(&["-f", "h"]), None);
        assert_eq!(a(&["-W", "x:1", "h"]), None);
        assert_eq!(a(&["-G", "h"]), None);
        assert_eq!(a(&["-V"]), None);
        assert_eq!(a(&["-O", "check", "h"]), None);
        assert_eq!(a(&["-Q", "cipher"]), None);
        assert_eq!(a(&["git@github.com", "git-receive-pack 'x'"]), None);
        assert_eq!(a(&[]), None);
        assert_eq!(a(&["--"]), None);
    }

    #[test]
    fn ssh_g_lu() {
        let s = "port 22\nuser deploy\nhostname 10.0.0.5\nidentityfile x\n";
        assert_eq!(
            cible_depuis_ssh_g(s, "serveur-web"),
            Some(CibleSsh {
                alias: "serveur-web".into(),
                utilisateur: "deploy".into(),
                hote: "10.0.0.5".into()
            })
        );
        assert_eq!(cible_depuis_ssh_g("port 22\n", "x"), None);
    }

    #[test]
    fn ligne_de_secours() {
        let c = cible_depuis_ligne(&v(&["deploy@serveur-web"]), "deploy@serveur-web", "moi");
        assert_eq!(
            (c.utilisateur.as_str(), c.hote.as_str()),
            ("deploy", "serveur-web")
        );
        let c = cible_depuis_ligne(&v(&["-l", "bob", "h"]), "h", "moi");
        assert_eq!((c.utilisateur.as_str(), c.hote.as_str()), ("bob", "h"));
        let c = cible_depuis_ligne(&v(&["é", "-é"]), "é", "moi");
        assert_eq!(c.hote, "é");
        let c = cible_depuis_ligne(&v(&["h"]), "h", "moi");
        assert_eq!(c.utilisateur, "moi");
    }
}
