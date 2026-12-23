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
        // Un élévateur ne compte jamais comme root : sudo passe lui-même à l'uid réel 0 par
        // moments (avant même le mot de passe), et son enfant garde son nom jusqu'à l'exec.
        // Seul ce qu'il lance (shell, éditeur...) fait le root.
        if ELEVATEURS.contains(&comm.as_str()) {
            elevateur = true;
        } else if p.uid_reel(pid) == Some(0) {
            d.root_local = true;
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

/// Interpréteurs dont `comm` cache le programme : le nom vient du script passé en argument.
fn est_interpreteur(comm: &str) -> bool {
    matches!(
        comm,
        "node" | "nodejs" | "bun" | "deno" | "python" | "python3" | "sh" | "bash" | "dash"
    ) || comm
        .strip_prefix("python3.")
        .is_some_and(|v| !v.is_empty() && v.bytes().all(|c| c.is_ascii_digit()))
}

/// Nom du programme au premier plan : `comm` du meneur du groupe `pgid`. Un interpréteur
/// (`node`, `python3`, `sh`...) donne le nom de son script (`#!/usr/bin/env node` fait que
/// `comm` est `node`) ; `node` dont le script est dans `/qwen-code/` donne « qwen ».
/// Sans script, `comm` tel quel. `None` si le processus a disparu.
pub fn programme(pgid: i32, p: &impl Processus) -> Option<String> {
    let comm = p.comm(pgid)?;
    if !est_interpreteur(&comm) {
        return Some(comm);
    }
    let argv = p.cmdline(pgid).unwrap_or_default();
    let script = argv.iter().skip(1).find(|a| !a.starts_with('-'));
    if comm == "node" && script.is_some_and(|a| a.contains("/qwen-code/")) {
        return Some("qwen".into());
    }
    let nom = script
        .and_then(|a| a.rsplit('/').next())
        .map(|f| {
            [".js", ".mjs", ".cjs", ".ts", ".py"]
                .iter()
                .find_map(|e| f.strip_suffix(e))
                .unwrap_or(f)
        })
        .filter(|f| !f.is_empty());
    Some(nom.map_or(comm, str::to_string))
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

/// Options de `ssh` qui écrivent un journal dès le démarrage, avant que `-G` ne fasse
/// renoncer à la connexion : `-v` (débogage), `-y` (syslog), `-E fichier` (journal).
const OPTIONS_JOURNAL: &str = "vy";

/// Arguments du `ssh -G` lancé par le fond, tirés de l'argv (sans `ssh`) du `ssh` de
/// l'utilisateur : `-v`, `-y` et `-E fichier` retirés, `-q` ajouté. Sinon, le `-E ~/ssh.log`
/// de l'utilisateur recevrait aussi les lignes de ce second `ssh` (un fichier de
/// l'utilisateur modifié sans son action). Le serveur et ce qui suit `--` sont recopiés.
pub fn argv_pour_ssh_g(argv: &[String]) -> Vec<String> {
    let mut sortie = vec!["-q".to_string()];
    let mut i = 0;
    while i < argv.len() {
        let a = &argv[i];
        i += 1;
        let Some(opts) = a.strip_prefix('-').filter(|o| !o.is_empty() && *o != "-") else {
            // `--` ou serveur : le reste est recopié tel quel.
            sortie.extend(argv[i - 1..].iter().cloned());
            break;
        };
        let mut garde = String::new();
        let mut valeur_suivante = false;
        let mut sauter_valeur = false;
        for (k, c) in opts.char_indices() {
            if c == 'E' {
                // Valeur collée (reste du groupe) ou argument suivant : retirée.
                sauter_valeur = k + c.len_utf8() >= opts.len();
                break;
            }
            if OPTIONS_A_VALEUR.contains(c) {
                // La valeur (reste du groupe ou argument suivant) n'est pas lue.
                garde.push_str(&opts[k..]);
                valeur_suivante = k + c.len_utf8() >= opts.len();
                break;
            }
            if !OPTIONS_JOURNAL.contains(c) {
                garde.push(c);
            }
        }
        if !garde.is_empty() {
            sortie.push(format!("-{garde}"));
        }
        if valeur_suivante {
            if let Some(v) = argv.get(i) {
                sortie.push(v.clone());
            }
            i += 1;
        } else if sauter_valeur {
            i += 1;
        }
    }
    sortie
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

/// Cible d'un `ssh` interactif. `ssh -G` (lancé par `ssh_g`, sous l'uid du fond) ne résout
/// la cible comme ce `ssh` que s'il tourne sous ce même uid : sinon (`sudo -i` puis
/// `ssh srv`, `sudo -u deploy ssh srv`), il lirait la configuration et le compte du mauvais
/// utilisateur ; seule la ligne de commande est alors lue, avec le compte de l'uid du `ssh`.
pub fn resoudre_cible(
    argv: &[String],
    alias: &str,
    uid_ssh: Option<u32>,
    uid_fond: u32,
    nom_de: impl Fn(u32) -> String,
    ssh_g: impl FnOnce() -> Option<String>,
) -> CibleSsh {
    if let Some(u) = uid_ssh.filter(|&u| u != uid_fond) {
        return cible_depuis_ligne(argv, alias, &nom_de(u));
    }
    ssh_g()
        .and_then(|sortie| cible_depuis_ssh_g(&sortie, alias))
        .unwrap_or_else(|| cible_depuis_ligne(argv, alias, &nom_de(uid_fond)))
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

/// Parent et groupe d'un processus (champs 4 et 5 de `stat`, après la parenthèse fermante de
/// `comm`, qui peut contenir des espaces).
fn ppid_et_pgid(pid: i32) -> Option<(i32, i32)> {
    let s = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let reste = s.get(s.rfind(')')? + 1..)?;
    let mut champs = reste.split_whitespace().skip(1);
    let ppid = champs.next()?.parse().ok()?;
    let pgid = champs.next()?.parse().ok()?;
    Some((ppid, pgid))
}

/// Membres du groupe `pgid` parmi les enfants de `ppid` (le parent du chef), le chef
/// toujours compris. `None` quand le raccourci n'est pas sûr (parent absent ou init, trop
/// de frères) : il faut alors balayer toute la table.
fn membres_depuis(
    pgid: i32,
    ppid: i32,
    enfants_de_ppid: &[i32],
    pgid_de: impl Fn(i32) -> Option<i32>,
) -> Option<Vec<i32>> {
    if ppid <= 1 || enfants_de_ppid.len() > MAX_PROCESSUS {
        return None;
    }
    let mut v = vec![pgid];
    v.extend(
        enfants_de_ppid
            .iter()
            .copied()
            .filter(|&p| p != pgid && pgid_de(p) == Some(pgid)),
    );
    Some(v)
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
        // Chemin peu coûteux : les frères du chef (étages d'un tube) sont les enfants de son
        // parent ; leurs descendants sont parcourus par `detecter`. Un chef zombie donne
        // encore son parent.
        if let Some((ppid, _)) = ppid_et_pgid(pgid) {
            let freres = self.enfants(ppid);
            if let Some(v) = membres_depuis(pgid, ppid, &freres, |p| ppid_et_pgid(p).map(|x| x.1)) {
                return v;
            }
        }
        // Repli : balayage de toute la table.
        let Ok(proc) = std::fs::read_dir("/proc") else {
            return Vec::new();
        };
        proc.flatten()
            .filter_map(|e| e.file_name().to_str()?.parse::<i32>().ok())
            .filter(|&pid| ppid_et_pgid(pid).map(|x| x.1) == Some(pgid))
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

    #[test]
    fn programme_au_premier_plan() {
        let mut p = Faux::default();
        p.ajoute(10, 10, 1, 1000, "claude", &["claude"]);
        p.ajoute(
            11,
            11,
            1,
            1000,
            "node",
            &[
                "/x/qwen-code/node/bin/node",
                "/x/qwen-code/lib/cli-entry.js",
            ],
        );
        p.ajoute(12, 12, 1, 1000, "node", &["node", "/x/serveur.js"]);
        p.ajoute(
            13,
            13,
            1,
            1000,
            "node",
            &["node", "build.js", "/h/src/qwen-code/"],
        );
        assert_eq!(programme(10, &p), Some("claude".into()));
        assert_eq!(programme(11, &p), Some("qwen".into()));
        assert_eq!(programme(12, &p), Some("serveur".into()));
        assert_eq!(programme(13, &p), Some("build".into()));
        assert_eq!(programme(99, &p), None);
        let cas: [(&str, &[&str], &str); 5] = [
            (
                "node",
                &["node", "/usr/local/bin/codex", "--model", "x"],
                "codex",
            ),
            ("node", &["node", "/home/u/.pi/node_modules/.bin/pi"], "pi"),
            ("python3", &["python3", "-u", "/x/outil.py"], "outil"),
            ("bash", &["-bash"], "bash"),
            ("python3", &["python3"], "python3"),
        ];
        for (i, (comm, argv, attendu)) in cas.iter().enumerate() {
            let pid = 20 + i as i32;
            p.ajoute(pid, pid, 1, 1000, comm, argv);
            assert_eq!(programme(pid, &p).as_deref(), Some(*attendu), "{argv:?}");
        }
    }

    fn v(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn membres_depuis_garde_les_freres_du_tube() {
        let pgid_de = |p: i32| match p {
            20..=22 => Some(20),
            _ => Some(5),
        };
        // 20 chef, 21 frère du même groupe, 22 idem, 30 d'un autre groupe.
        let v = membres_depuis(20, 10, &[20, 21, 22, 30], pgid_de).unwrap();
        assert_eq!(v, vec![20, 21, 22]);
        // Chef déjà parti de la liste des enfants : il est quand même compris.
        assert_eq!(
            membres_depuis(20, 10, &[21], pgid_de).unwrap(),
            vec![20, 21]
        );
        // Parent init ou absent, ou trop de frères : repli.
        assert_eq!(membres_depuis(20, 1, &[21], pgid_de), None);
        assert_eq!(membres_depuis(20, 0, &[21], pgid_de), None);
        let beaucoup: Vec<i32> = (100..100 + MAX_PROCESSUS as i32 + 1).collect();
        assert_eq!(membres_depuis(20, 10, &beaucoup, pgid_de), None);
    }

    #[test]
    fn proc_reel_voit_les_etages_d_un_tube() {
        use std::os::unix::process::CommandExt;
        // Deux frères dans un même groupe, dont le chef est l'un d'eux (comme un tube lancé
        // par un shell) : aucun n'est descendant de l'autre.
        let mut a = std::process::Command::new("sleep")
            .arg("5")
            .process_group(0)
            .spawn()
            .unwrap();
        let pgid = i32::try_from(a.id()).unwrap();
        let mut b = std::process::Command::new("sleep")
            .arg("5")
            .process_group(pgid)
            .spawn()
            .unwrap();
        let pid_b = i32::try_from(b.id()).unwrap();
        let membres = ProcReel.membres_du_groupe(pgid);
        let _ = a.kill();
        let _ = b.kill();
        let _ = a.wait();
        let _ = b.wait();
        assert!(
            membres.contains(&pgid) && membres.contains(&pid_b),
            "{membres:?}"
        );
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
        // Avant l'exec de la commande, pkexec garde son nom : pas encore root.
        let mut f = Faux::default();
        f.ajoute(11, 11, 10, 0, "pkexec", &["pkexec", "bash"]);
        let d = detecter(11, &f);
        assert!(!d.root_local);
        assert!(d.elevation_en_attente);
        // Après l'exec (même pid), le processus porte le nom de la commande : root.
        let mut g = Faux::default();
        g.ajoute(11, 11, 10, 0, "bash", &["bash"]);
        assert!(detecter(11, &g).root_local);
    }

    /// Mesuré le 2026-12-03 sur la machine du porteur (sudo de Debian 13) : `sudo` lui-même
    /// passe à l'uid réel 0 pendant 25 à 200 ms (`sudo -k`, début de `sudo -i`, avant même
    /// le mot de passe) ; l'enfant qu'il crée avant l'exec garde aussi le nom « sudo ».
    #[test]
    fn elevateur_a_uid_reel_0_pas_root() {
        for nom in ["sudo", "su", "doas", "run0", "pkexec"] {
            let mut f = Faux::default();
            f.ajoute(11, 11, 10, 0, nom, &[nom, "-k"]);
            let d = detecter(11, &f);
            assert!(!d.root_local, "{nom}");
            assert!(d.elevation_en_attente, "{nom}");
        }
        // Moniteur de sudo (use_pty) et enfant avant exec, tous deux nommés sudo, uid réel 0.
        let mut f = Faux::default();
        f.ajoute(11, 11, 10, 0, "sudo", &["sudo", "-i"]);
        f.ajoute(12, 12, 11, 0, "sudo", &["sudo", "-i"]);
        f.ajoute(13, 13, 12, 0, "sudo", &["sudo", "-i"]);
        assert!(!detecter(11, &f).root_local);
        // Le shell root lancé ensuite : root.
        f.ajoute(13, 13, 12, 0, "bash", &["bash"]);
        assert!(detecter(11, &f).root_local);
    }

    #[test]
    fn sudo_su_root_par_le_shell() {
        // `sudo su` : sudo et su ignorés, le shell lancé par su fait le root.
        let mut f = Faux::default();
        f.ajoute(11, 11, 10, 0, "sudo", &["sudo", "su"]);
        f.ajoute(12, 12, 11, 0, "su", &["su"]);
        assert!(!detecter(11, &f).root_local);
        f.ajoute(13, 13, 12, 0, "bash", &["bash"]);
        assert!(detecter(11, &f).root_local);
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
    fn argv_de_ssh_g_sans_journal() {
        let g = |x: &[&str]| argv_pour_ssh_g(&v(x));
        // Rien à retirer : inchangé, `-q` en tête.
        assert_eq!(g(&["srv"]), v(&["-q", "srv"]));
        assert_eq!(
            g(&["-p", "2222", "-l", "bob", "srv"]),
            v(&["-q", "-p", "2222", "-l", "bob", "srv"])
        );
        // `-v` (répété), `-y`, `-E fichier` retirés, séparés ou collés.
        assert_eq!(g(&["-v", "-E", "~/ssh.log", "srv"]), v(&["-q", "srv"]));
        assert_eq!(g(&["-vvv", "-y", "-E~/ssh.log", "srv"]), v(&["-q", "srv"]));
        // Dans un groupe : seules ces lettres partent ; `-E` termine le groupe.
        assert_eq!(g(&["-vAE", "j.log", "srv"]), v(&["-q", "-A", "srv"]));
        assert_eq!(g(&["-4vC", "srv"]), v(&["-q", "-4C", "srv"]));
        // La valeur d'une autre option n'est jamais lue comme des options.
        assert_eq!(g(&["-l", "-v", "srv"]), v(&["-q", "-l", "-v", "srv"]));
        assert_eq!(g(&["-ovE", "srv"]), v(&["-q", "-ovE", "srv"]));
        assert_eq!(
            g(&["-F", "conf-vy", "srv"]),
            v(&["-q", "-F", "conf-vy", "srv"])
        );
        // Le serveur et ce qui suit `--` restent tels quels.
        assert_eq!(g(&["--", "-v"]), v(&["-q", "--", "-v"]));
        assert_eq!(g(&["-v", "--", "srv"]), v(&["-q", "--", "srv"]));
        // `-E` sans valeur (fin de ligne) : retiré sans panique.
        assert_eq!(g(&["srv", "-E"]), v(&["-q", "srv", "-E"]));
        assert_eq!(g(&["-E"]), v(&["-q"]));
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
    fn cible_sous_un_autre_uid() {
        let nom = |u: u32| match u {
            0 => "root".to_string(),
            1000 => "moi".to_string(),
            _ => "deploy".to_string(),
        };
        let g = || Some("user moi\nhostname 10.0.0.5\n".to_string());
        // Même uid que le fond : `ssh -G` fait foi.
        let c = resoudre_cible(&v(&["srv"]), "srv", Some(1000), 1000, nom, g);
        assert_eq!(
            (c.utilisateur.as_str(), c.hote.as_str()),
            ("moi", "10.0.0.5")
        );
        // `sudo -i` puis `ssh srv` : `ssh -G` n'est pas lancé, le compte est root.
        let jamais = || -> Option<String> { panic!("ssh -G lancé sous le mauvais compte") };
        let c = resoudre_cible(&v(&["srv"]), "srv", Some(0), 1000, nom, jamais);
        assert_eq!((c.utilisateur.as_str(), c.hote.as_str()), ("root", "srv"));
        // `sudo -u deploy ssh srv` ; une option `-l` garde la priorité.
        let c = resoudre_cible(&v(&["srv"]), "srv", Some(1001), 1000, nom, jamais);
        assert_eq!(c.utilisateur, "deploy");
        let c = resoudre_cible(&v(&["-l", "bob", "srv"]), "srv", Some(0), 1000, nom, jamais);
        assert_eq!(c.utilisateur, "bob");
        // `ssh -G` en échec : ligne de commande, avec le compte du fond.
        let c = resoudre_cible(&v(&["srv"]), "srv", Some(1000), 1000, nom, || None);
        assert_eq!((c.utilisateur.as_str(), c.hote.as_str()), ("moi", "srv"));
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
