# Indication de mode par onglet — plan de construction

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal :** chaque onglet montre et fait entendre s'il est en SSH (et vers qui), ADMIN ou ROOT, sans jamais compter sur la couleur seule.

**Architecture :** le fond calcule, dans sa boucle de 250 ms déjà existante, l'uid réel du groupe au premier plan (et de ses descendants) et la cible d'une connexion `ssh` interactive ; il l'envoie par un message de protocole v5 `Mode`. La fenêtre combine ce message avec le root distant (titre, invite), la liste `admins`, et applique la présentation (étiquette, couleur, cadre rayé, titre de fenêtre, Orca).

**Tech Stack :** Rust, GTK 4.18, VTE 0.80 (vte4), toml, Fluent.

**Spec :** `docs/conception/2026-11-27-indication-mode-onglet.md` (approuvée le 2026-11-27, commit 4ee47cc). L'exécutant lit les deux.

## Global Constraints

- Tout ce qui figure dans les Global Constraints de `docs/plans/2026-11-12-pupitre-etape-4.md` reste valable : X11 et Wayland, GTK ≥ 4.18, VTE ≥ 0.80, SPDX `GPL-3.0-or-later`, pas de `unwrap`/`expect`/`panic!` hors tests, aucun texte affiché en dur (tout dans `crates/i18n/langues/fr/pupitre.ftl`), aide `assets/aide/fr.md` à jour, `suivi-tokens.md` à jour.
- Compiler avec `PATH=$HOME/.cargo/bin:$PATH`. Vérifs : `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `scripts/test-x11.sh`, `scripts/test-wayland.sh` (long : en arrière-plan), `scripts/test-orca.sh`.
- **Protocole v5** : variante `Mode` ajoutée **en fin d'enum**, jamais envoyée à un client v1 à v4 (`adapter_pour`).
- **Jamais la couleur seule** (WCAG 1.4.1, RGAA 3.1) ; la **couleur de l'onglet est toujours présente** [porteur].
- Seuils : texte sur couleur ≥ max(4,5 ; `theme.minimum`) ; onglet sur barre ≥ 3:1 ; rayures entre elles ≥ 3:1.
- Pupitre n'écrit **jamais** rien dans une session ; `ssh -G` est le seul programme lancé (pas de connexion réseau).
- Aucune marque ROOT pendant que `sudo`/`su` demande le mot de passe.
- Aucune nouvelle minuterie au repos ; relecture de `/proc` seulement au changement de groupe au premier plan ou tant qu'un programme d'élévation attend.
- Ne rien pousser sans demande du porteur. Commits avec la ligne `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Review Focus

1. **`sudo -i` puis `exit`** : ROOT doit apparaître après le mot de passe et disparaître à la sortie, en moins d'une seconde, dans les deux sens (Task 3, test `serveur_mode_root_aller_retour`).
2. **Onglet détaché ou fenêtre reprise après plantage** : le mode doit suivre l'onglet (nouvelle fenêtre) et être rétabli en silence à la reprise (Tasks 3 et 7 : `attache_renvoie_le_mode`, `mode_suit_l_onglet_detache`).
3. **Changement de thème à chaud** (Réglages ▸ thème clair) : couleurs recalculées, seuils toujours tenus (Task 6 : `couleurs_recalculees_au_changement_de_theme`).
4. **`git push`, `scp`, `ssh hôte ls`** : l'onglet ne doit pas clignoter en SSH ni rien annoncer (Task 2 : `connexion_interactive_*`).
5. **Invite distante qui finit par `#` dans un commentaire ou une sortie** (`echo '#'`) : faux positif accepté par la spec mais seulement quand la sortie est calmée et à l'écran principal ; vim sur le serveur ne doit pas déclencher (Task 5 : `root_distant_ignore_ecran_alterne`).

---

### Task 1 : Mesurer la règle « uid réel » (porte d'entrée)

Aucune ligne de code avant ce résultat (spec §4.1).

**Files :** Create: `docs/verifications/mode-uid-reel.md`

- [ ] **Step 1 : Écrire le script de mesure** `scripts/mesurer-uid-mode.sh <pid-du-shell>` : toutes les 200 ms, affiche le groupe au premier plan du terminal du shell (`ps -o tpgid= -p <pid>`), puis pour ce groupe et tous ses descendants : pid, `comm`, ligne `Uid:` de `/proc/<pid>/status` (réel, effectif). Lecture seule, aucun signal.
- [ ] **Step 2 : Faire la mesure chez le porteur** (lui seul a le mot de passe) : il ouvre un onglet Pupitre, donne `echo $$`, lance successivement `sudo -i` (attendre à l'invite du mot de passe 5 s, puis le taper), `exit`, `su -` (idem), `exit`, `sudo vim /tmp/x` puis `:q`, `sudo -s`, `exit`, `pkexec true` si présent. Le script tourne dans un autre terminal.
- [ ] **Step 3 : Consigner** dans `docs/verifications/mode-uid-reel.md` le tableau observé (programme, phase « mot de passe » / « authentifié », uid réel/effectif de chaque processus). **Attendu** : uid réel ≠ 0 pendant le mot de passe, un processus d'uid réel 0 ensuite. Si l'attendu est faux, corriger la spec §4.1 et ce plan (Task 2) avant de continuer, et le signaler au porteur.
- [ ] **Step 4 : Commit** `docs: mesure de la règle uid réel (mode par onglet)`.

### Task 2 : Détection pure dans le fond (`mode.rs`)

**Files :**
- Create: `crates/fond/src/mode.rs` (déclaré dans `crates/fond/src/lib.rs`)
- Test : tests unitaires dans le même fichier

**Interfaces :**
- Produces :
  - `pub trait Processus { fn enfants(&self, pid: i32) -> Vec<i32>; fn membres_du_groupe(&self, pgid: i32) -> Vec<i32>; fn uid_reel(&self, pid: i32) -> Option<u32>; fn comm(&self, pid: i32) -> Option<String>; fn cmdline(&self, pid: i32) -> Option<Vec<String>>; }`
  - `pub struct ProcReel;` (lit `/proc` : `task/*/children`, `stat` champ 5 pour le pgid, `status`, `comm`, `cmdline`) `impl Processus for ProcReel`
  - `pub struct Detection { pub root_local: bool, pub ssh: Option<(i32, Vec<String>)> /* pid, argv sans « ssh » */, pub elevation_en_attente: bool }`
  - `pub fn detecter(pgid: i32, p: &impl Processus) -> Detection`
  - `pub fn alias_interactif(argv: &[String]) -> Option<String>` (argv sans `ssh` ; `None` si commande distante ou `-N -f -W -O -G -V -Q`)
  - `pub fn cible_depuis_ssh_g(sortie: &str, alias: &str) -> Option<CibleSsh>` (lignes `user …`, `hostname …`)
  - `pub fn cible_depuis_ligne(argv: &[String], alias: &str, utilisateur_local: &str) -> CibleSsh`
  - `pub const ELEVATEURS: &[&str] = &["sudo", "su", "doas", "run0", "pkexec"];`
  - `pub const AIDES_AUTHENTIFICATION: &[&str] = &["unix_chkpwd", "unix_update", "polkit-agent-helper-1"];` (processus ignorés : uid réel 0 pendant la vérification du mot de passe, mesure de la Task 1 ; comparés à `comm`, tronqué par le noyau à 15 caractères : comparer au préfixe de 15 caractères de chaque nom)
  - Uniquement en compilation de débogage : `ProcReel` traite comme uid réel 0 un processus dont `comm` égale la variable d'environnement `PUPITRE_FOND_ROOT_COMM` (sert aux tests d'interface et Orca ; `#[cfg(debug_assertions)]`).

- [ ] **Step 1 : Écrire les tests** avec un faux `Processus` (table en mémoire) :
  - `shell_seul_ni_root_ni_ssh` ; `sudo_en_attente_pas_root` (sudo uid réel 1000, aucun enfant) → `root_local == false`, `elevation_en_attente == true` ; `sudo_authentifie_root` (enfant bash uid 0) → `true` ; `pkexec_meme_pid_uid0` → `true` ; `unix_chkpwd_ignore` (sudo uid 1000 → enfant `unix_chkpwd` uid réel 0) → `root_local == false`, `elevation_en_attente == true` ;
  - `ssh_descendant_de_sudo` (sudo → bash uid 0 → ssh) → `ssh.is_some()` et `root_local == true` (la priorité est appliquée dans la fenêtre, Task 5) ;
  - `connexion_interactive_*` : `["serveur"]` → `Some("serveur")` ; `["-p","2200","-l","u","--","h"]` → `Some("h")` ; `["serveur","ls"]` → `None` ; `["-N","h"]`, `["-f","h"]`, `["-W","x:1","h"]`, `["-G","h"]` → `None` ; `["git@github.com","git-receive-pack 'x'"]` → `None` ; `["-o","User=x","h"]` → `Some("h")` ;
  - `ssh_g_lu` : sortie contenant `user deploy\nhostname 10.0.0.5\n` → `CibleSsh { alias: "serveur-web", utilisateur: "deploy", hote: "10.0.0.5" }` ;
  - `ligne_de_secours` : `["deploy@serveur-web"]` → utilisateur `deploy` ; `["-l","bob","h"]` → `bob` ; `["h"]` → utilisateur local.
- [ ] **Step 2 : Lancer** `cargo test -p pupitre-fond mode::` → échec (non défini).
- [ ] **Step 3 : Écrire** les fonctions. `detecter` parcourt les membres du groupe puis leurs descendants (largeur d'abord, au plus 64 processus) ; `root_local` = un processus d'uid réel 0 ; `ssh` = premier processus `comm == "ssh"` dont `alias_interactif` donne `Some` ; `elevation_en_attente` = un `comm` de `ELEVATEURS` présent sans descendant d'uid 0. Options `ssh` prenant une valeur : `-B -b -c -D -E -e -F -I -i -J -L -l -m -O -o -P -p -Q -R -S -W -w`.
- [ ] **Step 4 : Lancer** les tests → passent. `cargo clippy -p pupitre-fond -- -D warnings`.
- [ ] **Step 5 : Commit** `feat(fond): détection du mode d'une session (root local, ssh interactif)`.

### Task 3 : Protocole v5 et envoi par le fond

**Files :**
- Modify : `crates/proto/src/lib.rs` (`VERSION` 4 → 5, variante, `est_v5`), `crates/fond/src/serveur.rs` (`SessionEtat`, `controler_occupation`, `Attach`, `adapter_pour`), `crates/fond/src/session.rs` (accesseur du pgid au premier plan)
- Test : `crates/fond/tests/serveur.rs`, tests de `adapter_pour` existants

**Interfaces :**
- Consumes : `mode::{detecter, ProcReel, alias_interactif, cible_depuis_ssh_g, cible_depuis_ligne}`.
- Produces :
  - `pub struct CibleSsh { pub alias: String, pub utilisateur: String, pub hote: String }` (Serialize, Deserialize, Debug, Clone, PartialEq, Eq) dans `pupitre_proto`
  - `ServerMsg::Mode { id: SessionId, root_local: bool, ssh: Option<CibleSsh> }` en **dernière** variante ; `ServerMsg::est_v5()`
  - `Session::groupe_premier_plan(&self) -> Option<i32>`

- [ ] **Step 1 : Tests** :
  - `adapter_pour` : `Mode` → `None` pour v1..v4, `Some` pour v5 ;
  - `serveur_mode_root_aller_retour` : session avec `PUPITRE_FOND_ROOT_COMM=faux-root`, écrire `exec -a faux-root sh` … (script `faux-root` dans un `PATH` temporaire qui lance `sh`), attendre `Mode { root_local: true }` (≤ 1 s), envoyer `exit\n`, attendre `Mode { root_local: false }` ;
  - `serveur_mode_ssh` : faux `ssh` dans le `PATH` (script shell qui répond à `-G` par `user deploy\nhostname 10.0.0.5` et sinon fait `cat`), taper `ssh serveur-web`, attendre `Mode { ssh: Some(CibleSsh{alias:"serveur-web",utilisateur:"deploy",hote:"10.0.0.5"}) }` ; `Ctrl+D` → `ssh: None` ;
  - `serveur_ssh_commande_distante_sans_mode` : `ssh serveur-web ls` → aucun `Mode` avec `ssh` reçu en 1 s ;
  - `attache_renvoie_le_mode` : client v5 qui s'attache à une session en mode SSH reçoit `Mode` après le rejeu ; client v4 ne le reçoit pas.
- [ ] **Step 2 : Lancer** `cargo test -p pupitre-fond --test serveur mode` → échec.
- [ ] **Step 3 : Écrire.** `SessionEtat` gagne `mode: (bool, Option<CibleSsh>)`, `pgid_vu: Option<i32>`, `attente_elevation: bool`. Dans `controler_occupation` : recalculer seulement si le pgid a changé ou si `attente_elevation`. Résolution de la cible : thread `pupitre-ssh-g` qui lance `ssh -G <argv>` (délai 2 s, sinon `cible_depuis_ligne`) et renvoie un événement à la boucle (même canal `evt`) ; cache par pid ssh. `diffuser(Mode)` seulement si différent. À l'`Attach` d'un client v5, envoyer `Mode` après le rejeu.
- [ ] **Step 4 : Lancer** les tests fond + `cargo test -p pupitre-proto` → passent.
- [ ] **Step 5 : Commit** `feat(fond): protocole v5, mode de chaque session envoyé aux fenêtres`.

### Task 4 : Configuration `[modes]`

**Files :**
- Modify : `crates/config/src/fichier.rs` (struct, `CLES_CONFIG`), `assets/config/pupitre.toml` (section commentée, texte de la spec §6), `crates/pupitre/src/reglages.rs` (case), `crates/i18n/langues/fr/pupitre.ftl`
- Test : `crates/config/tests/config.rs`, `crates/pupitre/tests/gui_reglages.rs`

**Interfaces :**
- Produces : `pub struct ReglagesModes { pub indiquer: bool, pub admins: Vec<String> }` (défaut `true`, vide ; `deny_unknown_fields`) ; champ `Config::modes` ; `impl ReglagesModes { pub fn est_admin(&self, utilisateur: &str, alias: &str, hote: &str) -> bool }` (`nom` partout ; `nom@alias` ou `nom@hôte` pour ce serveur ; comparaison exacte, sensible à la casse pour le nom, insensible pour l'hôte).

- [ ] **Step 1 : Tests** : `modes_par_defaut` (`indiquer == true`, `admins` vide) ; `modes_lus` (`admins = ["deploy", "bob@serveur-web"]`) ; `modes_cle_inconnue_refusee_avec_ligne` ; `est_admin` (`deploy` sur tout hôte ; `bob` seulement sur `serveur-web` ou son `hote`) ; `gui_reglages` : case « Indiquer le mode de chaque onglet » présente, étiquetée, et l'écrit dans `[modes] indiquer`.
- [ ] **Step 2 : Lancer** → échec.
- [ ] **Step 3 : Écrire** (même modèle que `ReglagesNotifications`) ; ajouter l'entrée `(&["modes", "indiquer"], "reglages-modes-indiquer")` à la liste de `reglages.rs`.
- [ ] **Step 4 : Lancer** → passent.
- [ ] **Step 5 : Commit** `feat(config): section [modes] (indiquer, admins)`.

### Task 5 : Logique de mode côté fenêtre (pure)

**Files :**
- Create : `crates/pupitre/src/mode.rs` (déclaré dans `lib.rs`), tests unitaires dans le fichier

**Interfaces :**
- Consumes : `CibleSsh`, `ReglagesModes::est_admin`.
- Produces :
  - `#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Genre { Aucun, Ssh, Admin, Root }`
  - `#[derive(Clone, PartialEq, Eq, Debug, Default)] pub struct ModeOnglet { pub genre: Genre, pub cible: Option<CibleSsh>, pub root_distant: bool }` (`Default` : `Genre::Aucun`)
  - `pub fn combiner(root_local: bool, ssh: Option<&CibleSsh>, root_distant: bool, reglages: &ReglagesModes) -> ModeOnglet` — priorité spec §4.2 bis : si `ssh` → `Root` si `root_distant`, sinon `Admin` si `est_admin`, sinon `Ssh` ; sinon `Root` si `root_local`, sinon `Aucun`. `reglages.indiquer == false` → `Aucun`.
  - `pub fn ressemble_a_root(titre: Option<&str>, ligne_curseur: &str) -> bool` (spec §4.3 : titre commençant par `root@`, ou ligne commençant par `root@` ou finissant par `#` après `trim_end`)
  - `pub fn etiquette(mode: &ModeOnglet, titre: &str, renomme: bool) -> String` — formats exacts : SSH `⇄ {utilisateur}@{alias}` ; ADMIN `⚑ ADMIN · ⇄ {utilisateur}@{alias}` ; ROOT local `⚠ ROOT · {titre}` ; ROOT distant `⚠ ROOT · ⇄ {alias}` ; si `renomme`, `titre` (nom donné) remplace la cible, préfixe gardé (`⚑ ADMIN · {titre}`, `⇄ {titre}`).
  - `pub fn nom_accessible(mode: &ModeOnglet, titre_affiche: &str) -> String` et `pub fn annonce(avant: &ModeOnglet, apres: &ModeOnglet) -> Option<String>` (Fluent : `mode-annonce-root` « Root », `mode-annonce-fin-root` « Fin de root », `mode-annonce-ssh` « Connexion SSH à { $cible } », `mode-annonce-admin` « Admin » ; fin de SSH : `None`) ; `pub fn infobulle(mode: &ModeOnglet, titre: &str) -> Option<String>` (Fluent `mode-infobulle-root` « Root : les commandes s'exécutent avec tous les droits », `mode-infobulle-ssh` « Connexion SSH à { $cible } », `mode-infobulle-admin` « Connexion SSH à { $cible }, compte administrateur » ; `None` sans mode) ; `pub fn prefixe_fenetre(genre: Genre) -> &'static str` via Fluent (`ROOT · `, `ADMIN · `, rien).

- [ ] **Step 1 : Tests** : `combiner` (toutes les combinaisons du tableau spec §5 et §4.2 bis, dont `sudo ssh` → `Ssh`, `indiquer=false` → `Aucun`) ; `ressemble_a_root` (`"root@srv:~# "` vrai, `"deploy@srv:~$ "` faux, `"[root@srv ~]#"` vrai, titre `root@srv: ~` vrai, `""` faux) ; `etiquette` (chaque format, renommé) ; `annonce` (Aucun→Root « Root », Root→Aucun « Fin de root », Aucun→Ssh « Connexion SSH à deploy@serveur-web », Ssh→Aucun `None`, Ssh→Root « Root ») ; `nom_accessible` (« serveur-web, connexion SSH », « /etc, root », « deploy@serveur-web, admin, connexion SSH »).
- [ ] **Step 2 : Lancer** `cargo test -p pupitre --lib mode::` → échec.
- [ ] **Step 3 : Écrire** ; chaînes dans `pupitre.ftl`.
- [ ] **Step 4 : Lancer** → passent.
- [ ] **Step 5 : Commit** `feat(pupitre): règles du mode d'un onglet (combinaison, étiquette, annonces)`.

### Task 6 : Couleurs des modes conformes WCAG/RGAA

**Files :**
- Create : `crates/config/src/couleurs_modes.rs` (déclaré dans `lib.rs`)
- Test : unitaires dans le fichier

**Interfaces :**
- Consumes : `Theme`, `Rgb`, `contrast_ratio`.
- Produces : `pub struct CouleurMode { pub fond: Rgb, pub texte: Rgb }` ; `pub struct CouleursModes { pub ssh: CouleurMode, pub admin: CouleurMode, pub root: CouleurMode, pub rayure_a: Rgb, pub rayure_b: Rgb }` ; `pub fn couleurs_modes(theme: &Theme, barre: Rgb) -> CouleursModes`.

- [ ] **Step 1 : Tests** : pour chaque thème intégré et `barre = theme.fond` puis `barre = #ffffff` puis `#303030` : pour chaque mode, `contrast_ratio(texte, fond) >= theme.minimum.max(4.5)`, `contrast_ratio(fond, barre) >= 3.0` ; `contrast_ratio(rayure_a, rayure_b) >= 3.0` ; les trois `fond` deux à deux différents. Thèmes pathologiques : palette entière `#808080` et `fond` `#808080` ; palette égale au fond. `contraste_sombre_inchange` : avec `contraste-sombre` et `barre = #2a2a2a`, `ssh.fond == #91b7ff`, `admin.fond == #ffd75f`, `root.fond == #ff9b9b`, `rayure_a == #ffd75f`, `rayure_b == #2a2a2a` (couleurs validées sur maquette).
- [ ] **Step 2 : Lancer** → échec.
- [ ] **Step 3 : Écrire.** Teinte de départ : palette 12 (SSH), 11 (ADMIN), 9 (ROOT) ; texte = `theme.fond` ou `theme.texte`, le plus contrasté. Si un seuil n'est pas tenu : en HSL, faire varier la luminosité par pas de 2 % vers le haut et vers le bas, retenir la plus proche de l'originale qui tient les seuils (avec le meilleur texte parmi `fond`/`texte`/`#000000`/`#ffffff`). Échec total : secours fixes `#1f5fbf`/`#ffffff` (SSH), `#ffd75f`/`#000000` (ADMIN), `#b00020`/`#ffffff` (ROOT), vérifiés par test contre la barre ; si l'un ne tient pas contre la barre, prendre son pendant clair ou foncé. Rayures : palette 11 et `theme.fond`, même ajustement de luminosité sur la première.
- [ ] **Step 4 : Lancer** → passent.
- [ ] **Step 5 : Commit** `feat(config): couleurs des modes d'onglet conformes WCAG 2.2 AA / RGAA`.

### Task 7 : Présentation dans la fenêtre

**Files :**
- Modify : `crates/pupitre/src/fenetre.rs` (`Onglet` : champs `mode`, `root_local`, `ssh`, `root_distant` ; `traiter` : `ServerMsg::Mode` ; `rafraichir_titre` ; `titre_fenetre`), `crates/pupitre/src/terminal.rs` (ligne du curseur, calme de 150 ms), CSS de mode (nouveau fournisseur dans `mode.rs`, recalculé au changement de thème et de configuration)
- Test : `crates/pupitre/tests/gui_onglets.rs` (ou nouveau `gui_mode.rs`)

**Interfaces :**
- Consumes : Tasks 3 à 6.
- Produces : `Onglet::mode(&self) -> ModeOnglet` (lu par les tests et Task 8) ; classes CSS `mode-ssh`, `mode-admin`, `mode-root` sur l'étiquette, `cadre-root` sur la boîte du terminal.

- [ ] **Step 1 : Tests d'interface** (X11 et Wayland), avec le faux `ssh` et `PUPITRE_FOND_ROOT_COMM` de la Task 3 :
  - `onglet_ssh` : étiquette `⇄ deploy@serveur-web`, classe `mode-ssh`, titre de fenêtre contenant `deploy@serveur-web`, infobulle « Connexion SSH à deploy@serveur-web », nom accessible « deploy@serveur-web, connexion SSH » ;
  - `onglet_admin` : `admins = ["deploy"]` → `⚑ ADMIN · ⇄ deploy@serveur-web`, titre de fenêtre commençant par `ADMIN · ` ;
  - `onglet_root_local` : `faux-root` → `⚠ ROOT · …`, classe `cadre-root` présente sur la boîte du terminal, titre `ROOT · …` ; `exit` → tout retiré ;
  - `root_distant_par_invite` : dans le faux `ssh`, `printf 'root@srv:~# '` → ROOT ; `printf 'deploy@srv:~$ '` → plus ROOT ;
  - `root_distant_ignore_ecran_alterne` : `printf '\e[?1049h root@x # '` → pas ROOT ;
  - `marques_avant_le_mode` : commande en échec dans un onglet SSH en arrière-plan → étiquette `✗ ⇄ deploy@serveur-web` ;
  - `mode_suit_l_onglet_detache` : détacher l'onglet ROOT → la nouvelle fenêtre a le titre `ROOT · …` et le cadre ;
  - `indiquer_faux` : `[modes] indiquer = false` rechargé à chaud → plus aucune marque ;
  - `couleurs_recalculees_au_changement_de_theme` : passer au thème clair → le CSS de mode change (couleur lue dans le fournisseur) et respecte `couleurs_modes`.
- [ ] **Step 2 : Lancer** `scripts/test-x11.sh gui_mode` → échec.
- [ ] **Step 3 : Écrire.** Barre : couleur `window_bg_color` (repli `theme_bg_color`, puis `theme.fond`) lue par `lookup_color` du contexte de style du carnet, passée à `couleurs_modes`. Étiquette colorée : `padding: 1px 8px; border-radius: 4px`, gras pour ADMIN et ROOT, bordure `2px dashed` (couleur du texte) pour ROOT. Cadre : `padding: 7px` + `repeating-linear-gradient(135deg, A 0 8px, B 8px 16px)` sur la boîte qui contient le terminal, jamais animé. Root distant recalculé au calme (150 ms sans sortie) si `ssh` connu et écran principal (`ecran_alterne()` faux), avec la ligne du curseur (`text_range_format` sur la ligne de `cursor_position`). Le mode se recalcule à `Mode`, au calme, au changement de titre, au renommage, au rechargement de configuration.
- [ ] **Step 4 : Lancer** X11 puis Wayland → passent ; capture de contrôle (Xvfb, `import`) comparée aux maquettes `maquette-mode-couleur*.png`.
- [ ] **Step 5 : Commit** `feat(pupitre): onglets SSH, ADMIN et ROOT (étiquette, couleur, cadre, titre)`.

### Task 8 : Orca et aide

**Files :**
- Modify : `crates/pupitre/src/fenetre.rs` (annonce au changement dans l'onglet actif via `messages::annoncer`, jamais pendant le rejeu ; nom de l'objet onglet mis à jour comme pour les indicateurs), `tests/a11y/orca/scenario.py` (scénario 27), `assets/aide/fr.md` (section « Mode de l'onglet » : modes, couleurs, `[modes]`, limites : root distant reconnu par `root@`/`#`, `run0` non détecté, rebond SSH), `docs/orca-liste-de-controle.md`

- [ ] **Step 1 : Scénario Orca 27** « Mode : Root annoncé, nom d'onglet lu » : fond lancé avec `PUPITRE_FOND_ROOT_COMM=faux-root` ; `s.commande("faux-root")` → `exiger` annonce « Root » ; `ctrl_tab_jusqu_a(r"root")` ; `s.commande("exit")` → « Fin de root ». Plus le faux `ssh` → « Connexion SSH à deploy@serveur-web ».
- [ ] **Step 2 : Lancer** `scripts/test-orca.sh --seulement 27` → échec.
- [ ] **Step 3 : Écrire** les annonces (Task 5 `annonce`) et l'aide.
- [ ] **Step 4 : Lancer** `scripts/test-orca.sh` → 27/27 ; `gui_aide` passe (aucun « (à venir) » restant pour cette fonction).
- [ ] **Step 5 : Commit** `feat(pupitre): annonces Orca du mode d'onglet ; aide`.

### Task 9 : Mesure processeur, vérification réelle, paquet

**Files :** Modify : `docs/verifications/etape-4.md`, `docs/feuille-de-route.md`, `suivi-tokens.md`

- [ ] **Step 1 : Mesure** : sur la machine du porteur, `pidstat -p <fond>,<pupitre> 1 30` pendant `seq 1 5000000` dans un onglet, puis 30 s au repos, avec `indiquer = true` et avec le binaire d'avant la Task 3. Consigner ; attendu : écart non mesurable (< 1 point de %CPU).
- [ ] **Step 2 : Vérification réelle chez le porteur** (paquet reconstruit, `scripts/construire-deb.sh`, installé par lui) : `sudo -i` (pas de marque pendant le mot de passe), `exit`, `sudo vim`, `ssh` vers un de ses serveurs, `sudo -i` sur le serveur. Consigner.
- [ ] **Step 3 : Suites complètes** X11, Wayland, Orca ; clippy, fmt.
- [ ] **Step 4 : Commit** `docs: vérifications de l'indication de mode par onglet`.
