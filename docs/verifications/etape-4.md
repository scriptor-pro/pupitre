# Vérifications de l'étape 4 (le reste de la version 1)

Machine : Debian 13 (trixie), GTK 4.18.6, VTE 0.80, Orca 48, écrans virtuels Xvfb (X11) et Weston
sans écran (Wayland) ; poste du porteur : Xfce sous X11. Branche `worktree-etape4-plan`.
Ce fichier est commencé avec l'indication de mode par onglet ; les autres tâches de l'étape
seront consignées lors de la vérification de fin d'étape.

## Indication de mode par onglet (SSH, ADMIN, ROOT) — 2026-11-27

Conception : `docs/conception/2026-11-27-indication-mode-onglet.md`. Registre d'exécution :
`.superpowers/sdd/2026-11-27-indication-mode-onglet/`.

### Mesure du coût processeur (§8 de la conception)

Attendu : écart non mesurable (moins de 1 point de %CPU) entre le fond d'avant la détection
de mode et le fond actuel.

**Méthode.** `scripts/mesurer-cpu-mode.sh DOSSIER_BINAIRES SCÉNARIO` (30 s) :

- Écran Xvfb privé, bus D-Bus propre, `HOME` et `XDG_RUNTIME_DIR` jetables, socket du fond
  propre : rien n'approche la session du porteur. Saisie par `xdotool` (XTEST) dans l'unique
  onglet.
- `pidstat` n'étant pas installé, le %CPU est calculé avec `utime + stime` de
  `/proc/<pid>/stat` (ticks, `getconf CLK_TCK`) sur la fenêtre de 30 s, pour `pupitre-fond` et
  `pupitre`, après 5 s de mise en route.
- (A) binaires release construits au commit `53cce13` (avant la Task 3 : pas de détection de
  mode dans la boucle du serveur) ; (B) binaires release de `26c0f70`. Trois répétitions par
  case, A et B alternés.
- Scénarios : *repos* (invite au repos) ; *flux* (`while :; do seq 1 5000000; done`, la sortie
  coule pendant les 30 s ; le groupe de premier plan change à chaque `seq`, ce qui force la
  détection) ; *faux-sudo* (un script nommé `sudo` lançant `sh -i` : son `comm` est « sudo »,
  donc `elevateur_present` est vrai et le fond sonde le mode à chaque contrôle ; le build
  release ne peut pas simuler un vrai root, `PUPITRE_FOND_ROOT_COMM` n'existe qu'en débogage, mais
  ce chemin de sondage est le même que pour un vrai `sudo`).

**Résultats** (%CPU d'un cœur : médiane [min – max] sur 3 mesures).

| Scénario | Processus | (A) avant | (B) actuel | Écart (médianes) |
|---|---|---|---|---|
| repos | fond | 0,13 [0,13 – 0,20] | 0,20 [0,17 – 0,27] | +0,07 point |
| repos | interface | 0,00 [0,00 – 0,00] | 0,00 [0,00 – 0,07] | 0 |
| faux-sudo (élévateur au premier plan) | fond | 0,17 [0,17 – 0,20] | 0,17 [0,17 – 0,20] | 0 |
| faux-sudo | interface | 0,00 [0,00 – 0,03] | 0,00 [0,00 – 0,03] | 0 |
| flux (`seq` en boucle) | fond | 49,8 [39,7 – 51,0] | 47,9 [44,4 – 51,9] | −1,9 (dans la dispersion) |
| flux | interface | 13,2 [0,0 – 37,7] | 2,6 [0,2 – 21,1] | non significatif |

**Lecture.** Au repos et avec un élévateur au premier plan, l'écart est de 0,07 point au plus,
bien sous 1 point. Pendant le flux, le fond est saturé par la lecture du PTY dans les deux
versions (≈ 50 %) ; la dispersion d'une répétition à l'autre (12 points pour le fond, 37 pour
l'interface, qui dépend de la cadence de dessin sous Xvfb sans gestionnaire de fenêtres) dépasse
largement tout écart entre A et B, et les médianes ne vont pas dans le sens d'un surcoût de B.
Conclusion : au repos et avec un élévateur au premier plan, l'attendu (moins de 1 point) est
confirmé (écart de 0,07 point au plus). Pendant le flux, la mesure est **non concluante** : la
dispersion (≈ 12 points pour le fond, 37 pour l'interface) dépasse tout écart entre A et B (médianes :
−1,9 point pour le fond, −10,6 pour l'interface), qui ne peut donc être établi. Bilan : aucun
écart significatif au repos ni avec élévateur (0,07 point au plus) ; mesure du flux
non concluante. Argument théorique seulement : la détection n'a
lieu qu'à chaque changement de groupe de premier plan, au plus un parcours de /proc par commande.

### Suites complètes sur `26c0f70` (journaux : `target/etape4/`)

| Vérification | Résultat |
|---|---|
| `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check` | 0 avertissement, formatage conforme |
| `scripts/test-x11.sh --no-fail-fast` | 628 tests réussis ; 15 échecs : 14 de `gui_ssh` (« pas de fenêtre », fenêtre de phrase de passe) et `cout_borne_du_redimensionnement` (209 ms pour 200 ms au plus). Relance de `gui_ssh` et `gui_commandes` seuls : 45 sur 45 réussis |
| `scripts/test-wayland.sh --no-fail-fast` | 638 tests réussis ; 1 échec : `cout_borne_du_redimensionnement` (207,7 ms pour 200 ms). Relance de `gui_commandes` seul : réussi (28 sur 28 dans ce fichier) |
| `scripts/test-orca.sh` | 26/27. Seul échec : vérification 25 (« À propos : fenêtre et version lues » : Orca lit « À propos onglet de page » au lieu de la version). Base : l'implémenteur de la Task 8 l'a exécutée sur un worktree de HEAD propre, sans les changements d'interface (`task-8-report.md`, espace sdd), et le contrôleur a relancé la vérification 25 seule sur `26c0f70` (`scripts/test-orca.sh --seulement 25`, `PUPITRE_ORCA_SORTIE=/tmp/orca25`, 18 h 40) : rapport « 25 ÉCHEC … la version n'est pas dans la fenêtre À propos ; Orca a dit : fenêtre. | entrée | À propos de Pupitre cadre | À propos onglet de page. … » (journal temporaire, non conservé). Cause probable : le commit `966b1fb` (page Licence ajoutée à la fenêtre À propos) ; à corriger à part avant de clore l'étape 4. Les vérifications 26 (bouton « + ») et 27 (mode Root annoncé) réussissent |
| `scripts/test-orca.sh` (2026-12-12, `95634fe`) | **27/27**. La vérification 25 échouait à cause du scénario seul : depuis `966b1fb`, la ligne de version commence par « Version 0.4.0 · Licence… » et le motif `^\d+\.\d+\.\d+` ne la trouvait plus (corrigé par `bad7974`). Pupitre n'était pas en cause. Même jour : les deux corrections « parked » du mode (`e9a1723`, `95634fe`) ; `gui_mode` vert sous X11 et Wayland |

Échecs de la première passe, tous réussis seuls. `cout_borne_du_redimensionnement` (209 ms et
207 ms pour 200 ms au plus) : minutage sous charge, déjà noté instable à l'étape 3. Les 14 échecs
de `gui_ssh` (uniquement dans la passe X11 complète, pas sous Wayland) ont une **cause inconnue**,
non élucidée.

### Corrections de la relecture finale (652356f, 97fda25)

- `652356f` : la cible `ssh` d'un autre compte est lue sur la ligne de commande (limite : avec `sudo -u deploy ssh …`, la cible ne lit pas
  `~deploy/.ssh/config`).
- `97fda25` : après une reprise (interface relancée), le mode de chaque onglet est rétabli en
  silence (pas d'annonce) ; réglages relus sans annonce.
- `gui_mode` : 12/12 sous X11 et sous Wayland ; Orca 21 et 27 réussies (voir `final-fix-report.md`,
  espace sdd). Suites complètes non relancées pour ces deux commits.

### Paquet

`target/deb/pupitre_0.1.0-1_amd64.deb`, reconstruit par `scripts/construire-deb.sh` le
2026-11-27 à 20 h 27 (après les deux corrections de relecture finale ci-dessous ; non installé : le porteur l'installe lui-même). Avertissements lintian
habituels seulement (pas de page de manuel, changelog initial).

Reconstruit le 2026-12-09 à 11 h 39 (code `93cee3d` : correction du flash ROOT et du terminal
qui remplit la fenêtre agrandie) ; mêmes avertissements lintian. Non installé : le porteur
l'installe lui-même.

Remplacé le même jour à 12 h 12 par `pupitre_0.4.0~git20261209.183.5c6d729-1_amd64.deb`, premier
paquet numéroté selon `docs/versions.md` (même code, plus le numéro de version) ; `pupitre
--version` affiche `pupitre 0.4.0~git20261209.183.5c6d729`. Mêmes avertissements lintian.

### Décor ROOT qui flashe pendant `sudo` — 2026-12-03

Pendant l'essai réel, le porteur a vu le décor ROOT apparaître un instant après `sudo -k` et
pendant la saisie du mot de passe de `sudo -i`. Cause mesurée sur son poste (suivi continu de
`/proc/<pid>/status`) : `sudo` lui-même passe à l'uid réel 0 pendant 25 à 200 ms (30 `sudo -k`
sur 30). Correction `264c9fe` : un élévateur (`sudo`, `su`, `doas`, `run0`, `pkexec`) ne compte
jamais comme root, seul ce qu'il lance. Tests `elevateur_a_uid_reel_0_pas_root`,
`sudo_su_root_par_le_shell`, `pkexec_meme_pid_uid0` ; `cargo test -p pupitre-fond` : 85 réussis,
clippy propre. Conception §4.1 mise à jour.

### Terminal qui ne remplit pas la fenêtre agrandie — 2026-12-09

Fenêtre agrandie (ou simplement à sa taille d'ouverture), le terminal prenait toute la largeur
mais restait à 24 lignes, avec une bande grise vide dessous. Cause : `CadreTerminal`, widget sans
gestionnaire de disposition, ne reprenait pas l'expansion de son terminal, et la boîte de la page
lui laissait sa hauteur naturelle. Correction `93cee3d` : le cadre s'étend lui-même. Test
`terminal_remplit_la_page_agrandie` (`gui_fenetre`, en échec avant la correction : cadre de
458 px dans une page de 900 px). Vérifié sur l'application réelle sous Xvfb et xfwm4 : 29 lignes
à l'ouverture (960 × 593), 53 lignes × 191 colonnes une fois agrandie (1920 × 1056), plus de
bande. `gui_fenetre`, `gui_onglets`, `gui_mode` et tests unitaires de `pupitre` réussis ;
suites complètes non relancées.

### À faire chez le porteur

Vérification réelle, paquet installé, sur le poste du porteur (mot de passe et serveurs réels : non
automatisable). Cocher et dater chaque ligne.

- [x] `sudo -i` : **aucune** marque ROOT pendant la saisie du mot de passe ; la marque ROOT
  (étiquette, cadre, titre, annonce Orca) apparaît une fois le shell root ouvert.
  *2026-12-09, paquet 0.4.0~git20261209.183.5c6d729, après `sudo -k` : pas de décor pendant le
  mot de passe, décor ROOT une fois le mot de passe accepté. Annonce Orca non vérifiée.*
- [x] `exit` : retour à l'onglet normal, marque retirée, annonce du retour. *2026-12-09 : décor
  ROOT retiré à l'`exit` (capture du porteur) ; annonce Orca non vérifiée ce jour-là.*
- [x] `sudo vim` (ou autre programme sous `sudo`) : marque ROOT tant que le programme tourne,
  retirée à sa sortie.
  *2026-12-09 : essayé avec `sudo nano /tmp/essai` : décor ROOT pendant nano, retiré à sa sortie.*
- [x] `ssh` vers l'un de ses serveurs : marque SSH avec la cible (étiquette, titre, annonce).
  *2026-12-09 : connexion ouverte par Ctrl+Maj+O : onglet bleu, `utilisateur@serveur` affiché.
  Annonce Orca non vérifiée.*
- [x] `sudo -i` sur ce serveur : marque ROOT distant (SSH conservé, pas de fausse alerte
  pendant le mot de passe), retirée à `exit`.
  *2026-12-09 : ROOT distant affiché avec SSH conservé, rien pendant le mot de passe ; à
  l'`exit`, ROOT retiré et onglet resté en SSH.*
- [x] `sudo -k`, puis `sudo -i` avec un **mot de passe faux**, puis Ctrl+C : aucun flash ROOT
  (correction du 3 décembre). *2026-12-09, paquet 0.4.0~git20261209.183.5c6d729 : aucun décor
  ROOT.*
- [x] Fenêtre agrandie puis restaurée : le terminal remplit toute la fenêtre, sans bande grise ;
  `nano` : la dernière ligne (raccourcis) est entière. *2026-12-09 : trois captures du porteur
  (étroite, moyenne, agrandie), les deux lignes de raccourcis de nano entières en bas, pas de
  bande grise. La colonne claire à droite est l'indicateur de position de nano (`set
  indicator` dans son `.nanorc`), pas Pupitre.*
- [ ] Au passage : le coût processeur au repos et pendant une sortie abondante reste imperceptible
  (ventilateur, `top`).
