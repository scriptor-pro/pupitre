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
Conclusion : coût de la détection de mode non mesurable ; attendu confirmé. Limite : la mesure
du flux ne peut pas établir un écart inférieur à la dispersion (≈ 10 points) ; la détection
n'ayant lieu qu'à chaque changement de groupe de premier plan (au plus un parcours de /proc
par commande), un surcoût caché y serait de toute façon négligeable devant le flux lui-même.

### Suites complètes sur `26c0f70` (journaux : `target/etape4/`)

| Vérification | Résultat |
|---|---|
| `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check` | 0 avertissement, formatage conforme |
| `scripts/test-x11.sh --no-fail-fast` | 628 tests réussis ; 15 échecs : 14 de `gui_ssh` (« pas de fenêtre », fenêtre de phrase de passe) et `cout_borne_du_redimensionnement` (209 ms pour 200 ms au plus). Relance de `gui_ssh` et `gui_commandes` seuls : 45 sur 45 réussis |
| `scripts/test-wayland.sh --no-fail-fast` | 638 tests réussis ; 1 échec : `cout_borne_du_redimensionnement` (207,7 ms pour 200 ms). Relance de `gui_commandes` seul : réussi (28 sur 28 dans ce fichier) |
| `scripts/test-orca.sh` | 26/27. Seul échec : vérification 25 (« À propos : fenêtre et version lues » : Orca lit « À propos onglet de page » au lieu de la version), connu et antérieur au mode par onglet, hors périmètre. Les vérifications 26 (bouton « + ») et 27 (mode Root annoncé) réussissent |

Les échecs de la première passe sont des tests dépendants de la charge ou du minutage
(`cout_borne_du_redimensionnement` est déjà noté instable à l'étape 3 ; `gui_ssh` dépend de la
vitesse d'apparition de la fenêtre de phrase de passe) ; aucun ne touche au code du mode, tous
réussissent seuls.

### Paquet

`target/deb/pupitre_0.1.0-1_amd64.deb`, reconstruit par `scripts/construire-deb.sh` le
2026-11-27 à 20 h 04 (non installé : le porteur l'installe lui-même). Avertissements lintian
habituels seulement (pas de page de manuel, changelog initial).

### À faire chez le porteur

Vérification réelle, paquet installé, sur le poste du porteur (mot de passe et serveurs réels : non
automatisable). Cocher et dater chaque ligne.

- [ ] `sudo -i` : **aucune** marque ROOT pendant la saisie du mot de passe ; la marque ROOT
  (étiquette, cadre, titre, annonce Orca) apparaît une fois le shell root ouvert.
- [ ] `exit` : retour à l'onglet normal, marque retirée, annonce du retour.
- [ ] `sudo vim` (ou autre programme sous `sudo`) : marque ROOT tant que le programme tourne,
  retirée à sa sortie.
- [ ] `ssh` vers l'un de ses serveurs : marque SSH avec la cible (étiquette, titre, annonce).
- [ ] `sudo -i` sur ce serveur : marque ROOT distant (SSH conservé, pas de fausse alerte
  pendant le mot de passe), retirée à `exit`.
- [ ] Au passage : le coût processeur au repos et pendant une sortie abondante reste imperceptible
  (ventilateur, `top`).
