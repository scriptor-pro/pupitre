# Indication de mode par onglet — conception

*2026-11-27. Avancée dans l'étape 4 (décision du porteur du 2026-11-27). Maquettes validées :
`maquette-mode-couleur*.png` à la racine du dépôt principal (non suivies par git).*

## 1. Intention

Savoir, d'un coup d'œil ou d'une écoute, **sous quels droits** et **sur quelle machine** on tape
dans chaque onglet, avant de taper.

- **Root d'abord** [porteur] : un onglet où toute commande part avec les droits de root (shell
  root après `sudo -i`, `sudo su`, `sudo -s`, `su`, ou programme lancé en root) doit se voir et
  s'entendre sans ambiguïté. C'est le danger silencieux : un copier-coller distrait y part en root.
- **SSH ensuite** [porteur] : savoir quel onglet est sur quelle machine, et sous quel nom, pour
  copier-coller d'un onglet à l'autre. Repère discret, pas une alerte.
- **Admin** [porteur, variante acceptée] : une connexion SSH dont le nom d'utilisateur figure dans
  une liste de la configuration (comptes membres du groupe sudo sur le serveur, par exemple
  `deploy`) porte une marque intermédiaire.

## 2. Objectifs, non-objectifs, anti-objectifs

**Objectifs**
- Trois modes : **SSH**, **ADMIN** (SSH + liste), **ROOT** (local ou distant). ROOT et SSH se
  cumulent (root sur un serveur) ; ADMIN n'existe qu'en SSH et cède la place à ROOT.
- Chaque mode passe par **plusieurs canaux**, dont aucun n'est la couleur seule (anti-objectif de
  la conception générale) : symbole + mot dans l'onglet, couleur de l'onglet, titre de la
  fenêtre, nom lu par Orca, annonce au changement ; pour ROOT en plus un cadre rayé autour du
  terminal.
- Détection **exacte en local**, y compris pour un programme lancé en root (`sudo vim`).
- Coût processeur négligeable (mesuré, §8).

**Non-objectifs**
- Conteneur, saisie masquée, affichage figé : reportés (version ultérieure).
- « Sudo encore ouvert » (horodatage sudo de 15 min) : écarté par le porteur.
- Membre du groupe sudo **en local** : pas de marque (presque toujours vrai pour le compte du
  porteur ; une alarme toujours allumée ne se voit plus).
- Édition de la liste admin dans la fenêtre Réglages : seulement dans le fichier (le bouton
  « Ouvrir le fichier de configuration… » existe).
- Voir à travers un rebond (`ssh` lancé sur le serveur vers un troisième) : seul le premier saut
  est connu ; ROOT distant reste détecté par l'invite (§4.3).

**Anti-objectifs (échec même si « ça marche »)**
- Pupitre qui tape ou exécute quoi que ce soit dans une session (pas d'`id` envoyé au serveur).
- Une connexion réseau ouverte par Pupitre (`ssh -G` ne se connecte pas : autorisé).
- Une marque ROOT pendant que `sudo` ou `su` **demande encore le mot de passe** (faux positif
  qui apprendrait à ignorer la marque).
- Une information portée par la couleur seule ; un clignotement ou une animation du cadre.
- Un coût processeur visible au repos.

## 3. Approches envisagées

| | Approche | Verdict |
|---|---|---|
| **A** | Le **fond** surveille le programme au premier plan de chaque session (il le fait déjà toutes les 250 ms pour « commande en cours ») : utilisateur réel des processus de ce groupe, et cible si c'est `ssh`. Il envoie le mode à la fenêtre (protocole v5). La **fenêtre** ajoute le root distant (titre, invite) et la liste admin. | **Retenue** par le porteur : exacte en local, survit à un plantage de la fenêtre, coût négligeable. |
| B | La fenêtre devine tout d'après les titres et les invites. | Écartée : même le root local deviendrait une supposition (une invite Starship le masquerait). |
| C | L'intégration du shell envoie l'utilisateur à chaque invite. | Écartée : `sudo -i` lance le shell de root, qui ne charge pas l'intégration. |

## 4. Détection

### 4.1 Fond : root local

- **Où** : dans `controler_occupation` (`crates/fond/src/serveur.rs`, période
  `PERIODE_OCCUPATION` = 250 ms), à côté du calcul « occupé ». Aucune nouvelle minuterie.
- **Règle** : la session est ROOT si un processus du **groupe au premier plan** du terminal
  (`process_group_leader` du maître, déjà utilisé par `is_busy`) **ou un de ses descendants** a un
  **uid réel** égal à 0 (`/proc/<pid>/status`, ligne `Uid:`, premier champ).
  - L'uid réel, et non effectif, évite le faux positif pendant la demande de mot de passe :
    `sudo` et `su` sont setuid (uid effectif 0) mais gardent l'uid réel de l'utilisateur tant
    que l'authentification n'a pas réussi ; le shell ou la commande qu'ils lancent ensuite a un
    uid réel 0. **À vérifier par mesure** avant d'écrire le code (Debian 13 : `sudo` avec
    `use_pty` par défaut, `su`, `sudo -s`, `sudo vim`, `doas` et `run0` s'ils sont installés) ;
    si la mesure contredit la règle, la corriger dans ce document avant le code.
  - **Mesuré le 2026-11-27** (`docs/verifications/mode-uid-reel.md`, VM Debian 13, sudo
    1.9.16p2, `use_pty`) : la règle tient pour `sudo -i`, `su -`, `sudo -s`, `sudo vim`,
    `sudo less`, à une exception près : l'**assistant PAM `unix_chkpwd`** (uid réel 0, enfant de
    sudo/su, 100 à 300 ms, au lancement et à la vérification du mot de passe, même faux). Les
    **assistants d'authentification sont donc ignorés** : `unix_chkpwd`, `unix_update`,
    `polkit-agent-helper-1` (liste `AIDES_AUTHENTIFICATION`). *[choix du rédacteur]*
  - **Mesuré le 2026-12-03** (poste du porteur, Debian 13, en suivant `/proc/<pid>/status` en
    continu ; la mesure du 27 nov. échantillonnait trop lentement pour le voir) : **`sudo`
    lui-même** passe à l'uid réel 0 pendant 25 à 200 ms (30 `sudo -k` sur 30 ; aussi au début de
    `sudo -i`, avant le mot de passe), et l'enfant qu'il crée garde le nom `sudo` jusqu'à son
    exec. Le porteur voyait le décor ROOT flasher. **Les élévateurs sont donc exclus** : un
    processus dont le nom (`comm`) est dans `ELEVATEURS` (`sudo`, `su`, `doas`, `run0`,
    `pkexec`) ne compte jamais comme root ; seul ce qu'il lance (shell, éditeur…) le fait
    (commit `264c9fe`).
  - Les descendants comptent parce que `sudo` (avec `use_pty`) reste au premier plan du
    terminal de Pupitre et lance le shell root dans un pseudo-terminal à lui.
- **Coût** : relecture de `/proc` seulement quand le groupe au premier plan change, **ou** tant
  qu'il contient un programme d'élévation connu (`sudo`, `su`, `doas`, `run0`, `pkexec`) dont on
  attend l'authentification ; sinon le résultat précédent est gardé. Le shell lui-même au premier
  plan : un seul processus à lire.
- Le shell de l'onglet lancé directement en root (Pupitre exécuté par root) : ROOT aussi.

### 4.2 Fond : cible SSH

- La session est SSH si le groupe au premier plan **ou un de ses descendants** (même parcours
  qu'au §4.1 : un `ssh` lancé dans le shell de `sudo -i` tourne dans le pseudo-terminal de sudo)
  contient une **connexion interactive** : exécutable `ssh` (`/proc/<pid>/exe` ou `comm`)
  **sans commande distante** et sans `-N`, `-f`, `-W`, `-O`, `-G`, `-V`, `-Q`. Ainsi `scp`,
  `rsync`, `sftp`, `git push` et `ssh hôte ls` (qui passent une commande à `ssh`) ne changent
  pas le mode : pas d'annonce « Connexion SSH à git@github.com » d'une fraction de seconde.
  *[choix du rédacteur, relecture]*
- **Cible** (utilisateur, hôte) : lancer une fois `ssh -G <arguments d'origine>` (lus dans
  `/proc/<pid>/cmdline`, sans le `ssh` initial) et lire `user` et `hostname`. L'**alias** est le
  **premier argument non-option** (en tenant compte des options qui prennent une valeur :
  `-p`, `-l`, `-i`, `-o`, `-J`, `-F`, etc.). `ssh -G` applique `~/.ssh/config` (Include, Match)
  sans se connecter. Mis en cache par pid ; délai maximal 2 s, en cas d'échec on retombe sur
  l'analyse directe de la ligne (`-l`, `user@hôte`).
  **Options de journal retirées** (relecture finale de l'étape 4, 2026-12-12) : `-v`, `-y` et
  `-E fichier` agissent avant que `-G` fasse renoncer à la connexion ; un `-E ~/ssh.log` de
  l'utilisateur recevait les lignes du `ssh -G`. Elles sont retirées et `-q` est ajouté
  (`mode::argv_pour_ssh_g`). Effets connus, acceptés : un `Match exec "…"` de
  `~/.ssh/config` est évalué une seconde fois, et `CanonicalizeHostname yes` fait une requête
  DNS de plus ; le `ssh` de l'utilisateur fait déjà les mêmes.
- Les connexions du gestionnaire de connexions de Pupitre lancent elles aussi `ssh` dans la
  session (`argv_ssh`, `crates/config/src/connexions.rs`) : même chemin, rien à part.
- Affichage : **alias tel que tapé** (`serveur-web`), utilisateur résolu (`deploy`).

### 4.2 bis Root local et SSH ensemble

**Ce qui compte, c'est là où partent les frappes** (intention du porteur : savoir sous quels
droits et sur quelle machine on tape). *[choix du rédacteur, relecture]*

- Si une connexion SSH interactive est trouvée (§4.2), le mode est **SSH**, et le root local
  est **ignoré**, même si le processus `ssh` a l'uid réel 0 (`sudo ssh …`, `ssh` depuis un shell
  `sudo -i`). ROOT n'est alors possible que par la détection distante (§4.3), et ADMIN par la
  liste (§4.4).
- Sinon, le root local du §4.1 s'applique.
- Le message v5 porte donc les deux informations séparément (`root_local`, `ssh`), et c'est la
  **fenêtre** qui applique cette priorité : la règle peut évoluer sans changer le protocole.

### 4.2 ter Lacunes connues de la détection locale

- `run0` (systemd) : le processus root est lancé par systemd, hors du terminal de l'onglet et de
  ses descendants. **Non détecté** ; lacune documentée dans l'aide. Pas de second mécanisme.
  *[choix du rédacteur]*
- `pkexec` remplace son propre processus par la commande après authentification (même pid,
  uid réel 0) : couvert par la règle, car après l'exec le processus porte le nom de la commande
  (avant l'exec, nommé `pkexec`, il est exclu comme tout élévateur). `doas` lance un descendant : couvert. À confirmer par la
  mesure du §4.1 ; un écart devient une lacune documentée, pas un nouveau mécanisme.

### 4.3 Fenêtre : root distant

Le fond ne voit pas les processus du serveur. Dans une session SSH, la fenêtre suppose ROOT si :
1. le titre du programme (OSC 0/2) commence par `root@` ; **ou**
2. la ligne du curseur, à l'écran principal (pas l'écran alterné d'un programme plein écran),
   quand la sortie se calme (pas de nouvelle sortie depuis ~150 ms), ressemble à une invite root :
   commence par `root@` **ou** se termine par `# ` / `#` (après suppression des espaces de fin).

Raison du point 2 : `/root/.bashrc` de Debian ne pose pas de titre, et le titre resterait
« deploy@serveur… » après `sudo -i`. Le retour à `$` (ou un autre caractère final) efface le
ROOT distant. Faux positifs acceptés (une fausse alerte gêne moins qu'un root distant manqué,
choix du porteur). Faux négatifs connus et documentés dans l'aide : compte administrateur qui ne
s'appelle pas root et invite sans `#`.

### 4.4 Fenêtre : admin

Mode ADMIN si la session est SSH, pas ROOT, et que l'utilisateur résolu correspond à une entrée
de la liste `admins` (§6) : `nom` (tout serveur) ou `nom@alias` / `nom@hôte` (ce serveur).

## 5. Présentation

Validée sur maquettes (`maquette-mode-couleur.png`, `…-gris.png`).

| Mode | Étiquette de l'onglet | Fond de l'étiquette | Sans couleur | Cadre du terminal |
|---|---|---|---|---|
| — | titre automatique | — | — | — |
| SSH | `⇄ utilisateur@alias` | bleu (palette 12) | symbole ⇄, cible | — |
| ADMIN | `⚑ ADMIN · ⇄ utilisateur@alias` | jaune (palette 11), gras | symbole, mot | — |
| ROOT local | `⚠ ROOT · titre` | rouge clair (palette 9), gras, bordure pointillée | symbole, mot, pointillés | rayé |
| ROOT distant | `⚠ ROOT · ⇄ alias` | idem | idem | rayé |

- **Titre de l'onglet** : en SSH, la cible remplace le titre automatique (le titre distant
  « deploy@serveur-web: ~ » ferait doublon). Un nom donné par l'utilisateur (renommage) remplace
  la cible mais garde le préfixe de mode (`⚠ ROOT · mon-nom`).
- **Marques existantes** (✓, ✗, ●) : placées avant le préfixe de mode (`✓ ⚠ ROOT · /etc`).
- **Couleurs : toujours présentes** [porteur, 2026-11-27 : « j'insiste pour la couleur de
  l'onglet »], dans des couleurs conformes **WCAG 2.2 AA et RGAA 4.1** (critères 3.2 et 3.3),
  et au minimum du thème s'il est plus exigeant :
  - **Teinte de départ** : celle du thème actif (palette 12 bleu pour SSH, 11 jaune pour
    ADMIN, 9 rouge pour ROOT). Le texte de l'étiquette prend le `fond` ou le `texte` du thème,
    celui qui contraste le mieux avec la couleur de l'onglet.
  - **Texte sur la couleur** (WCAG 1.4.3, RGAA 3.2) : au moins **4,5:1**, et au moins
    `theme.minimum` (7:1 pour les thèmes à contraste élevé).
  - **Onglet coloré sur la barre d'onglets** (WCAG 1.4.11, RGAA 3.3, composant d'interface) :
    au moins **3:1** entre la couleur de l'onglet et le fond de la barre.
  - **Rayures du cadre ROOT** : au moins **3:1** entre les deux couleurs du motif (même
    critère : c'est le motif, non la couleur, qui porte l'information).
  - **Si la teinte du thème ne passe pas** (thème personnel peu contrasté) : Pupitre
    **ajuste la luminosité** de la couleur (même teinte, plus claire ou plus foncée, par pas)
    jusqu'à satisfaire les trois rapports ; l'onglet garde toujours une couleur. Si aucune
    luminosité ne convient (cas extrême), couleurs de secours fixes vérifiées, une par mode.
  - Les trois couleurs restent **distinctes entre elles** après ajustement (teintes
    différentes) ; le symbole et le mot restent de toute façon présents (jamais la couleur
    seule, WCAG 1.4.1, RGAA 3.1).
  - Tests : les trois rapports, pour chaque mode, sur **tous les thèmes intégrés** et sur des
    thèmes personnels pathologiques (tout gris moyen, palette égale au fond). Recolorées au
    changement de thème, sans redémarrage.
- **Cadre ROOT** : 7 px autour du terminal de l'onglet ROOT, diagonales à 135° alternant palette
  11 (jaune) et `fond` du thème, 8 px chacune. Fixe, jamais animé. Il réduit la grille du
  terminal (SIGWINCH normal) ; c'est accepté.
- **Titre de la fenêtre** : préfixe `ROOT · `, `ADMIN · ` ou rien, puis le titre actuel
  (`titre_fenetre`). En SSH sans ROOT/ADMIN, le titre de l'onglet (la cible) y figure déjà.
- **Infobulle** de l'onglet : phrase complète (« Root : les commandes s'exécutent avec tous les
  droits », « Connexion SSH à deploy@serveur-web »…).

## 6. Configuration

Nouvelle section, valeurs par défaut :

```toml
[modes]
# Indiquer le mode de chaque onglet (root, SSH, admin) : onglet, cadre, titre, Orca.
indiquer = true
# Comptes SSH qui peuvent devenir root (membres du groupe sudo sur le serveur) :
# « nom » pour tout serveur, « nom@serveur » pour un seul. Marque « ADMIN ».
admins = []
```

- Comme les autres sections : commentaires gardés, clés inconnues refusées avec la ligne,
  rechargement à chaud (`rechargement.rs`).
- Réglages : une case « Indiquer le mode de chaque onglet » ; la liste `admins` reste dans le
  fichier (non-objectif).
- `indiquer = false` coupe l'affichage et les annonces ; le fond continue d'envoyer les modes
  (coût nul).

## 7. Orca

- **Nom de l'onglet** (lu en changeant d'onglet) : « titre, root », « deploy@serveur-web, admin,
  connexion SSH », « serveur-web, connexion SSH ». Même mécanisme que `nom_accessible` et les
  indicateurs actuels (y compris la mise à jour du nom de l'objet « onglet » GTK).
- **Annonce au changement**, onglet actif seulement, via `messages::annoncer` : « Root » à
  l'entrée, « Fin de root » à la sortie ; « Connexion SSH à deploy@serveur-web » ;
  « Admin ». Pas d'annonce pour la fin de SSH (la fin de commande l'annonce déjà).
- Changement dans un onglet en arrière-plan : pas d'annonce ; le nom de l'onglet change.
- Pas d'annonce pendant une reprise (rejeu) : le mode est rétabli en silence.

## 8. Protocole et performances

- **Protocole v5** : `ServerMsg::Mode { id, root_local: bool, ssh: Option<CibleSsh> }` avec
  `CibleSsh { alias, utilisateur, hote }`, **ajouté en fin d'enum**, jamais envoyé à un client
  v1 à v4 (`adapter_pour`). Envoyé au changement, et pour chaque session à l'attache (reprise).
  Interface v5 face à un fond v4 (mise à jour du paquet pendant que l'ancien fond tourne) :
  aucun mode (sans cible SSH connue, pas de root distant non plus), tout le reste fonctionne ;
  les modes apparaissent au prochain démarrage du fond. Accepté.
- **Mesure** : usage processeur du fond et de la fenêtre pendant une sortie massive
  (`seq 1 5000000`) et au repos, avec `indiquer` vrai et faux, sur la machine du porteur.
  Attendu : différence non mesurable. Résultat noté dans `docs/verifications/etape-4.md`.

## 9. Tests

- Unitaires : règle uid réel (lecteur de `/proc` injectable : un test ne peut pas créer de
  processus root), analyse de ligne de commande `ssh`, lecture de `ssh -G` (faux `ssh` dans le
  `PATH`, comme `crates/ssh/src/hotes.rs`), heuristique d'invite root, correspondance `admins`,
  contraste des couleurs sur tous les thèmes, protocole (v5 jamais envoyé à v4).
- Interface (X11 et Wayland, `gui_*`) : onglet SSH (faux `ssh`), ADMIN, ROOT distant par titre
  et par invite (sortie simulée), étiquettes, noms accessibles, titre de fenêtre, présence du
  cadre, `indiquer = false`.
- Orca automatisé (`scripts/test-orca.sh`) : nouveau scénario « mode » (annonce Root / Fin de
  root sur invite simulée, nom d'onglet lu).
- Root local réel : vérifié à la main dans la VM et sur la machine du porteur (`sudo -i`, `su`,
  `sudo vim`, mot de passe en cours sans marque), noté dans les vérifications.
- Aide (`assets/aide/fr.md`) : section « Mode de l'onglet », limites du root distant.

## 10. Laissé au constructeur

- Découpage du code (module `mode.rs` côté fenêtre et côté fond), noms des types.
- Délai exact de « sortie calmée » (~150 ms), largeur exacte des rayures.
- Texte exact des chaînes Fluent (dans l'esprit des exemples ci-dessus).
