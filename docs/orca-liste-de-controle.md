# Liste de contrôle Orca — Pupitre, étape 1

Durée : environ 15 minutes. À faire avant chaque version, avec Orca et la disposition de
clavier habituelle (fr dvorak).

Pour chaque ligne : faire la manipulation, comparer avec le résultat attendu, cocher
`[x]` si c'est conforme, sinon écrire ce qui s'est passé dans « Notes ». Une seule
différence suffit à signaler un défaut.

## Préparation (2 min)

1. Construire Pupitre depuis les sources :
   `cd ~/Documents/Projets/pupitre && cargo build --release -p pupitre -p pupitre-fond`
2. Lancer Orca s'il ne tourne pas : `orca &` (ou Super+Alt+S sous GNOME).
3. Lancer Pupitre : `./target/release/pupitre`

Rappels Orca (disposition « portable », touche Orca = Verr. Maj) :
lire la ligne courante = Orca+I ; ligne précédente / suivante en revue = Orca+U / Orca+O ;
mode apprentissage = Orca+H (Échap pour sortir).
En disposition « ordinateur de bureau » : pavé numérique 7, 8, 9.

## Vérifications

Les lignes 1 à 27 sont rejouées automatiquement, Orca muet (rien n'est prononcé), par
`scripts/test-orca.sh` : le rapport est dans `target/orca/rapport.txt`. Le scénario force
`invite = "shell"` pour les lignes 1 à 19 (invite connue, intégration du shell active) et
passe à l'invite Starship par défaut pour la ligne 20.

| # | Manipulation | Résultat attendu | OK | Notes |
|---|---|---|---|---|
| 1 | Lancer Pupitre. | Orca annonce la fenêtre « Terminal — Pupitre » puis lit l'invite du shell (ex. « baudouin@machine:~$ »). | [ ok] | |
| 2 | Taper `ls` puis Entrée. Lire les lignes avec Orca+U / Orca+O. | La sortie de `ls` est lue ligne par ligne, accents compris. | [ ] | |
| 3 | Ctrl+Maj+T, puis `echo bonjour` et Entrée. | Un second onglet s'ouvre ; Orca lit son invite et annonce « …, onglet 2 sur 2 » ; la sortie « bonjour » est lue. | [non ] | Corrigé le 2026-11-11 (Orca quittait le terminal pour l'onglet) : à revérifier. |
| 4 | Alt+1, puis Alt+2 (touches du haut, sans Maj, en fr dvorak), puis `echo bonjour` et Entrée. | À chaque fois, Orca annonce « <titre>, onglet N sur 2 » ; la sortie « bonjour » est lue. | [ Orca lit la première fois qu'il rencontre un nouveau nom sur un onglet] | Noms d'onglets désormais signalés à Orca (2026-11-11) : à revérifier. |
| 5 | Dans un onglet, taper `cd /tmp` puis Entrée ; puis Ctrl+Tab jusqu'aux onglets. | L'onglet s'appelle « tmp » (nom du dossier courant) ; Orca le lit en arrivant sur les onglets. Les flèches gauche/droite changent d'onglet et chaque titre est lu. | [ ] | |
| 6 | Ctrl+Tab jusqu'au bouton du menu, puis Entrée ; parcourir avec les flèches ; Échap. | Orca dit « Menu, bouton bascule » ; dans le menu, chaque entrée est lue avec son raccourci ; Échap ferme le menu. Un nouveau Ctrl+Tab ramène au terminal. | [ ] | |
| 7 | Taper `sleep 30` puis Entrée ; Ctrl+Maj+W. | Un dialogue s'ouvre ; Orca lit la question « Une commande est en cours dans cet onglet. Fermer quand même ? » puis « Annuler, bouton ». Échap ferme le dialogue sans fermer l'onglet. Ctrl+C arrête `sleep`. | [ ] | |
| 8 | Dans un onglet, taper `kill -9 $$` puis Entrée. Puis Entrée. (`exit` ferme l'onglet.) | Orca lit « Le shell s'est terminé (code signal). Appuyez sur Entrée pour en ouvrir un nouveau. » ; Entrée ouvre un nouveau shell dans le même onglet (invite lue). | [ ] | |
| 9 | Ouvrir `~/.config/pupitre/pupitre.toml`, écrire `historique_lignes = "x"`, enregistrer. Puis remettre `historique_lignes = 10000` et enregistrer. | Orca annonce « Configuration invalide, ligne … » sans que Pupitre ne se ferme ; après correction le message disparaît. | [ ] | |
| 10 | Ctrl+Maj+F, taper un mot présent à l'écran, Entrée ; puis un mot absent, Entrée ; puis Échap. | La saisie « Rechercher dans l'historique » est annoncée ; le mot trouvé est sélectionné ; pour le mot absent, Orca annonce « Aucun résultat » ; Échap rend le clavier au terminal (l'invite est lue avec Orca+I). | [ ] | |
| 11 | Ctrl+plus dix fois (zoom 200 %), puis taper `tput cols; tput lines`. Puis Ctrl+0. | Le texte est deux fois plus grand ; rien n'est coupé à droite ni en bas ; `tput` donne une grille plus petite. Ctrl+0 revient à la taille normale. | [ ] | |
| 12 | Dans l'onglet 1 : `sleep 3; printf '\a'` puis Entrée, et passer tout de suite à l'onglet 2 (Alt+2). Attendre 3 s, puis Ctrl+Tab jusqu'aux onglets. | L'onglet 1 affiche « ● » ; Orca le lit « …, cloche ». Revenir sur l'onglet 1 efface le ●. Aucun son, et pas plus de 3 flashs par seconde. | [ ] | |
| 13 | Dans un onglet, lancer `mc` (ou `htop`), puis F10. | F10 va au programme (il se ferme) ; le menu de Pupitre ne s'ouvre pas. | [ ] | |
| 14 | Orca+H (mode apprentissage), quelques touches, Échap ; puis Orca+I. | Les commandes d'Orca fonctionnent normalement dans Pupitre : aucune n'est captée par Pupitre. | [ ] | |
| 15 | Taper `ssh-add ~/.ssh/<clé chiffrée>` puis Entrée. Tab, puis Échap. | Orca annonce la fenêtre « Phrase de passe SSH », « boîte de dialogue », la question avec le chemin de la clé et la saisie de mot de passe ; Tab lit la case « Mémoriser dans le trousseau » (case à cocher, cochée) ; Échap ferme la fenêtre et rend le clavier au terminal. | [ ] | |
| 16 | Ctrl+Maj+O ; flèche bas ; Tab jusqu'à « Ajouter… », Entrée ; Échap deux fois. | Orca annonce « Connexions SSH », lit chaque ligne (nom, utilisateur@hôte:port) ; le formulaire « Ajouter une connexion » est annoncé, ses champs lus ; chaque Échap ramène à l'écran précédent, puis au terminal. | [ ] | |
| 17 | Taper `sleep 6` puis Entrée (intégration du shell active). | Au bout de 6 secondes, Orca dit « Commande terminée en 6 s. ». | [ ] | |
| 18 | Taper `echo un`, Entrée, `echo deux`, Entrée ; puis Ctrl+Maj+↑, et encore Ctrl+Maj+↑. | Orca dit « Commande : echo deux », puis « Commande : echo un ». | [ ] | |
| 19 | Ctrl+Maj+H. Flèche bas, Ctrl+Tab, Échap. | Orca annonce « Aide de Pupitre, boîte de dialogue », la liste « Sections de l'aide » et la première section ; flèche bas lit « Sommaire » ; Ctrl+Tab lit le texte de la section ; Échap rend le clavier au terminal. | [ ] | |
| 20 | Avec l'invite par défaut de Pupitre (sans `invite = "shell"` dans `pupitre.toml`, Starship installé) : ouvrir un onglet, Ctrl+C, puis `sleep 6`. | Orca lit une ligne d'invite qui contient « λ » (heure, charge, branche git sur la première ligne ; utilisateur@machine, dossier et « λ » sur la seconde) ; la vérification 17 donne le même résultat. | [ ] | |
| 21 | Pupitre ouvert avec un onglet : le tuer (`kill -9` de l'interface seulement, pas du fond), le relancer. Puis taper `echo reprise` et `sleep 6`. | Les onglets sont restaurés ; Orca lit la sortie de `echo reprise` et annonce « Commande terminée en 6 s. » dans l'onglet restauré. | [ ] | |
| 22 | Taper `printf '\e]52;c;QUJD\a'` puis Entrée (un programme demande une copie dans le presse-papiers). | Orca dit « Un programme a copié 3 caractères. » ; le texte « ABC » est dans le presse-papiers. | [ ] | |
| 23 | Dans l'onglet 1 : `sleep 2; printf '\e]9;fini\a'` puis Entrée, et passer tout de suite à l'onglet 2 (Alt+2). Attendre 3 s, puis Ctrl+Tab jusqu'aux onglets. | L'onglet 1 est lu « …, notification ». Aucun son, et pas plus de 3 flashs par seconde. | [ ] | |
| 24 | Ctrl+Tab jusqu'au bouton « Menu », Entrée ; flèche bas jusqu'à « Réglages… », Entrée. Puis Tab. Puis Échap. | Orca dit « Réglages de Pupitre », puis le premier champ avec son étiquette (« Police ») ; Tab lit le champ suivant (« Taille de la police ») ; Échap ferme la fenêtre et rend le clavier au terminal. | [ ] | |
| 25 | Ctrl+Tab jusqu'au bouton « Menu », Entrée ; flèche bas jusqu'à « À propos de Pupitre », Entrée. Échap. | Orca dit « À propos de Pupitre » ; la version (par exemple « 0.4.0 ») est lue en se déplaçant dans la fenêtre ; Échap ferme la fenêtre et rend le clavier au terminal (comme pour toute fenêtre ouverte par le menu). | [ ] | |
| 26 | Ctrl+Tab depuis le terminal jusqu'au bouton « + » (après les onglets). | Orca dit « Nouvel onglet bouton » (puis l'aide « Nouvel onglet (Ctrl+Maj+T) »). | [ ] | |
| 27 | Lancer un programme root (ou `sudo -i`), puis `exit` ; ouvrir une connexion SSH ; Ctrl+Tab jusqu'aux onglets. | Orca dit « Root » à l'entrée, « Fin de root » à la sortie, « Connexion SSH à utilisateur@serveur » ; le nom de l'onglet est lu avec son mode (« …, root »). | [ ] | |

## Résultat

Date : ……………… Version (commit) : ……………… Distribution / bureau : ………………

Défauts trouvés (numéro de la ligne et ce qui s'est passé) :

-
