# Pupitre — feuille de route

*État au 2026-12-13. Rassemble ce qui est prévu pour toutes les versions, d'après la conception
(`docs/conception/2026-10-25-pupitre-conception.md`), les plans des étapes (`docs/plans/`), les
vérifications (`docs/verifications/`) et les demandes du porteur. En cas de désaccord, la
conception et les plans font foi.*

Légende : ✅ fait · 🔶 en cours · ⏳ prévu · ❓ décision du porteur attendue

---

## Version 1

### Étape 1 — Terminal à onglets accessible et robuste ✅

- Architecture à deux processus : `pupitre` (interface) et `pupitre-fond` (shells, PTY, tampon de
  relecture) ; les shells survivent à un plantage de l'interface.
- Onglets, plusieurs fenêtres, accessibilité Orca et clavier.
- Thème sombre validé, police B612 Mono, configuration TOML avec rechargement à chaud et
  vérificateur de contraste (`pupitre check`).
- Taille d'ouverture au nombre d'or (50 % de la largeur de l'écran).

### Étape 2 — SSH ✅

- Agent SSH garanti dans Pupitre (réutilisé ou lancé), sans toucher à l'environnement du bureau.
- Fenêtre de phrase de passe (`pupitre-askpass`), mémorisation dans le trousseau du système.
- Connexions mémorisées (`~/.ssh/config` en lecture seule + `connexions.toml`), Ctrl+Maj+O.

### Étape 3 — Shells et invite ✅

- Détection des shells, trois niveaux de prise en charge, menu « nouveau terminal avec… ».
- Intégration sans toucher aux fichiers de l'utilisateur ; invite Starship.
- OSC 133 : fin de commande annoncée, navigation de commande en commande.
- Aide intégrée (Ctrl+Maj+H), entrée de menu ouvrant les fichiers de configuration.
- Système de traduction (Fluent) en place, texte français.
- `exit` ferme l'onglet, le dernier ferme la fenêtre.
- Paquet `.deb` (avancé depuis l'étape 4).

### Étape 4 — Le reste de la version 1 🔶

Branche `worktree-etape4-plan`, non fusionnée dans `main`.

| Tâche | Contenu | État |
|---|---|---|
| 1 | Le fond reconnaît OSC 52 (écriture), OSC 9 et OSC 777 — protocole v4 | ✅ |
| 2 | Notifications : ✓ / ✗ / ● sur les onglets, bulles du bureau, copie par un programme signalée | ✅ (bulle à vérifier chez le porteur) |
| 3 | Indicateur de disposition du clavier, annoncé ; désormais dans la barre d'onglets, en drapeau | ✅ |
| 4 | Thèmes à contraste élevé sombre (fond `#2a2a2a`) et clair (fond `#f5f5f5`), 7:1 | ✅ |
| 5 | Polices IBM Plex Mono, Nordwand Mono, Ioskeley Mono ; `pupitre polices` | ✅ |
| 6 | Raccourcis modifiables (`[raccourcis]`) | ✅ |
| 7 | « À propos », `pupitre -v`, bouton « + » (nouvel onglet) | ✅ |
| 8 | Fenêtre de réglages (écrit `pupitre.toml` en gardant ses commentaires) | ✅ |
| 9 | Restes de l'étape 3 : M7 (recherche des shells hors du fil GTK), N4 (double Entrée) | ✅ |
| 10 | Orca 27/27, isolement conforme, VM Sway / GNOME / KDE (2026-12-13) | ✅ |
| 11 | Vérification de fin d'étape (`docs/verifications/etape-4.md`) | ✅ |

**Reste à faire pour clore l'étape 4**

- ✅ Essai sur le poste du porteur : 7 vérifications sur 7 (2026-11-27).
- ✅ Bande vide sous le terminal (2026-12-09) : le cadre du terminal ne s'étendait pas en
  hauteur, le terminal restait à 24 lignes même fenêtre agrandie. Corrigé, test
  `terminal_remplit_la_page_agrandie`. Dernière ligne de nano coupée : même cause, vérifié
  chez le porteur le même jour.
- ✅ VM (2026-12-13) : Sway 16/16 + 1 sans objet, GNOME 17/17, KDE 17/17.
- ✅ Relecture finale indépendante et relecture des corrections (2026-12-12) ; corrections faites
  (`ssh -G`, Réglages, fontconfig, balisage des bulles) ; Orca 27/27 (l'échec 25 venait du
  scénario).
- ✅ Luciole Mono police par défaut (décidé par le porteur le 2026-12-12).
- ✅ `docs/verifications/etape-4.md`, plan coché, `suivi-tokens.md` (2026-12-13).
- ⏳ Publier `0.4.0` (`docs/versions.md` : `CHANGELOG.md` daté, étiquette `v0.4.0`).
- ⏳ Fusion dans `main` (en intégrant `ddd8422`), paquet reconstruit et réinstallé ; envoi au
  dépôt distant seulement sur demande.

**Décidé par le porteur le 2026-11-27, fait dans l'étape 4** ✅

- ✅ Menu : ignorer le pointeur tant qu'il n'a pas bougé (la souris posée sur le menu à son
  ouverture ne doit plus déplacer le focus).
- ✅ Orca muet au lancement : attendre l'inscription auprès du système d'accessibilité, puis
  annoncer la fenêtre.
- ✅ Bouton « Ouvrir le fichier de configuration… » dans la fenêtre Réglages.
- ✅ Bouton « + » placé juste à droite du dernier onglet (comme dans un navigateur).
- ✅ **Indication de mode par onglet** (voir « Versions ultérieures », avancée dans l'étape 4) :
  root local, SSH et admin, sur quatre canaux ; codée, mesurée (aucun écart significatif au repos ni
  avec élévateur, 0,07 point au plus ; mesure du flux non concluante) et vérifiée par les suites (`docs/verifications/etape-4.md`).
  ✅ Vérifiée chez le porteur le 2026-12-09 (7 points sur 8 ; reste le coût processeur au passage).
- ✅ Fenêtre « À propos » : version et licence sur une ligne, texte complet de la licence.

### Depuis 0.5.0 (0.5.1 publiée le 2026-12-30 ; version de travail 0.5.2) 🔶

- ✅ Bouton « × » sur chaque onglet (`f31bea1`) ; « (instance de test) » dans le titre d'un
  binaire de `target/` (`9a4d7c2`) ; icône orange fluo sur gris (`7281ebf`).
- ✅ Onglet actif : trait, fond du terminal et drapeau ⚑ ; symbole ADMIN ⚙ (`fa29f2d`).
- ✅ Couper et menu contextuel du terminal (`94c9c48`). Refus si le texte sélectionné figure
  plusieurs fois dans la commande (VTE ne donne pas les bornes de la sélection).
- ✅ **Onglet IA** (branche `onglet-ia`, non fusionnée) : marque « ✦ IA · nom » violette, table
  d'assistants fournie, réglage `[modes] ia`, annonces d'Orca « Conversation avec… » ; aide à jour
  (`docs/conception/2026-12-23-onglet-ia.md`). Vérification Orca 28 (faux `claude`) écrite et
  réussie ; passe complète 28/28 le 2026-12-23 (une autre passe le même jour : la 15 a échoué
  une fois, réussie seule).
- ✅ Onglets nommés d'après le dossier courant (OSC 7) avant le titre du programme, onglet IA
  compris (« ✦ IA · pupitre ») ; publié en 0.5.1 le 2026-12-30.

**À faire, au 2026-12-23** (vérifié : `gui_clavier` sous X11 et tests unitaires de `pupitre`
pour Couper ; `gui_mode` et `gui_onglets` sous X11 pour l'onglet actif ; `gui_mode` 15/15 sous
X11 et sous Wayland pour l'onglet IA ; suites X11 complètes, voir ci-dessous)

- ⏳ Couper sous Wayland (`gui_clavier`).
- ⏳ Couper sur une sélection faite par Rechercher (seule voie de sélection au clavier et avec
  Orca) : à essayer, et ajouter un test si cela marche.
- ⏳ Annonces d'Orca : refus de Couper (« Couper ne marche que… »), menu contextuel du terminal,
  onglet actif (le drapeau ⚑ ne doit pas être lu) ; essais automatisés (`scripts/test-orca.sh`).
- ⏳ Suites complètes `scripts/test-x11.sh` : au 2026-12-23 sur `onglet-ia`, tout passe sauf
  `nushell::marques_d_une_commande` (voir ci-dessous) ; les essais du client attendaient encore
  le protocole 5 (corrigé, 11/11). Les essais de documentation (`--doc`) ont échoué une fois dans
  la suite complète (« can't find crate »), réussis seuls. `scripts/test-wayland.sh` complète non
  lancée ; `gui_mode` seul passe sous Wayland (15/15), onglet IA compris.
- ⏳ Échec antérieur à la branche : `nushell::marques_d_une_commande`
  (`crates/shell/tests/integration_reelle.rs:474`), avec nu 0.118.0, constaté le 2026-12-23 ; il
  échoue aussi sur `main` (`b151b51`). À examiner à part (bannière de nu dans la sortie ?).
- ⏳ Orca 15 (fenêtre « Phrase de passe SSH ») : instable, échec une fois sur quatre passes
  complètes le 2026-12-23, réussie seule à chaque fois ; cause non cherchée.
- ⏳ Onglet IA : essai réel chez le porteur avec les vrais assistants (`claude`, `codex`, `qwen`…),
  et coût processeur de la lecture du programme au premier plan.
- ⏳ Paquet `0.5.0~git20261223.219.27cfda8` construit et installé, essai réel chez le porteur.

### Étape 5 — Traductions ⏳

- Anglais, espagnol, italien, allemand, néerlandais.
- Portée : interface, annonces d'Orca, aide, commandes, commentaires de la configuration, fichier
  `.desktop`.
- Langue du système par défaut ; réglage `langue` pour la forcer ; repli anglais puis français.
- Relecture de chaque langue par une personne qui la parle, avec Orca dans cette langue, avant
  publication.

### Restes connus acceptés en version 1

- M5 : un binaire de développement prend les fichiers d'intégration de `/usr/share/pupitre/shell`
  si le paquet est installé.
- N3 : deux onglets de même titre fermés à moins de 5 s : une seule annonce.
- Un shell en `set -e` qui meurt sur une commande en échec après son invite ferme son onglet.
- fish : au-delà de 8 étages de pipeline, ou après `not`, seul `$status` est rétabli.
- Le contraste élevé du bureau n'est pas suivi automatiquement (GTK 4.18 ne l'expose pas).

---

## Versions ultérieures (prévues, non datées)

- **Indication de mode par onglet** [demandé le 2026-11-11 ; avancée dans l'étape 4 le 2026-11-27] : root, SSH et admin livrés dans l'étape 4 ;
  conteneur, saisie masquée et affichage figé restent pour plus tard. Détection par le processus de fond (programme au premier plan, OSC 7,
  titre `root@`) ; information sur quatre canaux (onglet avec symbole et mot, cadre coloré — rayé
  pour root —, titre de fenêtre, annonce Orca) ; couleurs tirées du thème.
- **Téléchargement de polices à la demande** [principe décidé] : uniquement sur action de
  l'utilisateur, adresse source affichée avant, installation dans `~/.local/share/fonts/` avec sa
  licence, aucun catalogue consulté automatiquement. Forme et source à décider (fonts.bunny.net
  envisagé, mais fichiers `.woff2` découpés sans licence ; alternatives : paquets `fonts-*`,
  `google/fonts`, Nerd Fonts).
- **Aide-mémoire de commandes** [décidé] : panneau d'exemples tirés des *tldr pages* stockées sur
  la machine ; téléchargement et mises à jour sur action explicite ; aucun service en ligne
  interrogé à chaque recherche.
- ✅ **Menu contextuel** (clic droit) dans le terminal [idée du porteur, 2026-11-26] : fait le
  2026-12-23 (voir « Depuis 0.4.0 »).
- **Ajustement automatique du contraste** des couleurs exactes (truecolor) envoyées par les
  programmes.
- **Assistant IA local** : piste future (un assistant en ligne est exclu).
- **Paquet Flatpak, publié sur Flathub** [demandé le 2026-12-20] : rien de propre à Debian dans le
  code (GTK 4.18 et VTE 0.80 au minimum suffisent) ; le Flatpak ouvrirait Pupitre aux autres
  distributions. Étapes, dans l'ordre :
  1. ❓ Décider du nom et de l'identifiant avant toute publication (difficile à changer ensuite) :
     `fr.pupitre.Pupitre` suppose le contrôle du domaine `pupitre.fr` (vérifié par Flathub),
     sinon `io.github.scriptor_pro.Pupitre`.
  2. ⏳ Adapter Pupitre au bac à sable : shells lancés sur le système hôte (`flatpak-spawn --host`
     ou service `org.freedesktop.Flatpak`) ; détection des modes SSH et root sans `/proc` de l'hôte
     (invisible depuis le bac à sable) ; Starship, fish, nushell, `ssh` et `ssh-agent` cherchés
     sur l'hôte ; fichiers sous `/app/share/pupitre`. Étape de développement à part entière, avec
     ses tests Orca (les annonces de mode en dépendent).
  3. ⏳ Fichier AppStream `fr.pupitre.Pupitre.metainfo.xml` (description, captures, licence,
     versions, classification du contenu) : exigé par Flathub, utile aux autres formats.
  4. ⏳ Manifeste `flatpak-builder` : environnement `org.gnome.Platform` (VTE à compiler s'il n'y
     est pas), extension Rust, dépendances Rust hors ligne (`flatpak-cargo-generator.py`),
     permissions (Wayland et X11 en secours, GPU, `org.freedesktop.Flatpak`,
     `org.freedesktop.secrets`, `ssh-auth`) ; essai local
     (`flatpak-builder --user --install`).
  5. ⏳ Soumission à Flathub (demande de fusion sur `flathub/flathub`, justifier la permission
     `org.freedesktop.Flatpak`). Repli sans Flathub : fichier `.flatpak` joint aux versions
     publiées, sans mises à jour automatiques.

  À vérifier au moment de s'y mettre : versions de `org.gnome.Platform`, présence de VTE, règles
  de Flathub en vigueur.

---

## Non prévus

- Panneaux divisés (*splits*) — tmux suffit.
- Restauration des sessions après redémarrage de l'ordinateur ; historique écrit sur disque.
- Mémorisation des mots de passe de serveurs (seules les phrases de passe des clés le sont).
- Ligatures, images (sixel / kitty), emoji composés, protocole clavier kitty (Maj+Entrée
  distinct), synchronisation de l'affichage : absents de VTE.
- macOS, Windows, BSD.
- Changement de nom (« a11tty ») : écarté le 2026-11-12.

## Exclus par principe (anti-objectifs)

- Toute connexion réseau initiée par Pupitre de lui-même : télémétrie, vérification de mise à
  jour, téléchargement automatique, aperçu de lien, rapport de plantage.
- Assistant IA en ligne.
- Modification d'un fichier de l'utilisateur sans son action (`~/.bashrc`, `~/.ssh/config`…).
- Une information transmise par un seul canal.
