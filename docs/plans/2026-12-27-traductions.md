# Plan — Étape 5 : traductions, langue détectée, écran de choix au premier lancement

Date : 2026-12-27. Version visée : 0.6.0 (anglais et écran de choix), puis une version mineure par
langue ajoutée, puis 1.0.0 quand les cinq langues sont relues.

## Demande

1. Détecter la langue de l'ordinateur de l'utilisateur.
2. Si Pupitre est traduit dans cette langue, il s'ouvre dans cette langue.
3. Langue par défaut : l'anglais (et non plus le français).
4. À la toute première utilisation, s'il n'y avait pas encore de Pupitre sur l'ordinateur,
   afficher d'abord un écran de choix de la langue.

## Ce qui existe déjà

- `crates/i18n` : Fluent, fichiers `.ftl` intégrés à l'exécutable pour fr, en, es, it, de et nl.
  Seul `fr` est rempli (371 messages) : les cinq autres ne contiennent que l'en-tête.
- Détection de la langue du système : `langues_demandees` lit `LANGUAGE`, `LC_ALL`, `LC_MESSAGES`
  et `LANG` (`crates/i18n/src/lib.rs:98`).
- Réglage `langue` dans `pupitre.toml` : vide = langue du système. Il est lu avant tout le reste
  (`langue_configuree`, `crates/config/src/fichier.rs:668`).
- Repli phrase par phrase : langue demandée, puis anglais, puis français.
- Aide intégrée par langue (`AIDES`) : seul `assets/aide/fr.md` existe.
- Fichier de configuration par défaut par langue (`CONFIGS_DEFAUT`) : seul le français existe.
- `pupitre.toml` est créé au premier lancement (`creer_defaut_si_absent`, `main.rs:106`).

## Ce qui change

### A. L'anglais devient la langue par défaut

- `Traducteur::pour_langues` : aucune langue demandée (ou `LANG=C`, `POSIX`) donne `en`, et non
  plus `fr`. Une langue non traduite donne `en`, comme aujourd'hui.
- Repli : langue choisie, puis anglais, puis français. Le français reste la langue source,
  toujours complète, et sert de filet de sécurité.
- `init` sans appel : anglais.
- Les tests qui supposent le français par défaut fixent `LANG=fr_FR.UTF-8` ou appellent `init`
  avec `fr` explicitement.

Condition : l'anglais doit être **complet** avant de devenir la langue par défaut. Sinon, un
utilisateur anglophone verrait des phrases françaises au milieu de l'interface.

### B. Langues « publiées »

Une langue n'est proposée et choisie automatiquement que si elle est complète et relue.

- Nouvelle constante dans `crates/i18n` : `LANGUES_PUBLIEES: &[&str]`, d'abord `["fr", "en"]`,
  puis on y ajoute chaque langue après sa relecture.
- Une langue présente dans `LANGUES` mais pas encore publiée reste possible avec `langue = "de"`
  (pour les relecteurs). Elle n'est jamais choisie toute seule, ni montrée dans l'écran de choix.
- Test : chaque langue publiée a tous les messages du `.ftl` français (même liste
  d'identifiants, mêmes variables `{ $… }`), une aide `assets/aide/<code>.md` et un fichier de
  configuration par défaut.

### C. Détection : ce que veut dire « Pupitre s'installe dans cette langue »

Un paquet `.deb` s'installe pour toute la machine et ne connaît pas la langue de chaque
utilisateur. La langue est donc fixée **par utilisateur, au premier lancement** :

1. Langue détectée = première langue publiée parmi `langues_demandees`, sinon `en`.
2. L'écran de choix (D) s'ouvre avec cette langue présélectionnée.
3. Le choix est écrit dans `pupitre.toml` (`langue = "xx"`). Ce fichier est créé dans la langue
   choisie, avec les commentaires de la configuration traduits (`CONFIGS_DEFAUT`).

Le paquet lui-même porte les textes de toutes les langues publiées : fichier `.desktop`
(`Name[xx]`, `Comment[xx]`, `Keywords[xx]`, action « Nouvelle fenêtre »), description du paquet
en anglais.

### D. Écran de choix de la langue

**Quand ?** Seulement si les trois conditions sont vraies :

- `pupitre.toml` est absent, ce qui signifie qu'aucun Pupitre n'a jamais tourné pour cet
  utilisateur. Un utilisateur qui met à jour depuis 0.5.x a déjà ce fichier et ne voit jamais
  l'écran ;
- le lancement est graphique : `pupitre aide`, `--version`, `--help` et `check` ne l'affichent
  pas ;
- au moins deux langues sont publiées.

**Quoi ?** Une petite fenêtre GTK avant la fenêtre principale :

- titre bilingue : « Choose your language · Choisissez votre langue », puis la même phrase dans
  la langue détectée si elle est différente ;
- une liste (`GtkListBox`, sélection simple) où chaque langue est écrite **dans sa propre
  langue** : English, Français, Español, Italiano, Deutsch, Nederlands. La langue détectée est
  en tête et déjà sélectionnée, avec la mention « (langue de l'ordinateur) » dans sa langue ;
- un bouton « OK » par défaut (Entrée valide) ;
- Échap ou la fermeture de la fenêtre gardent la langue détectée. Il n'y a pas d'impasse : la
  fenêtre principale s'ouvre toujours ensuite ;
- une phrase sous la liste : « Vous pourrez changer plus tard dans Réglages », dans la langue
  sélectionnée, mise à jour quand la sélection change.

**Accessibilité (Orca)** :

- le focus est sur la liste dès l'ouverture, et Orca annonce le titre de la fenêtre puis la
  langue sélectionnée ;
- chaque ligne porte la langue de son texte pour qu'Orca la prononce avec la bonne voix.
  À vérifier : GTK 4 n'expose peut-être pas l'attribut de langue par élément. Sinon, la liste
  reste compréhensible, parce que les noms de langues se ressemblent d'une langue à l'autre ;
- tout se fait au clavier : flèches, Entrée, Échap ;
- contraste et police : ceux du thème par défaut de Pupitre.

**Après le choix** : `i18n::init(&[choix])`, puis `pupitre.toml` est créé dans cette langue,
puis la fenêtre principale s'ouvre directement dans cette langue, sans relancer Pupitre.

**Code** : un nouveau module `crates/pupitre/src/choix_langue.rs`, appelé dans
`connect_activate` avant `creer_defaut_si_absent`. La logique « faut-il afficher l'écran ? » et
« quelle langue présélectionner ? » est une fonction pure, testée sans GTK. L'affichage est
couvert par un test `gui_choix_langue` sous Xvfb, comme `gui_aide`.

### E. Changer de langue ensuite

- Réglages : la liste des langues ne montre que les langues publiées, avec le même affichage que
  l'écran de choix. Le changement s'applique au prochain lancement, comme aujourd'hui.
- L'aide le signale dans la section des réglages.

### F. Les autres binaires

- `pupitre-fond` et `pupitre-askpass` lisent aujourd'hui seulement les variables
  d'environnement. Ils doivent suivre le même choix : soit ils lisent `langue_configuree`, soit
  le client leur transmet la langue (`fond` le fait déjà à la ligne 27, à vérifier pour
  `askpass`).

## Les traductions elles-mêmes

Portée de chaque langue :

1. `crates/i18n/langues/<code>/pupitre.ftl` : interface et annonces d'Orca (371 messages) ;
2. `assets/aide/<code>.md` : aide complète (environ 900 lignes) ;
3. `assets/config/pupitre.<code>.toml` : commentaires de la configuration ;
4. fichier `.desktop` ;
5. sortie de `--help`.

Ordre :

1. **Anglais**. Il conditionne A (langue par défaut). Traduction faite ici, puis relecture par
   le porteur ou un anglophone.
2. Espagnol, italien, allemand, néerlandais : traduction faite ici, puis relecture par une
   personne qui parle la langue, **avec Orca dans cette langue** (règle de la feuille de route).
   Une langue n'entre dans `LANGUES_PUBLIEES` qu'après cette relecture.

Contrôles automatiques pour chaque langue :

- mêmes identifiants et mêmes variables que le français (test) ;
- mêmes titres de section dans l'aide, dans le même ordre, pour que `section_voulue` et les
  liens fonctionnent (test) ;
- les raccourcis et noms de touches de l'aide correspondent à ceux du code ;
- `pupitre check` passe avec le fichier de configuration par défaut de la langue.

## Découpage en tâches

| # | Tâche | Version |
|---|-------|---------|
| 1 | Test de complétude des `.ftl` (identifiants, variables) | 0.6.0 |
| 2 | Traduction anglaise : `.ftl`, aide, configuration, `.desktop`, `--help` | 0.6.0 |
| 3 | `LANGUES_PUBLIEES` ; anglais par défaut ; tests ajustés | 0.6.0 |
| 4 | Fonction pure « afficher l'écran ? / langue présélectionnée » et ses tests | 0.6.0 |
| 5 | Écran de choix GTK, test Xvfb, essai Orca (automatisé si possible) | 0.6.0 |
| 6 | Réglages : liste limitée aux langues publiées | 0.6.0 |
| 7 | `askpass` et `fond` alignés sur la langue choisie | 0.6.0 |
| 8 | Paquet : `.desktop` multilingue, vérification après installation | 0.6.0 |
| 9 | Espagnol, italien, allemand, néerlandais (une langue par version) | 0.7.0 → 0.10.0 |
| 10 | Relectures par des locuteurs, puis publication de chaque langue | → 1.0.0 |

## Points à trancher par le porteur

- Faut-il proposer une langue traduite mais pas encore relue (marquée « bêta ») dans l'écran de
  choix, ou attendre la relecture ? Ce plan propose d'attendre.
- Qui relit l'anglais ?
- L'écran de choix doit-il aussi s'afficher pour un utilisateur existant qui n'a jamais réglé
  `langue` ? Ce plan dit non : seulement quand `pupitre.toml` est absent.
