# Aide de Pupitre

Pupitre est un terminal à onglets conçu pour être utilisable entièrement au clavier et avec
le lecteur d'écran Orca. Il fonctionne sous X11 et Wayland (XFCE, GNOME, KDE, Sway…).

Cette aide décrit tout ce que Pupitre sait faire. Les fonctions marquées **(à venir)** sont
prévues mais pas encore disponibles.

## Sommaire

Pour commencer : « Premiers pas », « Comment faire… ? » et « Petit lexique », juste après
ce sommaire.

Puis le détail de chaque fonction :

1. Démarrer

2. Raccourcis clavier

3. Onglets et fenêtres

4. Se déplacer au clavier et avec Orca

5. Copier, coller, rechercher

6. Taille du texte et plein écran

7. Messages de Pupitre

8. Connexions SSH, phrases de passe et trousseau

9. Shells et invite

10. Fin des commandes et navigation entre commandes

11. Configuration : `pupitre.toml`

12. Thèmes et couleurs

13. Polices

14. Commandes en ligne de commande

15. Si quelque chose se passe mal

16. Vie privée

17. Fichiers utilisés par Pupitre

18. Prévu plus tard

---

## Premiers pas

Cette partie est pour vous si vous n'avez jamais, ou presque, utilisé de terminal. Elle se lit
dans l'ordre, en une dizaine de minutes, Pupitre ouvert à côté pour essayer au fur et à mesure.
Si un mot vous arrête, il est expliqué dans le « Petit lexique », plus bas.

### Qu'est-ce qu'un terminal ?

Un terminal est une fenêtre où l'on donne des ordres à l'ordinateur en les écrivant, au lieu de
cliquer sur des boutons. Chaque ordre s'appelle une **commande** : vous l'écrivez, vous appuyez
sur **Entrée**, l'ordinateur l'exécute et écrit sa réponse en dessous.

Le programme qui comprend vos commandes s'appelle le **shell** (bash, zsh, fish…). Pupitre est
la fenêtre qui l'affiche : il gère les onglets, le texte, les couleurs, et rend le tout lisible
par Orca.

Rien de ce que vous tapez n'est exécuté avant que vous appuyiez sur Entrée. Tant que vous n'avez
pas appuyé, vous pouvez corriger avec Retour arrière, ou tout effacer avec Ctrl+U.

### La fenêtre de Pupitre

Schéma de la fenêtre (sa description en texte suit) :

```
[ onglet 1 ] [ onglet 2 ] [ + ]                     [ drapeau ] [ Menu ]
  (bandeau des messages, seulement quand Pupitre a quelque chose à dire)
  (barre de recherche, seulement après Ctrl+Maj+F)

  utilisateur@machine ~ λ  _
  ^ l'invite               ^ le curseur : ce que vous tapez s'écrit ici
```

De haut en bas :

1. **La barre d'onglets.** Chaque onglet est un terminal indépendant, comme les onglets d'un
   navigateur web. Juste après le dernier onglet, le bouton **+** en ouvre un nouveau. À droite,
   un drapeau indique la disposition de votre clavier, puis le bouton **Menu** donne accès à
   toutes les fonctions.

2. **Le bandeau des messages**, qui n'apparaît que lorsque Pupitre vous informe de quelque chose
   (une erreur de configuration, par exemple). Orca le lit dès son apparition.

3. **La barre de recherche**, qui n'apparaît que lorsque vous cherchez un texte.

4. **Le terminal**, qui occupe le reste. La ligne du bas commence par l'**invite** : elle
   indique que le shell attend votre commande. Avec l'invite de Pupitre, elle se termine par le
   signe **λ**.

### Votre première commande

Essayez, en appuyant sur Entrée après chaque ligne :

| Commande | Ce qu'elle fait |
|---|---|
| `pwd` | affiche le dossier où vous êtes (au départ, votre dossier personnel) |
| `ls` | liste les fichiers et dossiers de ce dossier |
| `cd Documents` | entre dans le dossier Documents |
| `cd ..` | remonte d'un dossier |
| `cd` | revient à votre dossier personnel |
| `clear` | efface l'écran (rien n'est perdu, c'est juste plus lisible) |
| `exit` | ferme l'onglet |

Pour connaître le mode d'emploi d'une commande : `man ls` (touche **q** pour quitter), ou
`ls --help`.

### Les cinq gestes à connaître

1. **Flèche haut ↑** : rappelle la commande précédente, pour la relancer ou la corriger. Flèche
   bas ↓ redescend.

2. **Tab** : complète le nom d'un fichier ou d'une commande. Tapez `cd Doc` puis Tab : le shell
   écrit `cd Documents/` pour vous.

3. **Ctrl+C** : arrête la commande en cours (une commande qui ne finit pas, par exemple).
   **Attention**, dans un terminal, Ctrl+C n'est **pas** « copier ».

4. **Ctrl+Maj+C** et **Ctrl+Maj+V** : copier et coller. Ce sont les mêmes que d'habitude,
   avec Maj en plus, parce que Ctrl+C est déjà pris par le geste précédent.

5. **q** : quitte la plupart des programmes qui affichent un texte page par page (`man`, `less`,
   `git log`…).

### Visite guidée de Pupitre

Faites chaque étape une fois : vous connaîtrez l'essentiel.

1. **Ouvrir un deuxième onglet** : Ctrl+Maj+T. Un nouvel onglet s'ouvre et devient l'onglet
   actif.

2. **Passer d'un onglet à l'autre** : Ctrl+Page précédente et Ctrl+Page suivante. Ou bien
   Alt+1 pour le premier onglet, Alt+2 pour le deuxième, etc. Orca lit le nom de l'onglet.

3. **Donner un nom à l'onglet** : double-clic sur son nom, ou Menu ▸ « Renommer l'onglet ».
   Tapez par exemple « Essais », puis Entrée.

4. **Agrandir le texte** : Ctrl+plus, plusieurs fois si besoin. Ctrl+0 revient à la taille
   normale.

5. **Chercher un mot déjà affiché** : tapez `ls`, Entrée, puis Ctrl+Maj+F et écrivez un nom de
   fichier que vous voyez. Échap ferme la recherche.

6. **Atteindre le menu sans souris** : Ctrl+Tab fait sortir le clavier du terminal et passe
   d'un élément de la fenêtre à l'autre. Continuez jusqu'à « Menu », puis Entrée. Les flèches
   parcourent le menu, Échap le ferme.

7. **Changer un réglage** : Menu ▸ « Réglages… ». Choisissez par exemple un autre thème de
   couleurs. Le changement s'applique et s'enregistre tout de suite. Échap ferme la fenêtre.

8. **Ouvrir cette aide** : Ctrl+Maj+H, à tout moment. Le champ « Rechercher dans l'aide »
   trouve une section à partir d'un mot.

9. **Fermer l'onglet** : Ctrl+Maj+W, `exit`, ou le bouton « × » de l'onglet. Si une commande tourne encore, Pupitre demande
   confirmation, et la réponse proposée par défaut est « Annuler » : vous ne perdez rien par
   erreur.

Le tour du clavier avec Ctrl+Tab (Ctrl+Maj+Tab dans l'autre sens) :

```
terminal → messages → recherche → onglets → + → Menu → terminal
```

Les messages et la recherche ne font partie du tour que lorsqu'ils sont affichés. Sur la barre
d'onglets, les flèches gauche et droite changent d'onglet.

### Ce que vous ne risquez pas

- Fermer Pupitre ou un onglet n'efface aucun fichier.

- Pupitre ne modifie jamais vos fichiers de configuration (`.bashrc` et les autres).

- Un texte collé ne s'exécute pas tout seul, dans les shells qui le permettent (bash, zsh,
  fish…) : vous gardez la main jusqu'à Entrée (section 5).

- Si la fenêtre se ferme brutalement, vos commandes continuent : relancez Pupitre, il retrouve
  vos onglets (section 15).

La vraie prudence concerne les commandes elles-mêmes : `rm` supprime des fichiers sans passer
par la corbeille, et une commande précédée de `sudo` agit avec tous les droits sur le système.
Pupitre signale ce dernier cas par la marque « ⚠ ROOT » sur l'onglet (section 3).

## Comment faire… ?

Les questions les plus courantes, avec la réponse courte et la section qui donne le détail.
Le champ « Rechercher dans l'aide » trouve aussi une question à partir d'un mot.

### Taper et lire

- **Corriger une commande déjà lancée ?** Flèche haut ↑ pour la rappeler, corrigez, Entrée.

- **Arrêter une commande qui ne finit pas ?** Ctrl+C. Si elle résiste, fermez l'onglet
  (Ctrl+Maj+W).

- **Sortir d'un programme qui occupe toute la fenêtre ?** Essayez dans l'ordre : q, Échap,
  Ctrl+C. Pour l'éditeur `vim` : Échap, puis `:q!` et Entrée. Pour `nano` : Ctrl+X.

- **Savoir quand une longue commande est finie ?** Orca l'annonce quand elle a duré 5 secondes
  ou plus, avec sa réussite ou son échec (section 10).

- **Relire une commande passée et sa réponse ?** Ctrl+Maj+↑ et Ctrl+Maj+↓ sautent de commande
  en commande, et Orca lit chacune (section 10).

- **Remonter dans le texte ?** Maj+Page précédente et Maj+Page suivante, ou la molette de la
  souris.

- **Effacer l'écran ?** `clear`, ou Ctrl+L.

### Onglets et fenêtres

- **Ouvrir un onglet ?** Ctrl+Maj+T, ou le bouton +. Une nouvelle fenêtre : Ctrl+Maj+N.

- **Changer d'onglet ?** Ctrl+Page suivante, Ctrl+Page précédente, ou Alt+1 à Alt+9.

- **Renommer un onglet ?** Double-clic sur son nom, ou Menu ▸ « Renommer l'onglet ».

- **Déplacer un onglet dans une autre fenêtre ?** Clic droit sur l'onglet ▸ « Détacher dans une
  nouvelle fenêtre » (section 3).

- **Comprendre le symbole sur un onglet ?** ✓ commande réussie, ✗ commande en échec, ● cloche
  ou notification, ⇄ connexion à un serveur, ⚠ ROOT tous les droits, ✦ IA assistant
  (sections 3 et 7).

### Copier, coller, trouver

- **Copier ?** Sélectionnez le texte, puis Ctrl+Maj+C. Un texte sélectionné à la souris est de
  toute façon déjà copié (section 5).

- **Coller ?** Ctrl+Maj+V, ou clic droit dans le terminal ▸ « Coller ».

- **Ouvrir le menu du terminal (Couper, Copier, Coller, Rechercher) au clavier ?** Maj+F10, ou la
  touche Menu du clavier.

- **Ouvrir une adresse web affichée ?** Ctrl+clic dessus.

- **Retrouver un mot affiché plus haut ?** Ctrl+Maj+F, puis Entrée pour remonter d'une
  occurrence à l'autre (section 5).

- **Retrouver une commande tapée il y a longtemps ?** Ctrl+R dans le shell, puis tapez un bout
  de la commande ; Entrée la relance, Échap abandonne.

### Mieux voir, mieux entendre

- **Agrandir le texte ?** Ctrl+plus ; réduire Ctrl+moins ; normal Ctrl+0 (section 6).

- **Changer de couleurs, ou passer en contraste élevé ?** Menu ▸ « Réglages… » ▸ thème
  « contraste-sombre » ou « contraste-clair » (section 12).

- **Changer de caractères ?** Menu ▸ « Réglages… » ▸ « Police » (section 13).

- **Occuper tout l'écran ?** F11, et F11 pour en sortir.

- **Faire taire les annonces de fin de commande ?** Réglage `annonce_fin_commande = "aucune"`
  (section 10).

- **Savoir quelle disposition de clavier est active ?** Le drapeau à droite de la barre
  d'onglets ; chaque changement est annoncé (section 4).

### Serveurs et mots de passe

- **Se connecter à un serveur ?** Ctrl+Maj+O ouvre « Connexions SSH » : choisissez le serveur,
  ou « Ajouter… » pour en décrire un nouveau (section 8).

- **Ne plus taper sa phrase de passe à chaque fois ?** Cochez « Mémoriser dans le trousseau »
  quand Pupitre la demande (section 8).

- **Savoir si je suis sur ma machine ou sur un serveur ?** L'onglet affiche ⇄ suivi du serveur,
  et Orca le dit (section 3).

### Régler Pupitre

- **Changer un réglage ?** Menu ▸ « Réglages… » pour les plus courants ; Menu ▸ « Modifier la
  configuration… » pour tous les autres (section 11).

- **Changer un raccourci ?** Section `[raccourcis]` de la configuration (section 2).

- **Utiliser un autre shell ?** Menu ▸ « Nouvel onglet avec » pour une fois, ou le réglage
  `shell` pour toujours (section 9).

- **Revenir aux réglages d'origine ?** Supprimez la ligne du réglage dans `pupitre.toml` : la
  valeur par défaut revient (section 11).

### Quand quelque chose ne va pas

- **Un message parle d'une erreur de configuration ?** Il indique la ligne fautive ; Pupitre
  continue avec les réglages précédents. Corrigez la ligne et enregistrez (section 11).

- **L'onglet dit « Le shell s'est terminé » ?** Appuyez sur Entrée pour en ouvrir un nouveau
  (section 3).

- **Pupitre s'est fermé tout seul ?** Relancez-le : il rouvre vos onglets (section 15).

- **Une commande dit « Permission non accordée » (« Permission denied ») ?** Vous n'avez pas le
  droit de faire cela avec votre compte. Ne mettez `sudo` devant que si vous savez ce que fait
  la commande.

- **Une commande dit « commande introuvable » (« command not found ») ?** Vérifiez
  l'orthographe ; sinon le programme n'est pas installé.

## Petit lexique

- **Agent SSH** : programme qui garde vos clés SSH ouvertes pendant la session, pour ne pas
  redemander la phrase de passe à chaque connexion. Pupitre en fournit toujours un.

- **Commande** : un ordre écrit, validé par Entrée. Exemples : `ls`, `cd Documents`.

- **Configuration** : vos réglages, rangés dans le fichier `~/.config/pupitre/pupitre.toml`.

- **Curseur** : le bloc qui indique où s'écrit ce que vous tapez.

- **Disposition du clavier** : la correspondance entre les touches et les lettres (AZERTY,
  BÉPO, Dvorak…).

- **Dossier courant** : le dossier « où vous êtes » ; `pwd` l'affiche, `cd` en change.

- **Dossier personnel** : votre dossier à vous, noté `~` (par exemple `~/Documents`).

- **Historique** : deux sens. L'historique du **shell** est la liste des commandes déjà
  tapées (flèche haut, Ctrl+R). L'historique du **terminal** est le texte déjà affiché, que
  l'on peut faire défiler et où cherche Ctrl+Maj+F.

- **Invite** : le début de la ligne où vous tapez ; elle montre que le shell attend une
  commande, et rappelle souvent l'utilisateur, la machine et le dossier courant.

- **Onglet** : un terminal parmi d'autres dans la même fenêtre.

- **Orca** : le lecteur d'écran du bureau Linux, qui lit à voix haute ou en braille.

- **Phrase de passe** : le mot de passe qui protège une clé SSH.

- **Programme plein écran** : un programme qui occupe toute la surface du terminal et se pilote
  avec ses propres touches (`vim`, `less`, `htop`, `mc`…).

- **Raccourci** : une combinaison de touches qui déclenche une action, comme Ctrl+Maj+T.

- **Root** : le compte qui a tous les droits sur la machine. `sudo` lance une commande en root.

- **Serveur** : un autre ordinateur, souvent distant, auquel on se connecte.

- **Shell** : le programme qui lit vos commandes et les exécute (bash, zsh, fish, nushell…).

- **SSH** : le moyen sûr de se connecter au terminal d'un autre ordinateur.

- **Starship** : le programme qui dessine l'invite de Pupitre (section 9).

- **Terminal** : la fenêtre où l'on écrit des commandes. Pupitre en est un.

- **Thème** : l'ensemble des couleurs du terminal.

- **Trousseau** : le coffre-fort à mots de passe de votre bureau (GNOME Keyring, KWallet…).

---

## 1. Démarrer

- Lancez Pupitre depuis le menu des applications (catégorie « Système »), ou tapez
  `pupitre` dans un terminal.

- Si Pupitre est déjà ouvert, le relancer ouvre simplement une nouvelle fenêtre.

- À l'ouverture, la fenêtre occupe la moitié de la largeur de l'écran. Vous pouvez ensuite la
  redimensionner librement.

- Au premier lancement, Pupitre crée son fichier de configuration commenté :
  `~/.config/pupitre/pupitre.toml`.

## 2. Raccourcis clavier

Pupitre utilise Ctrl+Maj pour ses propres raccourcis. Ctrl seul reste aux programmes :
Ctrl+C interrompt une commande, Ctrl+W efface un mot, etc. Aucun raccourci n'entre en conflit
avec ceux d'Orca.

| Action | Raccourci |
|---|---|
| Nouvel onglet | Ctrl+Maj+T |
| Fermer l'onglet | Ctrl+Maj+W |
| Nouvelle fenêtre | Ctrl+Maj+N |
| Connexions SSH | Ctrl+Maj+O |
| Copier | Ctrl+Maj+C |
| Coller | Ctrl+Maj+V |
| Rechercher dans l'historique | Ctrl+Maj+F |
| Onglet suivant | Ctrl+Page suivante |
| Onglet précédent | Ctrl+Page précédente |
| Aller à l'onglet 1 à 9 | Alt+1 … Alt+9 |
| Agrandir le texte | Ctrl+plus |
| Réduire le texte | Ctrl+moins |
| Taille normale | Ctrl+0 |
| Plein écran | F11 |
| Quitter le terminal vers l'élément suivant | Ctrl+Tab |
| Revenir à l'élément précédent | Ctrl+Maj+Tab |
| Commande précédente | Ctrl+Maj+↑ |
| Commande suivante | Ctrl+Maj+↓ |
| Ouvrir cette aide | Ctrl+Maj+H |

Les raccourcis suivent la lettre de votre disposition de clavier : Ctrl+Maj+T fonctionne là
où se trouve la lettre T, en AZERTY, BÉPO ou Dvorak. Pour Alt+1…9 et Ctrl+0, c'est la
position de la touche qui compte : la rangée des chiffres, même si elle produit d'autres
caractères sans Maj. Sur les dispositions où « + » demande Maj, Ctrl+Maj+plus fonctionne
aussi.

Touches laissées volontairement aux programmes :
- **Tab** reste au shell (complétion) ;

- **F1** et **F10** restent aux programmes (aide et sortie de mc, htop…) ;

- **Ctrl+lettre** reste aux programmes.

### Changer un raccourci

Le tableau ci-dessus donne les raccourcis par défaut. Pour en changer un, ouvrez la
configuration (menu ▸ « Modifier la configuration… ») et retirez le `#` de la
ligne voulue dans la section `[raccourcis]`, puis écrivez la nouvelle combinaison :

```toml
[raccourcis]
nouvel_onglet = "Ctrl+Maj+J"
plein_ecran = "F9"
aide = ""
```

- **Écriture** : les modificateurs `Ctrl`, `Maj`, `Alt` et `Super`, joints par `+`, puis la
  touche ; la casse et l'ordre n'ont pas d'importance (`"maj+ctrl+t"` vaut `"Ctrl+Maj+T"`).
  Les noms de touches sont ceux de ce tableau : `plus`, `moins`, `Page suivante`, `↑`, `F11`…

- **Supprimer un raccourci** : une valeur vide, `""`. L'action reste dans le menu.

- **Les clés** : `nouvel_onglet`, `fermer_onglet`, `nouvelle_fenetre`, `connexions`, `copier`,
  `coller`, `rechercher`, `onglet_suivant`, `onglet_precedent`, `plein_ecran`, `zoom_plus`,
  `zoom_moins`, `zoom_normal`, `commande_precedente`, `commande_suivante`, `aide` et `reglages` (la fenêtre de réglages, sans
  raccourci par défaut).

- **Toujours disponibles** (non modifiables, pour que le clavier mène partout) : Ctrl+Tab et
  Ctrl+Maj+Tab, Alt+1 à Alt+9, Ctrl+Page suivante et Ctrl+Page précédente.

- **Réservées aux programmes** : Tab, F1 et F10 ne peuvent pas être prises. Ctrl+lettre
  (Ctrl+C, Ctrl+D, Ctrl+Z, Ctrl+L…), Alt+lettre (Alt+B, Alt+F… de l'édition de ligne),
  Ctrl+Alt+lettre, ainsi que Ctrl+Espace et Ctrl+`[ \ ] ^ _ @`, restent au shell et aux
  programmes : Pupitre les refuse. Ajoutez Maj (Ctrl+Maj+K, Alt+Maj+B) ou utilisez Super.
  Sans Ctrl, Alt ni Super, seules les touches de fonction (F2 à F24) sont acceptées, pour ne
  pas voler la frappe au shell.

- Les raccourcis suivent la touche, comme ci-dessus : ils marchent avec votre disposition.

- **En cas d'erreur** (touche inconnue, combinaison refusée, même combinaison donnée à deux
  actions), Pupitre affiche un message avec la ligne fautive ; les actions concernées gardent
  leur raccourci par défaut et le reste de la configuration s'applique normalement.

- Le menu affiche les raccourcis en vigueur. Le changement est appliqué dès l'enregistrement.

## 3. Onglets et fenêtres

- **Ouvrir** : Ctrl+Maj+T, le bouton « + » juste après le dernier onglet (infobulle « Nouvel
  onglet », avec le raccourci en vigueur) ou menu ▸ « Nouvel onglet ». Le nouvel onglet reprend le shell de
  l'onglet actif (fish depuis un onglet fish) ; depuis une connexion SSH, ou dans une nouvelle
  fenêtre, il ouvre le shell des réglages.

- **Ouvrir avec un autre shell** : menu ▸ « Nouvel onglet avec », puis le shell voulu (voir la
  section 9).

- **Renommer** : double-clic sur le nom de l'onglet, ou clic droit ▸ « Renommer l'onglet »,
  ou menu ▸ « Renommer l'onglet ». Laisser le nom vide revient au titre automatique.

- **Titre automatique** : le titre envoyé par le programme en cours, sinon le dossier courant.

- **Réorganiser** : glisser l'onglet avec la souris.

- **Détacher dans une nouvelle fenêtre** : clic droit sur l'onglet, ou menu ▸ « Détacher dans
  une nouvelle fenêtre ». On peut aussi faire glisser l'onglet hors de la fenêtre.

- **Onglet actif** : il est marqué d'un trait épais sous son nom, d'un fond raccordé au
  terminal et du drapeau ⚑ devant le titre, pas seulement par sa couleur. Orca ne lit pas le
  drapeau : il dit déjà quel onglet est sélectionné.

- **Fermer** : Ctrl+Maj+W, ou à la souris le bouton « × » de l'onglet. Si une commande tourne encore, Pupitre demande confirmation :
  « Une commande est en cours dans cet onglet. Fermer quand même ? ». « Annuler » est le
  choix par défaut, Échap aussi annule. Fermer une fenêtre pose la même question pour
  l'ensemble de ses onglets.

- **Shell terminé** : `exit` (ou Ctrl+D) ferme l'onglet, même après une commande en échec ;
  le dernier onglet ferme la fenêtre. Si le shell s'arrête avant d'afficher son invite (erreur
  dans `.bashrc`…) ou s'il est tué, l'onglet reste ouvert avec le message « Le shell s'est
  terminé (code N). Appuyez sur Entrée pour en ouvrir un nouveau. » Pour une connexion SSH ou
  un éditeur, le message parle du programme, et Entrée ouvre un shell ; son onglet ne se ferme
  seul que si le programme se termine sans erreur (une connexion coupée garde son onglet).

- **Cloche** : quand un programme fait sonner la cloche, Pupitre ne fait aucun bruit. L'écran
  clignote brièvement (au plus 3 fois par seconde ; remplacé par un simple marqueur si le
  bureau demande de réduire les animations). Dans un onglet caché, le nom de l'onglet reçoit
  le marqueur ● et Orca le lit « titre, cloche ».

### Mode de l'onglet

Pupitre signale les onglets où une erreur coûte cher, par quatre modes. Chaque mode a un
symbole et un mot dans le nom de l'onglet ; la couleur n'est qu'un renfort, jamais le seul
signe.

| Mode | Étiquette de l'onglet | Couleur (en plus) | Quand |
|---|---|---|---|
| SSH | `⇄ utilisateur@serveur` | bleu | une connexion SSH est ouverte dans l'onglet |
| ADMIN | `⚙ ADMIN · ⇄ utilisateur@serveur` | jaune | connexion SSH avec un compte de la liste `admins` |
| ROOT | `⚠ ROOT · titre` | rouge | le shell de l'onglet, ou un programme lancé depuis lui, tourne en root (`sudo`, `su`, `doas`…), ou vous êtes root sur le serveur |
| IA | `✦ IA · Claude Code` | violet | un assistant IA est lancé dans l'onglet |

- **Cadre rayé** : en ROOT, un cadre rayé entoure le terminal de l'onglet (deux couleurs
  rayées, donc visible même sans distinguer les couleurs).

- **Titre de la fenêtre** : il commence par « ROOT · », « ADMIN · » ou « IA · » quand l'onglet
  actif est dans ce mode. Le mode SSH n'ajoute rien au titre de la fenêtre.

- **Orca** : en changeant d'onglet, Orca lit le nom avec le mode, par exemple « titre, root »
  ou « serveur-web, connexion SSH ». Dans l'onglet actif, Orca annonce aussi le changement :
  « Root » à l'entrée en root, « Fin de root » à la sortie, « Connexion SSH à
  deploy@serveur-web », « Admin ». Un changement dans un onglet caché n'est pas annoncé (son
  nom change seulement), ni pendant la reprise des onglets au démarrage.

- **Assistants IA** : Pupitre reconnaît d'emblée `claude` (Claude Code), `codex`, `aider`,
  `copilot` (GitHub Copilot), `opencode`, `qwen` (Qwen Code), `toad`, `pi`, `nanobot` et
  `tiny-agents`. La marque `✦ IA · nom` s'ajoute aux autres : `✦ IA · ⚠ ROOT · Claude Code` ;
  la couleur et le cadre sont ceux du mode le plus important (ROOT, ADMIN, SSH, puis IA).
  Orca lit « titre, conversation avec Claude Code » (le symbole ✦ n'est pas lu) et annonce
  « Conversation avec Claude Code » au lancement, « Fin de la conversation avec Claude Code »
  à la fin. Dans une connexion SSH, la marque affiche la cible SSH après « ✦ IA · » à la place
  du nom de l'assistant. Pour un autre assistant, ajoutez son nom de processus : `ia = ["mon-assistant"]`.

- **Réglages** : la section `[modes]` de `pupitre.toml`. `indiquer = false` supprime tout
  l'affichage et les annonces, marque IA comprise. `admins` liste les comptes SSH qui peuvent
  devenir root, par exemple `admins = ["deploy", "marie@serveur-web"]` : `deploy` vaut pour tout
  serveur, `marie@serveur-web` pour ce seul serveur. Les changements s'appliquent sans
  redémarrer.

Limites à connaître :

- Le root **distant** est reconnu seulement quand le titre du programme commence par `root@`
  ou quand l'invite se termine par `#`. Le mode ROOT est gardé jusqu'à une invite qui se
  termine par `$` ou `%`, ou qui commence par `utilisateur@`.

- `run0` (systemd) n'est pas détecté : le mode ROOT ne s'affiche pas.

- Seul le premier rebond SSH est connu : avec `ssh a` puis `ssh b` depuis `a`, l'onglet
  indique `a`.

- `scp`, `git push` et `ssh hôte commande` ne changent pas le mode de l'onglet.

## 4. Se déplacer au clavier et avec Orca

Tout Pupitre s'utilise au clavier.

- **Sortir du terminal** : Ctrl+Tab passe à l'élément suivant, Ctrl+Maj+Tab au précédent. Le
  tour comprend, selon ce qui est affiché : le bandeau de messages, la barre de recherche, la
  barre d'onglets, le bouton « Nouvel onglet » (+), le bouton de menu, puis le terminal.

- **Ouvrir le menu** : Ctrl+Tab jusqu'au bouton « Menu », puis Entrée.

- **Aide** : Ctrl+Maj+H, ou menu ▸ « Aide », ouvre cette aide dans une fenêtre « Aide de
  Pupitre » ; elle est comprise dans Pupitre et marche sans réseau. À gauche, la liste des
  sections et le champ « Rechercher dans l'aide » ; à droite, le texte de la section choisie,
  que vous lisez avec le curseur comme n'importe quel texte. Ctrl+Tab passe d'une zone à
  l'autre, Échap ferme la fenêtre. `pupitre aide` affiche la même aide dans le terminal.

- **À propos** : menu ▸ « À propos de Pupitre » (après « Aide ») affiche la version, le site du
  projet, la licence (GNU GPL version 3 ou toute version ultérieure) et, dans « Crédits », les
  polices fournies avec leur licence (SIL Open Font License 1.1). Une seule fenêtre ; Échap la
  ferme. `pupitre -v` (ou `--version`) affiche la version dans le terminal, par exemple
  « pupitre 0.4.0 ».

- **Orca** lit le texte du terminal, le nom des onglets, les menus, les dialogues et chaque
  message de Pupitre. Quand le focus arrive sur la barre d'onglets, Orca indique aussi les
  onglets qui signalent quelque chose (cloche, commande finie, notification).

- **Disposition du clavier** : à droite de la barre d'onglets, avant le menu, le drapeau du pays
  indique la disposition en cours, suivi de la variante quand ce n'est pas la disposition usuelle
  du pays (par exemple le drapeau français et « Dvorak » ; le drapeau seul pour l'AZERTY). Un pays
  non reconnu affiche le nom complet. Chaque changement de disposition est annoncé :
  « Disposition du clavier : French (Dvorak) », même si l'indicateur est masqué ; en revue
  d'écran, Orca lit ce même nom. L'indicateur n'est pas dans le tour de Ctrl+Tab ; le réglage
  `bandeau_clavier` choisit le drapeau (par défaut), le nom complet, un code court
  (« fr dvorak ») ou aucun affichage.

- **Dialogues** : Échap annule toujours ; le bouton par défaut est le choix sans risque.

- **Focus visible** : l'élément actif est toujours encadré.

- Les informations ne passent jamais par un seul canal : une couleur ou un symbole est
  toujours doublé d'un texte lu par Orca.

## 5. Copier, coller, rechercher

### Copier et coller
- **Copier** la sélection : Ctrl+Maj+C.

- **Coller** : Ctrl+Maj+V. Le collage est sécurisé : un texte collé ne s'exécute pas tout seul,
  même s'il contient un retour à la ligne, dans les shells qui le permettent.

- **Sélection primaire** : sélectionner du texte puis cliquer avec le bouton du milieu le
  colle, comme partout sous Linux.

- **Copie automatique** : du texte sélectionné à la souris est copié dans le presse-papiers
  dès que le bouton est relâché ; Ctrl+Maj+V le colle. Pour la désactiver :
  `copie_selection = false` dans `pupitre.toml`. La recherche ne touche pas au presse-papiers.
  Attention : un mot de passe ou un secret sélectionné à la souris est copié lui aussi, et
  d'autres applications peuvent lire le presse-papiers.

### Couper
**Couper** (menu du terminal ci-dessous) copie la sélection puis l'efface de la commande en
cours de frappe. Il ne marche que sur du texte sélectionné dans la commande tapée à l'invite,
et présent une seule fois dans cette commande ; sinon Pupitre l'annonce et ne touche à rien.

### Menu du terminal
Clic droit dans le terminal, **Maj+F10** ou la touche **Menu** du clavier ouvrent un menu :
« Couper », « Copier », « Coller », « Rechercher… ». Sous un programme qui utilise la souris,
Maj+clic droit.

### Liens
Les adresses web écrites dans le terminal sont reconnues. **Ctrl+clic** les ouvre dans votre
navigateur. Pupitre ne les ouvre jamais de lui-même.

### Rechercher dans l'historique
- Ctrl+Maj+F ouvre la barre de recherche au-dessus du terminal.

- Tapez le texte cherché ; la case « Expression régulière » permet une recherche avancée.

- **Entrée** : occurrence précédente (en remontant). **Maj+Entrée** : occurrence suivante.
  Les boutons « Précédent » et « Suivant » font la même chose.

- **Échap** ferme la recherche et revient au terminal.

- Une expression régulière incorrecte est signalée dans l'infobulle du champ.

### Historique
Chaque onglet garde les 10 000 dernières lignes, uniquement en mémoire (réglable par
`historique_lignes`). Rien n'est écrit sur le disque.

## 6. Taille du texte et plein écran

- **Ctrl+plus** agrandit, **Ctrl+moins** réduit, **Ctrl+0** revient à la taille normale.
  Également dans le menu.

- Le zoom va jusqu'à 200 % par défaut (réglable jusqu'à 500 % avec `zoom_max_pourcent`).

- **F11** passe en plein écran et en sort.

## 7. Messages de Pupitre

Les messages s'affichent dans un bandeau entre la barre d'onglets et le terminal. Chaque
message est lu par Orca dès son apparition.

- Un message **temporaire** disparaît seul après quelques secondes.

- Un message **persistant** (par exemple une erreur de configuration) reste jusqu'à ce que le
  problème soit corrigé, ou jusqu'à ce que vous le fermiez avec son bouton « Fermer ce
  message ».

- Pour y accéder au clavier : Ctrl+Tab depuis le terminal.

### Notifications : onglets, bulles du bureau, copies

Pupitre ne fait jamais de bruit. Chaque événement est signalé par un texte lu par Orca, jamais
par un seul canal : une bulle du bureau est toujours doublée d'un indicateur sur l'onglet.

- **Commande finie** dans un onglet caché (ou dans une fenêtre qui n'est pas active) : l'onglet
  reçoit ✓ (commande réussie) ou ✗ (commande en échec). Orca lit le nom de l'onglet suivi de
  « , commande réussie » ou « , commande en échec ». Si aucune fenêtre de Pupitre n'est
  active et que la commande a duré plus de 10 secondes, une bulle du bureau s'y ajoute.

- **Notification d'un programme** (séquences OSC 9 et OSC 777, utilisées par certains outils) :
  l'onglet reçoit ● (« , notification » pour Orca) et une bulle du bureau est envoyée, avec le
  titre donné par le programme, sinon le nom de l'onglet. Cliquer sur la bulle montre la
  fenêtre et l'onglet.

- **Cloche** : ● sur l'onglet caché, sans bulle.

- **Copie par un programme** (séquence OSC 52) : le texte est mis dans le presse-papiers et le
  bandeau annonce, pendant 3 secondes, « Un programme a copié N caractères. » La lecture du
  presse-papiers par un programme n'est jamais permise.

- Un indicateur disparaît quand l'onglet devient actif (ou à la frappe suivante). Une même
  bulle d'onglet ne se répète pas plus d'une fois toutes les 10 secondes, et le mode « Ne pas
  déranger » du bureau est toujours respecté.

- Chaque case se règle dans la section `[notifications]` de `pupitre.toml` (voir section 11).
  Une case d'indicateur (`fin_commande_onglet`, `programme_onglet`) à `false` ne coupe
  l'indicateur que si aucune bulle ne part : quand une bulle part, l'onglet reçoit toujours son
  indicateur.

- **Claude Code** : sur un terminal qu'il ne connaît pas, Claude Code n'envoie de notification
  que si l'on choisit, dans son réglage du canal de notification, `iterm2` ou `ghostty`. Pupitre
  comprend ces deux canaux (OSC 9) ; ce choix se fait dans Claude Code, pas dans Pupitre.

## 8. Connexions SSH, phrases de passe et trousseau

### La fenêtre « Connexions SSH »
Ctrl+Maj+O, ou menu ▸ « Connexions SSH… ».

La liste montre d'abord les connexions enregistrées dans Pupitre, puis les serveurs décrits
dans votre `~/.ssh/config` (en lecture seule : Pupitre ne modifie jamais ce fichier).

- **Se connecter** (ou Entrée sur une ligne) : ouvre un nouvel onglet qui lance `ssh` vers ce
  serveur. Pupitre utilise OpenSSH tel quel.

- **Ajouter…** : nom, hôte, utilisateur (facultatif), port (facultatif), clé (facultatif).

- **Modifier…** et **Supprimer** : seulement pour les connexions enregistrées dans Pupitre.
  La suppression demande confirmation.

- **Fermer** ou Échap ferme la fenêtre.

Les connexions sont enregistrées dans `~/.config/pupitre/connexions.toml`. Ce fichier peut aussi
être modifié à la main :

```toml
[[connexion]]
nom = "Serveur du bureau"
hote = "serveur.exemple.org"
utilisateur = "moi"
port = 2222
cle = "~/.ssh/id_ed25519"
```

Un hôte ou un utilisateur ne peut pas commencer par « - » ni contenir d'espace : c'est une
protection contre les options cachées.

### L'agent SSH
Dans Pupitre, un agent SSH est toujours disponible : Pupitre utilise celui de votre session
s'il fonctionne, sinon il retrouve un agent à vous déjà en marche, sinon il en lance un. Tous
les shells de Pupitre en profitent, `git` compris. L'environnement de votre bureau n'est
jamais modifié : un `git` lancé hors de Pupitre n'est pas concerné.

Si aucun agent n'est possible, Pupitre l'indique : « Agent SSH indisponible : les phrases de
passe seront demandées à chaque connexion. »

### Les phrases de passe
Quand une clé SSH demande sa phrase de passe (par `ssh`, `git fetch`, `git push`…), Pupitre
ouvre une petite fenêtre accessible au lieu de la question en anglais dans le terminal.

- Tapez la phrase, puis Entrée ou « Valider ».

- La case **« Mémoriser dans le trousseau »** est cochée quand un trousseau est disponible.
  La phrase est alors rangée dans le trousseau de votre bureau (GNOME Keyring, KWallet… via le
  Secret Service), jamais dans un fichier. Les fois suivantes, la clé est chargée toute seule
  dans l'agent : plus aucune question.

- Échap refuse, sans rien mémoriser.

- Une phrase incorrecte est redemandée : « Phrase incorrecte. … ».

Messages possibles :
- « Trousseau verrouillé : la phrase ne peut pas être mémorisée. » — déverrouillez votre
  trousseau (en général à l'ouverture de session) ;

- « Aucun trousseau disponible : la phrase sera demandée à chaque fois. » ;

- « Le trousseau ne répond pas pour l'instant : la phrase ne peut pas être mémorisée cette
  fois. » — la connexion fonctionne, la phrase sera redemandée la prochaine fois ;

- « La phrase de passe mémorisée pour … ne fonctionne plus ; elle a été oubliée. Elle sera
  redemandée. » — par exemple après un changement de phrase de passe.

Pour faire oublier une phrase mémorisée : ouvrez le gestionnaire de votre trousseau
(« Mots de passe et clés » / Seahorse sous GNOME et XFCE, KWalletManager sous KDE) et supprimez
l'entrée « Pupitre — phrase de passe de … ».

### Autres questions de SSH
- **Serveur inconnu** : à la première connexion, OpenSSH demande si vous faites confiance au
  serveur. Pupitre affiche la question avec l'empreinte ; choisissez « Faire confiance et se
  connecter » ou « Refuser ». La vérification reste celle d'OpenSSH.

- **Confirmer l'usage de la clé** : pour une clé ajoutée avec confirmation, « Autoriser » ou
  « Refuser ».

- **Autres questions** (mot de passe d'un serveur, identifiant git en HTTPS…) : une fenêtre
  « Question de SSH » avec un champ de saisie.

## 9. Shells et invite

- **Shell utilisé** : par défaut, votre shell de connexion. Le réglage `shell` permet d'en
  choisir un autre (`shell = "fish"`).

- **Menu « Nouvel onglet avec »** : liste les shells installés, ainsi que les commandes que
  vous déclarez vous-même (section `[[shells]]` de `pupitre.toml`).

- **Shells pris en charge** :

  - complètement : bash, zsh, fish, nushell (invite, fin de commande, dossier courant) ;

  - invite seulement : elvish, xonsh, tcsh, ion, PowerShell ;

  - tout autre shell : lancé tel quel.

- **Vos fichiers ne sont jamais modifiés** : `~/.bashrc`, `~/.zshrc`, la configuration de fish
  et de nushell restent intacts. Pupitre les charge d'abord, puis ajoute son intégration.

- **Invite** : si Starship est installé (`sudo apt install starship`), Pupitre affiche son
  invite sur deux lignes :

  ```
  14:02:37 charge 0.42 git:main Δ●○
  ⌁⌁⌁utilisateur@machine ~/Projets/pupitre λ
  ```

  Première ligne : heure, charge de la machine, branche git et son état (Δ modifié,
  ● indexé, ○ non suivi). Deuxième ligne : ⌁⌁⌁ si vous êtes connecté par SSH, ⚙⚙⚙ sur un
  serveur de production, puis utilisateur, machine, dossier et le symbole λ (rouge si la
  commande précédente a échoué, sauf avec elvish ; `#` pour root, `»` en SSH).
- **Modifier l'invite** : éditez `~/.config/pupitre/starship.toml`, au format de Starship.
  Ce fichier est créé au premier lancement et n'est jamais écrasé. Votre
  `~/.config/starship.toml` n'est pas utilisé par Pupitre, ce qui laisse intacts vos autres
  terminaux. Utilisez des noms de couleurs (`green`, `red`, `blue`…) pour que l'invite suive
  le thème et garde un bon contraste.

- **Garder votre propre invite** : `invite = "shell"` dans `pupitre.toml`.

- **Sans Starship**, chaque shell garde votre invite habituelle ; un message unique indique
  comment installer Starship.

- **Shell absent** : l'onglet s'ouvre avec votre shell de connexion et un message donne la
  commande d'installation, par exemple « sudo apt install fish ».

## 10. Fin des commandes et navigation entre commandes

Ces fonctions marchent avec bash, zsh, fish et nushell.

### Annonce de la fin d'une commande
Quand une commande dure **5 secondes ou plus**, Orca annonce sa fin et son résultat :
- « Commande terminée en 12 s. » si elle a réussi ;

- « Commande en échec, code 2, en 12 s. » si elle a échoué ;

- au-delà d'une minute : « … en 2 min 5 s » (« en 2 min » pile) ;

- si le shell ne donne pas la durée : « Commande terminée. » ou « Commande en échec, code 2. »
  (avec le réglage `"toutes"` seulement : sans durée, une commande n'est jamais « longue ») ;

- avec `"toutes"`, une commande de moins d'une seconde : « Commande terminée en moins d'une
  seconde. »

Les commandes plus courtes (`ls`, `cd`…) ne sont pas annoncées : Orca lit déjà ce qu'elles
affichent, et une annonce après chaque commande deviendrait pénible.

Réglage `annonce_fin_commande` dans `pupitre.toml` :
- `"longues"` (par défaut) : commandes de 5 secondes ou plus ;

- `"toutes"` : chaque commande ;

- `"aucune"` : jamais.

Pas d'annonce pour une commande qui se termine dans un onglet caché ou dans une fenêtre qui
n'est pas la fenêtre active, ni pour les commandes déjà terminées quand Pupitre est rouvert
après un incident. L'annonce est « polie » : Orca la dit sans couper ce qu'il est en train de
lire.

### Passer d'une commande à l'autre
- **Ctrl+Maj+↑** : commande précédente. **Ctrl+Maj+↓** : commande suivante.

- Le terminal défile pour mettre la ligne de l'invite de la commande en haut, et Orca lit :
  « Commande : git fetch », suivi de « , en échec, code 1 » si elle a échoué. Le texte lu est
  celui que vous avez tapé, sans l'invite. Si le shell ne signale pas où finit l'invite, la
  ligne entière est lue, invite comprise. Une commande vide est annoncée « Commande vide. »

- Au bout de la liste : « Aucune commande avant. » ou « Aucune commande après. »

- La navigation vise les commandes déjà lancées, pas l'invite du bas, où vous êtes déjà ; une
  commande sortie de l'historique du terminal (voir `historique_lignes`) est oubliée. Les
  commandes restent retrouvées après un changement de largeur de la fenêtre ou de taille du
  texte.

- Quand un programme plein écran est affiché (`vim`, `less`, `htop`, `mc`…), Ctrl+Maj+↑ et
  Ctrl+Maj+↓ n'envoient rien au programme et Orca annonce « Navigation indisponible pendant
  un programme plein écran. » Quittez le programme pour naviguer de nouveau.

- Si un programme est en train d'écrire au moment de la touche, la navigation attend un
  instant (au plus une seconde) un endroit sûr de sa sortie. Si elle ne peut pas se faire
  (par exemple un programme laisse une séquence de contrôle inachevée), Orca annonce
  « Navigation impossible pour l'instant. » : réessayez un peu plus tard.

- Un redimensionnement de la fenêtre ou un changement de taille du texte retient l'affichage
  de la sortie des programmes environ 200 millisecondes après la fin du zoom ou du
  redimensionnement (jusqu'à 2 secondes pendant un redimensionnement continu), le temps de
  retrouver les lignes des commandes ; rien n'est perdu.

- Après une reprise (Pupitre rouvert), les commandes déjà faites servent à la navigation,
  mais seulement celles que le processus de fond a retenues ; si une commande manque, la
  navigation passe simplement à la voisine.

- Les flèches seules (↑ et ↓) restent au shell et aux programmes : dans le shell, elles
  rappellent les commandes déjà tapées ; dans `less`, `htop`, `vim`…, elles déplacent le
  curseur.

## 11. Configuration : `pupitre.toml`

Le fichier `~/.config/pupitre/pupitre.toml` est créé au premier lancement, avec un commentaire
pour chaque réglage. Il se modifie avec n'importe quel éditeur de texte.

**Menu ▸ « Réglages… »** ouvre la fenêtre « Réglages de Pupitre » : police et
taille, thème, shell, invite, annonce de fin de commande, copie à la sélection, bandeau du
clavier et les six cases de notifications. Chaque champ a son étiquette ; Tab suit l'ordre de
l'écran ; Échap ferme la fenêtre. Chaque changement est enregistré aussitôt dans `pupitre.toml`
(message « Enregistré. ») et appliqué à toutes les fenêtres, sans toucher à vos commentaires, à
l'ordre des clés ni aux clés que la fenêtre ne connaît pas ; l'ancien contenu est gardé dans
`pupitre.toml.bak`. Si le fichier contient une erreur, la fenêtre s'ouvre en lecture seule et
vous demande de la corriger d'abord : elle n'écrase jamais un fichier invalide. Les raccourcis
se changent dans le fichier (section `[raccourcis]`, clé `reglages` pour ouvrir cette fenêtre).
Le bouton « Ouvrir le fichier de configuration… », en bas de la fenêtre, ouvre `pupitre.toml`
dans votre éditeur, y compris pour corriger une erreur.

**Le menu** ouvre aussi directement les fichiers dans votre éditeur de texte :
« Modifier la configuration… » (`pupitre.toml`), « Modifier l'invite… » (`starship.toml`),
« Modifier les connexions… » (`connexions.toml`). Si aucune application n'est associée aux
fichiers `.toml` sur votre système, Pupitre prend votre éditeur de texte par défaut (celui des
fichiers `.txt`), sans vous demander lequel utiliser. Un fichier absent est d'abord créé, avec des
commentaires en français ; un fichier existant n'est jamais modifié. Pupitre annonce « Les
modifications s'appliquent dès l'enregistrement ». Si aucun éditeur ne s'ouvre, Pupitre affiche
un message avec le chemin complet du fichier, à ouvrir vous-même.

- **Pas besoin de redémarrer** : chaque enregistrement est appliqué aussitôt à toutes les
  fenêtres.

- **En cas d'erreur**, Pupitre garde la configuration précédente et affiche un message avec la
  ligne fautive et la raison. Il ne plante jamais à cause du fichier.

- Supprimer une ligne revient à la valeur par défaut.

- `pupitre check` vérifie le fichier sans ouvrir de fenêtre.

| Réglage | Par défaut | Valeurs |
|---|---|---|
| `police` | `"Luciole Mono 11"` | nom de police et taille, ex. `"Iosevka 13"` |
| `theme` | `"systeme"` | `"systeme"`, `"sombre"`, `"clair"`, `"contraste-sombre"`, `"contraste-clair"`, ou chemin d'un fichier de thème |
| `curseur_clignote` | `false` | `true` ou `false` |
| `historique_lignes` | `10000` | de 0 à 1 000 000 |
| `zoom_max_pourcent` | `200` | de 100 à 500 |
| `shell` | `""` (shell de connexion) | nom ou chemin, ex. `"fish"` |
| `invite` | `"starship"` | `"starship"` ou `"shell"` |
| `annonce_fin_commande` | `"longues"` | `"longues"`, `"toutes"`, `"aucune"` |
| `copie_selection` | `true` | `true` ou `false` |
| `bandeau_clavier` | `"drapeau"` | `"drapeau"`, `"nom"`, `"code"` ou `"masque"` |
| `[notifications]` | tout à `true` | voir ci-dessous |
| `[modes]` | `indiquer = true`, listes vides | `indiquer`, `admins`, `ia` : voir « Mode de l'onglet » (section 3) |
| `[raccourcis]` | aucun changement | voir « Changer un raccourci » (section 2) |
| `langue` (à venir) | `""` (langue du système) | `"fr"`, `"en"`, `"es"`, `"it"`, `"de"`, `"nl"` ; appliqué au prochain lancement |

La section `[notifications]` a six cases, chacune `true` (oui, par défaut) ou `false` (non) :

| Clé | Effet |
|---|---|
| `fin_commande_onglet` | ✓ ou ✗ sur l'onglet quand une commande finit dans un onglet non affiché (posé aussi, même à `false`, quand une bulle part) |
| `fin_commande_bulle` | bulle du bureau pour une commande de plus de 10 s finie quand aucune fenêtre n'est active |
| `programme_onglet` | ● sur l'onglet pour la notification d'un programme (posé aussi, même à `false`, quand une bulle part) |
| `programme_bulle` | bulle du bureau pour la notification d'un programme |
| `presse_papiers` | accepter (et signaler) les copies demandées par un programme ; à `false`, elles sont refusées |
| `cloche_onglet` | ● sur l'onglet non affiché où la cloche a sonné |

Exemple de shells déclarés (le premier élément de `commande` est le programme, sans `-` au
début) :

```toml
[[shells]]
nom = "Serveur"
commande = ["ssh", "serveur"]
```

Le curseur est un bloc, fixe par défaut. S'il est réglé pour clignoter, il reste fixe quand le
bureau demande de réduire les animations.

## 12. Thèmes et couleurs

- `theme = "systeme"` suit le réglage clair ou sombre de votre bureau, en direct.

- `"sombre"` : thème sombre (Catppuccin Mocha ajusté). `"clair"` : thème clair (Catppuccin
  Latte ajusté).

- `"contraste-sombre"` et `"contraste-clair"` : thèmes à **contraste élevé**. Le texte et les
  16 couleurs atteignent au moins 7:1 (niveau WCAG AAA). Fond gris très foncé (`#2a2a2a`) ou
  gris très clair (`#f5f5f5`), plus doux que le noir ou le blanc purs. On peut aussi les
  choisir dans la fenêtre de réglages.

- **Contraste garanti** : les 16 couleurs de chaque thème atteignent au moins 4,5:1 (niveau
  WCAG AA, exigé par le RGAA) sur leur fond, 7:1 pour les thèmes à contraste élevé.

- **Texte atténué** : si un programme demande du texte atténué et que cela ferait passer le
  contraste sous 4,5:1, Pupitre l'affiche dans sa couleur normale.

### Créer son thème
Créez un fichier, par exemple `~/.config/pupitre/themes/mon-theme.toml`, puis indiquez son
chemin : `theme = "~/.config/pupitre/themes/mon-theme.toml"`. Tout est facultatif : le thème
part d'un thème intégré et ne change que ce que vous indiquez.

```toml
nom = "mon thème"          # sinon : nom du fichier
base = "sombre"            # ou "clair", "contraste-sombre", "contraste-clair"
minimum = 7                # contraste minimum vérifié (4,5 au moins ; sinon celui de la base)
fond = "#1e1e2e"
texte = "#cdd6f4"
curseur = "#f5e0dc"
selection_fond = "#45475a"
selection_texte = "#cdd6f4"
palette = ["#...", …]      # exactement 16 couleurs
[couleurs]                 # ou couleur par couleur
8 = "#8a8ea6"
[roles]                    # usage d'une couleur : "texte", "fond", "texte et fond"
7 = "fond"
```

Le thème est relu à chaque enregistrement. Pupitre vérifie son contraste : un problème donne
un avertissement précis (couleurs, contraste obtenu, minimum), mais le thème est quand même
appliqué. `pupitre check --theme CHEMIN` fait la même vérification sans ouvrir de fenêtre.

## 13. Polices

- Par défaut : **Luciole Mono**, 11 points, fournie avec Pupitre. C'est une version à chasse
  fixe de Luciole, police dessinée pour les personnes malvoyantes par Laurent Bourcellier et
  Jonathan Perez ; licence Creative Commons Attribution 4.0.

- Aussi fournie : **B612 Mono** (`police = "B612 Mono 11"`), l'ancienne police par défaut.

- Aussi fournie : **Atkinson Hyperlegible Mono**, dessinée pour les personnes malvoyantes :
  `police = "Atkinson Hyperlegible Mono 12"`.

- Également fournies : **IBM Plex Mono** (`police = "IBM Plex Mono 12"`), **Nordwand Mono**
  (`police = "Nordwand Mono 12"`) et **Ioskeley Mono** (`police = "Ioskeley Mono 12"`), chacune
  en normal, gras, italique et gras italique, sous licence SIL OFL 1.1.

- `pupitre polices` liste, une par ligne, les polices à chasse fixe utilisables ; celles qui
  viennent avec Pupitre sont suivies de « (fournie avec Pupitre) ».

- Toute police à chasse fixe installée sur votre système peut servir : indiquez son nom et sa
  taille dans `police`, par exemple `police = "Iosevka 13"`. Une police installée pendant que
  Pupitre est ouvert est prise en compte sans redémarrer.

- Si la police demandée est introuvable : « Police « … » introuvable : Luciole Mono utilisée. »

- Pupitre ne télécharge jamais de police.

## 14. Commandes en ligne de commande

| Commande | Effet |
|---|---|
| `pupitre` | ouvre une fenêtre (dans le Pupitre déjà lancé s'il y en a un) |
| `pupitre check` | vérifie la configuration et le contraste des thèmes |
| `pupitre check --theme CHEMIN` | vérifie un fichier de thème |
| `pupitre aide`, `pupitre help` | affiche cette aide complète dans le terminal |
| `pupitre --help`, `pupitre -h` | affiche le résumé des commandes |
| `pupitre -v`, `pupitre --version` | affiche la version (« pupitre 0.4.0 ») |
| `pupitre polices` | liste les polices à chasse fixe utilisables, celles fournies avec Pupitre étant marquées |
| `pupitre shells` | liste les shells installés, leur niveau de prise en charge, et la commande d'installation de ceux qui manquent |

Codes de sortie de `pupitre check` : 0 aucun problème, 1 problème trouvé, 2 commande mal
formée.

## 15. Si quelque chose se passe mal

Pupitre est fait de deux programmes : la fenêtre (`pupitre`) et un processus de fond
(`pupitre-fond`) qui fait tourner les shells.

- **Si la fenêtre plante**, vos shells continuent de tourner. Relancez Pupitre : il rouvre
  vos fenêtres et onglets et réaffiche leur contenu récent.

- **Si le processus de fond s'arrête**, les shells ouverts sont perdus. Pupitre l'indique —
  « Le processus de fond s'est arrêté : les shells ouverts sont perdus. » — et propose le
  bouton « Ouvrir un nouveau terminal ».

- **Le shell ne démarre pas** : « Le shell n'a pas pu être lancé : … », avec la raison.

- **Configuration ou thème invalide** : la configuration précédente est gardée, la ligne
  fautive est indiquée.

- Après un redémarrage de l'ordinateur, Pupitre repart de zéro : rien n'est gardé sur le
  disque.

## 16. Vie privée

- Pupitre ne se connecte jamais à Internet de lui-même : pas de statistiques, pas de
  vérification de mise à jour, pas de rapport de plantage.

- L'historique des terminaux et les sessions ne sont jamais écrits sur le disque.

- Les phrases de passe ne sont jamais écrites en clair : seulement dans le trousseau, et
  seulement si vous l'avez demandé.

- Les liens ne s'ouvrent que sur votre Ctrl+clic.

## 17. Fichiers utilisés par Pupitre

| Fichier | Rôle |
|---|---|
| `~/.config/pupitre/pupitre.toml` | configuration |
| `~/.config/pupitre/connexions.toml` | connexions SSH enregistrées dans Pupitre |
| `~/.config/pupitre/themes/*.toml` | vos thèmes (emplacement conseillé) |
| `~/.config/pupitre/starship.toml` | invite |
| `~/.ssh/config` | lu seulement, jamais modifié |
| `/run/user/<numéro>/pupitre/` | communication entre la fenêtre et le processus de fond (effacé à l'arrêt) |

Les fichiers de configuration sont enregistrés de façon sûre : une coupure pendant
l'enregistrement ne laisse jamais un fichier à moitié écrit.

## 18. Prévu plus tard

- Pupitre en anglais, espagnol, italien, allemand et néerlandais, selon la langue du système.
