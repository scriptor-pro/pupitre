# Numéros de version de Pupitre

*Décidé par le porteur le 2026-12-09.*

## Règle

Numéros `MAJEUR.MINEUR.CORRECTIF` (SemVer), en `0.x` tant que la version 1 de la feuille de route
n'est pas complète.

- **Une version mineure par étape terminée** : la clôture de l'étape 4 donne `0.4.0`, et ainsi de
  suite.
- **`1.0.0`** quand la version 1 de la feuille de route est complète.
- **Correctif** (`0.4.1`…) : une correction publiée après une version, sans nouvelle fonction.
- `0.1.0` (2026-11-12) est le premier paquet, sorti pendant l'étape 4 avec le contenu des étapes 1
  à 3 ; il n'y a pas eu de `0.2.0` ni de `0.3.0`.

Le numéro de travail est celui du `Cargo.toml` de l'espace de travail (`[workspace.package]`) :
c'est **la prochaine version à publier** (`0.4.0` pendant l'étape 4).

## Paquets d'essai

Entre deux versions, `scripts/construire-deb.sh` produit des paquets d'essai numérotés
`<version>~git<date du commit>.<nombre de commits>.<commit>`, par exemple
`0.4.0~git20261209.412.93cee3d`.

- Le `~` les classe **avant** la version publiée (`0.4.0~git… < 0.4.0`) et après la précédente :
  `apt` les installe comme des mises à jour, sans `--reinstall`.
- Le nombre de commits ordonne deux paquets du même jour.
- Un arbre avec des modifications non commitées ajoute `.modifie` (et le script prévient).
- Le numéro est compilé dans les exécutables : `pupitre --version` et « À propos » montrent le
  commit exact. Compilé hors du script (`cargo build`), Pupitre affiche `<version>-dev`.
- Le journal `CHANGELOG.md` est installé en `/usr/share/doc/pupitre/changelog.gz`.

## Publier une version

1. Clore l'étape (vérifications, feuille de route).
2. Compléter `CHANGELOG.md` : date et contenu de la version.
3. Commit, puis étiquette `v<version>` (ex. `git tag -a v0.4.0`) sur ce commit.
4. `scripts/construire-deb.sh` : sur le commit étiqueté, arbre propre, le paquet porte le numéro
   seul (`pupitre_0.4.0-1_amd64.deb`).
5. Passer le `Cargo.toml` à la version suivante (`0.5.0`) pour les paquets d'essai qui suivent.

Envoi de l'étiquette au dépôt distant : seulement sur demande du porteur.
