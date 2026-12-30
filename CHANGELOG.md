# Journal des versions de Pupitre

Écrit à la main à chaque version publiée (politique : `docs/versions.md`). Les paquets d'essai
entre deux versions (`0.4.0~git…`) n'y figurent pas.

## 0.5.1 — 2026-12-30

- **Onglets nommés d'après le dossier courant** : l'étiquette donne le dernier élément du dossier
  (« pupitre »), avant le titre envoyé par le programme ; un onglet IA affiche « ✦ IA · pupitre »,
  le nom de l'assistant restant dans l'infobulle et le nom lu par Orca.
- Traduction anglaise complète de l'interface.
- Shell : marques de nushell 0.118 reconnues.

## 0.5.0 — 2026-12-27

Depuis 0.4.0 : onglet IA, gestes d'onglet et aide pour débutants.

- **Onglet IA** : un assistant lancé dans un onglet (`claude`, `codex`, `aider`, `copilot`,
  `opencode`, `qwen`, `toad`, `pi`, `nanobot`, `tiny-agents`) donne la marque « ✦ IA · nom », en
  violet, le titre de fenêtre « IA · » et les annonces d'Orca « Conversation avec… » et « Fin de
  la conversation avec… ». Le réglage `[modes] ia` ajoute d'autres assistants. Le nom est
  retrouvé même derrière un interpréteur (`env node`, `python`, `sh`).
- Onglet actif marqué d'un trait, du fond du terminal et d'un drapeau ⚑ ; symbole ADMIN ⚙.
- Bouton « × » pour fermer chaque onglet.
- Couper, et menu contextuel du terminal (clic droit, Maj+F10, touche Menu) : Couper, Copier,
  Coller, Rechercher.
- Aide : « Premiers pas » (visite guidée, schémas de la fenêtre et du tour de Ctrl+Tab),
  « Comment faire… ? » et « Petit lexique », pour qui découvre le terminal ; ligne vide entre
  les items ; lien vers l'aide depuis le README.
- Nouvelle icône, orange fluo sur gris anthracite ; « (instance de test) » dans le titre d'un
  Pupitre lancé depuis `target/`.
- Corrigé dans l'aide : symbole ADMIN (⚙), défaut de `bandeau_clavier` (`"drapeau"`), `[modes]`
  dans le tableau des réglages ; bouton « × », onglet actif et Couper décrits.

## 0.4.0 — 2026-12-13

Étape 4 : le reste de la version 1 (hors traductions).

- Onglets SSH, ADMIN et ROOT : étiquette, couleur conforme WCAG 2.2 AA et RGAA, cadre rayé pour
  ROOT, titre de la fenêtre et annonces Orca.
- Notifications : ✓, ✗ et ● sur les onglets, bulles du bureau, copie par un programme signalée
  (OSC 52, OSC 9, OSC 777).
- Disposition du clavier dans la barre d'onglets, annoncée quand elle change.
- Thèmes à contraste élevé sombre et clair (7:1).
- **Luciole Mono**, police par défaut (11 pt) : version à chasse fixe de Luciole, police conçue
  pour les personnes malvoyantes (CC-BY 4.0). Aussi fournies : B612 Mono, Atkinson Hyperlegible
  Mono, IBM Plex Mono, Nordwand Mono et Ioskeley Mono ; `pupitre polices`.
- Raccourcis modifiables (`[raccourcis]`) ; fenêtre de réglages qui garde les commentaires de
  `pupitre.toml`.
- « À propos », `pupitre -v`, bouton « + » juste après le dernier onglet.
- Corrigé : le terminal remplit toute la fenêtre (plus de bande vide dessous, même agrandie).
- Corrigé : plus de décor ROOT fugitif pendant la demande de mot de passe de `sudo`.
- Corrigé : la fenêtre Réglages ne change que la partie modifiée de `police` (une taille décimale
  ou une modification faite à la main est gardée) ; la taille avance par demi-points.
- Corrigé : le texte d'une bulle venu d'un programme ne peut plus la mettre en forme ni y glisser
  de lien (démons de notifications qui interprètent le balisage, comme celui de Xfce).
- Corrigé : la recherche de la cible d'un onglet SSH n'écrit plus dans le journal `-E` de
  l'utilisateur.
- Une police installée pendant que Pupitre tourne est prise en compte sans relire toutes les
  polices à chaque rechargement de la configuration.

## 0.1.0 — 2026-11-12

Première version empaquetée (étapes 1 à 3, et le paquet Debian).

- Terminal à onglets et fenêtres multiples, accessible avec Orca et au clavier ; les shells
  tournent dans un processus de fond et survivent à un plantage de l'interface.
- Thème sombre validé, police B612 Mono, configuration TOML rechargée à chaud, `pupitre check`.
- SSH : agent garanti, phrase de passe mémorisée dans le trousseau, connexions mémorisées
  (Ctrl+Maj+O).
- Shells détectés, intégration sans toucher aux fichiers de l'utilisateur, invite Starship ;
  fin de commande annoncée et navigation de commande en commande (OSC 133).
- Aide intégrée (Ctrl+Maj+H), traduction prête (Fluent), texte français.
- Paquet Debian (`scripts/construire-deb.sh`).
