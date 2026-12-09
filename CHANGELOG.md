# Journal des versions de Pupitre

Écrit à la main à chaque version publiée (politique : `docs/versions.md`). Les paquets d'essai
entre deux versions (`0.4.0~git…`) n'y figurent pas.

## 0.4.0 — en cours (étape 4)

- Onglets SSH, ADMIN et ROOT : étiquette, couleur conforme WCAG 2.2 AA et RGAA, cadre rayé pour
  ROOT, titre de la fenêtre et annonces Orca.
- Notifications : ✓, ✗ et ● sur les onglets, bulles du bureau, copie par un programme signalée
  (OSC 52, OSC 9, OSC 777).
- Disposition du clavier dans la barre d'onglets, annoncée quand elle change.
- Thèmes à contraste élevé sombre et clair (7:1).
- Polices IBM Plex Mono, Nordwand Mono et Ioskeley Mono ; `pupitre polices`.
- Raccourcis modifiables (`[raccourcis]`) ; fenêtre de réglages qui garde les commentaires de
  `pupitre.toml`.
- « À propos », `pupitre -v`, bouton « + » juste après le dernier onglet.
- Corrigé : le terminal remplit toute la fenêtre (plus de bande vide dessous, même agrandie).
- Corrigé : plus de décor ROOT fugitif pendant la demande de mot de passe de `sudo`.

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
