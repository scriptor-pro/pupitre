# SPDX-License-Identifier: GPL-3.0-or-later
# Pupitre: English texts (translated from French, the source language).
# Configuration values (« sombre », « drapeau »…) are literal values of pupitre.toml: they stay in French.

## Configuration: errors in pupitre.toml, themes and connections

config-ligne = line { $ligne }: { $message }
config-pas-ordinaire = this is not a regular file
config-trop-gros = file too large (more than 1 MiB)
config-pas-utf8 = the file is not UTF-8
config-lecture-impossible = cannot read { $chemin }: { $erreur }
config-cle-inconnue = unknown key "{ $cle }"; possible keys: { $cles }
config-type-incorrect = wrong type: { $recu } instead of { $attendu }
config-valeur-incorrecte = wrong value: { $recu } instead of { $attendu }
config-cle-double = duplicate key (already defined above)
config-syntaxe-toml = invalid TOML syntax ({ $detail })
config-recu-entier = the number { $v }
config-recu-decimal = the decimal number { $v }
config-recu-texte = the text { $v }
config-recu-booleen = the value { $v }
config-attendu-booleen = true or false
config-attendu-texte = a text in quotes
config-attendu-entier = a whole number
config-attendu-liste = a list in square brackets
config-theme-inconnu = unknown theme "{ $v }": possible values "sombre" (dark), "clair" (light), "contraste-sombre" (high contrast dark), "contraste-clair" (high contrast light), "systeme" (system), or the path of a theme file starting with / or ~/
config-police-vide = empty font: give a family and a size, e.g. "Luciole Mono 11"
config-historique-limites = history of { $v } lines out of range (0 to { $max })
config-zoom-limites = maximum zoom { $v } % out of range ({ $min } to { $max })
config-langue-inconnue = unknown language "{ $v }": possible values "" (system language), "fr", "en", "es", "it", "de", "nl"
config-invite-inconnue = unknown prompt "{ $v }": possible values "starship" or "shell"
config-bandeau-clavier-inconnu = unknown bandeau_clavier "{ $v }": possible values "drapeau" (flag), "nom" (name), "code" or "masque" (hidden)
config-annonce-inconnue = unknown annonce_fin_commande "{ $v }": possible values "longues" (long commands), "toutes" (all) or "aucune" (none)
config-shell-nom-vide = empty shell name: give the name shown in the menu
config-shell-commande-vide = empty command: the first item must be a program, e.g. ["ssh", "server"]
config-shell-commande-option = command "{ $v }" refused: the first item must not start with "-"

couleur-invalide = invalid color { $texte }: expected format #rrggbb (e.g. #1e1e2e)
fichier-sans-nom = path without a file name
fichier-pas-ordinaire = { $chemin } is not a regular file

theme-palette-16 = the palette must have exactly 16 colors (0 to 15), it has { $n }
theme-numero-couleur = invalid color number "{ $v }": 0 to 15
theme-role-inconnu = unknown role "{ $v }": "texte" (text), "fond" (background) or "texte et fond" (text and background)
theme-base-inconnue = unknown base "{ $v }": "sombre", "clair", "contraste-sombre" or "contraste-clair"
theme-minimum = invalid minimum "{ $v }": 4.5 to 21

contraste-ligne = { $description }: { $ratio }:1, minimum { $minimum }:1
contraste-description = { $avant } ({ $couleur_avant }) on { $arriere } ({ $couleur_arriere })
contraste-le-fond = the background
contraste-couleur = color { $n }
contraste-sur-couleur = color { $n }
contraste-texte = text
contraste-texte-selectionne = selected text
contraste-la-selection = the selection
contraste-curseur = cursor

connexion-nom-vide = empty name
connexion-nom-controle = the name must not contain a control character
connexion-nom-double = duplicate name "{ $nom }"
connexion-nom-double-plus-haut = duplicate name "{ $nom }" (already defined above)
connexion-hote-vide = empty host
connexion-hote-tiret = host "{ $v }" refused: must not start with "-"
connexion-hote-blancs = host refused: no spaces or control characters allowed
connexion-utilisateur-vide = empty user
connexion-utilisateur-tiret = user "{ $v }" refused: must not start with "-"
connexion-utilisateur-blancs = user refused: no spaces or control characters allowed
connexion-port-limites = port { $v } out of range (1 to 65535)
connexion-port-invalide = invalid port "{ $v }": a number from 1 to 65535 is expected
connexion-cle-vide = empty key path
connexion-cle-tiret = the key path must not start with "-"
connexion-cle-controle = the key path must not contain a control character

## SSH: agent, keyring, askpass

agent-deja-present = an agent is already answering on this socket
agent-injoignable = ssh-agent did not become reachable

trousseau-verrouille = the keyring is locked
trousseau-absent = no keyring available
trousseau-delai = the keyring does not respond
trousseau-erreur = keyring error: { $detail }
trousseau-fil-interrompu = keyring thread interrupted
trousseau-chemin-non-utf8 = non-UTF-8 path
trousseau-phrase-illisible = unreadable passphrase (invalid UTF-8)
trousseau-libelle = Pupitre — passphrase for { $chemin }

askpass-ligne = pupitre-askpass: { $texte }
askpass-memorisee-non-lue = saved passphrase not read: { $erreur }
askpass-memorisee-non-oubliee = saved passphrase not forgotten: { $erreur }
askpass-socket-absent = PUPITRE_SOCKET missing: no background process to ask
askpass-fond-injoignable = background process unreachable: { $erreur }
askpass-envoi-echec = failed to send the request
askpass-connexion-fermee = connection closed before the answer
askpass-non-memorisee = passphrase not saved: { $erreur }
askpass-sortie-inutilisable = standard output unusable: { $erreur }

## Background process (pupitre-fond)

fond-usage = usage: pupitre-fond [--socket PATH] [--langue CODE]
fond-socket-attend-chemin = pupitre-fond: --socket expects a path
fond-langue-attend-code = pupitre-fond: --langue expects a language code (e.g. en)
fond-option-inconnue = pupitre-fond: unknown option { $option }
fond-erreur = pupitre-fond: { $socket }: { $erreur }

chargement-trousseau-verrouille = Keyring locked: saved keys were not loaded.
chargement-memorisee-oubliee = The saved passphrase for { $cle } no longer works; it has been forgotten. You will be asked for it again.
chargement-non-memorisee = The passphrase entered for { $cle } was not saved: it does not unlock the key.
chargement-ssh-add-lancement = cannot start ssh-add: { $erreur }
chargement-ssh-add-echec = ssh-add failed ({ $etat })
chargement-ssh-add-delai = ssh-add: timed out

ssh-sans-agent = SSH agent unavailable: passphrases will be asked for at each connection.

serveur-socket-sans-dossier = socket path without a folder
serveur-dossier-refuse = { $dossier }: { $raison }
serveur-pas-un-dossier = this is not a folder
serveur-autre-utilisateur = belongs to another user
serveur-droits-larges = permissions too broad (0700 expected)
serveur-arret = server shutting down
serveur-version-incompatible = incompatible protocol version: interface { $interface }, background process { $fond }
serveur-hello-attendu = protocol: Hello expected first
serveur-hello-deja = protocol: Hello already received
serveur-ressources = insufficient resources: { $erreur }
serveur-session-inconnue = unknown session { $id }

session-terminal-impossible = cannot create the terminal: { $erreur }
session-shell-impossible = cannot start the shell: { $erreur }

## Background process client (interface side)

client-lancement = cannot start pupitre-fond: { $erreur }
client-injoignable = pupitre-fond does not respond: { $erreur }
client-refus = pupitre-fond refuses the connection: { $erreur }
client-io = connection error with pupitre-fond: { $erreur }
client-deconnecte = connection to pupitre-fond closed
client-reponse-inattendue = unexpected answer: { $nom }

## Common buttons

bouton-fermer = Close
bouton-annuler = Cancel
bouton-valider = OK
message-fermer-aide = Close this message

## SSH requests (modal window)

demande-titre-phrase = SSH passphrase
demande-titre-hote = Unknown server
demande-titre-confirmation = Confirm key use
demande-titre-question = SSH question
demande-titre-information = SSH information
demande-phrase-question = Passphrase for key { $cle }:{ " " }
demande-phrase-question-incorrecte = Wrong passphrase. Passphrase for key { $cle }:{ " " }
demande-memoriser = Save in the keyring
demande-trousseau-verrouille = Keyring locked: the passphrase cannot be saved.
demande-trousseau-absent = No keyring available: the passphrase will be asked for every time.
demande-trousseau-lent = The keyring is not responding right now: the passphrase cannot be saved this time.
demande-refuser = Refuse
demande-faire-confiance = Trust and connect
demande-autoriser = Allow

## Search in the history

recherche-placeholder = Search the history
recherche-expression = Regular expression
recherche-precedent = Previous
recherche-precedent-aide = Previous match (Enter)
recherche-suivant = Next
recherche-suivant-aide = Next match (Shift+Enter)
recherche-fermer = Close search
recherche-fermer-aide = Close search (Esc)
recherche-expression-invalide = Invalid expression: { $detail }
recherche-aucun-resultat = No results

## Watching the configuration files

surveillance-impossible = cannot watch files: { $erreur }
surveillance-dossier-impossible = cannot watch { $dossier }: { $erreur }

## SSH connections window

connexions-titre = SSH connections
connexions-liste = Connections
connexions-vide = No connections. Add one, or describe your servers in ~/.ssh/config.
connexions-vide-invalide = No usable connections: fix connexions.toml, or describe your servers in ~/.ssh/config.
connexions-se-connecter = Connect
connexions-ajouter = Add…
connexions-modifier = Edit…
connexions-supprimer = Delete
connexions-hote-ssh-config = { $alias } (~/.ssh/config)
connexions-supprimer-titre = Delete?
connexions-supprimer-question = Delete the connection "{ $nom }"?
connexions-suppression-impossible = Cannot delete: { $erreur }
connexions-champ-nom = Name
connexions-champ-hote = Host
connexions-champ-utilisateur = User (optional)
connexions-champ-port = Port (optional)
connexions-champ-cle = Key
connexions-cle-par-defaut = Default
connexions-formulaire-modifier = Edit connection
connexions-formulaire-ajouter = Add a connection
connexions-enregistrer = Save
connexions-enregistrement-invalide = Cannot save: connexions.toml is invalid ({ $erreur }).
connexions-enregistrement-disparue = Cannot save: this connection no longer exists.
connexions-enregistrement-impossible = Cannot save: { $erreur }

## Main window, tabs, menu

fenetre-nom = Pupitre
fenetre-titre = { $titre } — Pupitre
fenetre-instance-test = (test instance)
onglet-titre-defaut = Terminal
onglet-infobulle-cloche = { $titre } (bell)
onglet-nom-cloche = { $titre }, bell
onglet-infobulle-reussi = { $titre } (command succeeded)
onglet-nom-reussi = { $titre }, command succeeded
onglet-infobulle-echec = { $titre } (command failed)
onglet-nom-echec = { $titre }, command failed
onglet-infobulle-notification = { $titre } (notification)
onglet-nom-notification = { $titre }, notification
onglet-nom = Tab name
onglet-nom-aide = Tab name (empty: automatic title)
onglets-nom = Tabs
onglets-position = { $nom }, tab { $i } of { $n }
onglets-autre-signale = { $nom } (tab { $i })
onglets-signale-dans = { $texte }; see: { $liste }

presse-papiers-copie =
    { $n ->
        [one] A program copied { $n } character.
       *[other] A program copied { $n } characters.
    }

shell-termine = The shell has exited (code { $code }). Press Enter to open a new one.
shell-termine-signal = The shell has exited (signal). Press Enter to open a new one.
programme-termine = The program has exited (code { $code }). Press Enter to open a shell.
programme-termine-signal = The program has exited (signal). Press Enter to open a shell.
onglet-ferme-fin = Tab "{ $titre }" closed: its shell has exited.
onglet-ferme-fin-programme = Tab "{ $titre }" closed: its program has exited.
shell-declare-disparu = This shell is no longer in the configuration.
shell-lancement-impossible = The shell could not be started: { $erreur }

fond-injoignable = Pupitre cannot reach the background process: { $erreur }
fond-arrete = The background process has stopped: the open shells are lost.
fond-nouveau-terminal = Open a new terminal
fond-relance-impossible = Cannot restart the background process: { $erreur }
fond-ancien = The background process is an older version: Pupitre's SSH features will be active once all tabs have been closed.

config-invalide = Invalid configuration, { $erreur }
config-rechargement-indisponible = Automatic configuration reload unavailable: { $erreur }
theme-illisible = Theme { $chemin } unreadable, { $erreur }
theme-illisible-conserve = Theme { $chemin } unreadable, { $erreur }: previous theme kept
theme-contraste-insuffisant = Theme "{ $nom }": insufficient contrast — { $liste }
police-introuvable = Font "{ $famille }" not found: { $secours } used instead.
polices-fournie = { $famille } (included with Pupitre)

fermeture-titre = Close?
fermeture-fenetre-une-commande = A command is running in a tab of this window. Close anyway?
fermeture-fenetre-commandes = Commands are running in { $n } tabs of this window. Close anyway?
fermeture-onglet-commande = A command is running in this tab. Close anyway?

couper-rien = Cut only works on text selected in the command typed at the prompt, and present only once in that command.
menu-nom = Menu
menu-aide = Menu (Ctrl+Tab then Enter)
menu-nouvel-onglet = New tab
menu-nouvelle-fenetre = New window
menu-connexions = SSH connections…
menu-couper = Cut
menu-copier = Copy
menu-coller = Paste
menu-rechercher = Search…
menu-agrandir = Larger text
menu-reduire = Smaller text
menu-taille-normale = Normal size
menu-plein-ecran = Full screen
menu-renommer-onglet = Rename tab
menu-detacher-onglet = Move to a new window
menu-fermer-onglet = Close tab
menu-aide-pupitre = Help
menu-a-propos = About Pupitre
bouton-nouvel-onglet = New tab
bouton-nouvel-onglet-aide = New tab ({ $raccourci })
apropos-titre = About Pupitre
apropos-commentaire = Accessible tabbed terminal
apropos-version = Version { $version } · License GNU GPL 3 or later
apropos-polices = Fonts
apropos-licence-polices = { $famille }: { $licence }
apropos-licence-ofl = SIL Open Font License 1.1
apropos-licence-luciole = Creative Commons Attribution 4.0, based on Luciole by Laurent Bourcellier and Jonathan Perez
menu-modifier-config = Edit the configuration…
menu-modifier-invite = Edit the prompt…
menu-modifier-connexions = Edit the connections…

## Preferences (opening the configuration files)

prefs-ouvert = Changes apply as soon as you save.
prefs-ouverture-impossible = Cannot open the file in an editor. Open it yourself: { $chemin }

## Built-in help (Ctrl+Shift+H)

aide-titre = Pupitre help
aide-recherche = Search the help
aide-liste = Help sections
aide-texte = Section text
aide-resultats =
    { $n ->
        [one] { $n } section found.
       *[other] { $n } sections found.
    }
aide-aucun-resultat = No section found.

connexions-fichier-invalide = The file connexions.toml is invalid ({ $erreur }). It is left unchanged: fix it to get your connections back.

## Command line: pupitre check, help

usage =
    Usage:
      pupitre                        open a window
      pupitre check                  check the configuration and the contrast of the themes
      pupitre check --theme PATH     check a theme file
      pupitre shells                 list the installed shells and how well they are supported
      pupitre fonts                  list the usable monospace fonts
      pupitre help                   show the full help (Ctrl+Shift+H in the window)
      pupitre -v                     show the version (also --version)
      pupitre --help                 show this summary
arguments-incorrects = Wrong arguments.
argument-inconnu = Unknown argument "{ $argument }".
check-config-invalide = Invalid configuration ({ $chemin }), { $erreur }
check-pas-de-fichier = No file { $chemin }: default values.
check-theme-ok = Theme "{ $nom }": no contrast problems.
check-theme-problemes = Theme "{ $nom }": { $n } contrast problem(s):

## Desktop launcher (assets/fr.pupitre.Pupitre.desktop: a test checks they match)

bureau-nom = Pupitre
bureau-nom-generique = Terminal
bureau-commentaire = Accessible tabbed terminal
bureau-mots-cles = terminal;shell;console;ssh;command;prompt;
bureau-nouvelle-fenetre = New Window

## Protocol (frames between the interface and the background process)

trame-io = input/output error: { $erreur }
trame-trop-grande = frame too large: { $n } bytes (max. { $max })
trame-illisible = unreadable frame: { $erreur }
trame-fermee = connection closed
trame-octets-en-trop = { $n } extra byte(s) after the message

## Shells (starting)

shell-integration-absente = Pupitre's integration for { $shell } was not found: the shell is started as is.
shell-starship-absent = Starship not found: the shell's usual prompt is kept.
shell-starship-absent-installer = Starship not found: the shell's usual prompt is kept. To install it: { $commande }
shell-configure-absent = The shell "{ $shell }" was not found: the login shell is used.
shell-configure-absent-installer = The shell "{ $shell }" was not found: the login shell is used. To install it: { $commande }
shell-starship-config-impossible = Cannot create the prompt { $chemin } ({ $erreur }): the shell's usual prompt is kept.

## "New tab with" menu and the pupitre shells command

menu-nouvel-onglet-avec = New tab with
shells-installes = Installed shells:
shells-aucun = no shell found
shells-niveau = ({ $niveau })
shells-niveau-complet = full
shells-niveau-invite = prompt handled
shells-niveau-tel-quel = as is
shells-absents = Supported shells, not installed:
shells-absent = { $nom } ({ $niveau })
shells-absent-installer = { $nom } ({ $niveau }): { $commande }

## End of commands and moving from command to command

duree-moins-seconde = less than a second
duree-secondes = { $s } s
duree-minutes = { $m } min { $s } s
duree-minutes-rondes = { $m } min
commande-terminee = Command finished.
commande-terminee-duree = Command finished in { $duree }.
commande-echec = Command failed, code { $code }.
commande-echec-duree = Command failed, code { $code }, in { $duree }.
commande-navigation = Command: { $texte }
commande-navigation-echec = Command: { $texte }, failed, code { $code }
commande-vide = Empty command.
commande-vide-echec = Empty command, failed, code { $code }.
commande-aucune-avant = No command before.
commande-aucune-apres = No command after.
commande-navigation-indisponible = Navigation unavailable during a full-screen program.
commande-navigation-impossible = Navigation not possible right now.

## Keyboard layout

disposition-annonce = Keyboard layout: { $nom }
disposition-aide = Current keyboard layout

## Customizable keyboard shortcuts ([raccourcis])

raccourci-refuse = [raccourcis] "{ $cle }": "{ $valeur }" refused, { $raison }; the default shortcut is kept.
raccourci-cle-inconnue = [raccourcis] unknown key "{ $cle }"; possible keys: { $cles }. This line is ignored.
raccourci-conflit = [raccourcis] "{ $combinaison }" is requested by several actions ({ $actions }); they keep their default shortcut.
raccourci-membre-ligne = { $cle } (line { $ligne })
raccourci-err-touche-manquante = the key is missing (example: "Ctrl+Shift+T")
raccourci-err-modificateur-inconnu = unknown modifier "{ $nom }" (Ctrl, Shift, Alt or Super)
raccourci-err-modificateur-repete = modifier "{ $nom }" repeated
raccourci-err-touche-inconnue = unknown key "{ $nom }"
raccourci-err-reservee = "{ $nom }" is reserved: Tab, F1 and F10 stay with the programs, and Ctrl+Tab, Ctrl+Shift+Tab, Alt+1 to Alt+9, Ctrl+Page Down and Ctrl+Page Up are always available
raccourci-err-sans-modificateur = without Ctrl, Alt or Super, the key would stay with the shell; only function keys (F2 to F24) can do without a modifier
raccourci-err-laissee-aux-programmes = "{ $nom }" stays with the shell and the programs (Ctrl+letter, Alt+letter, Ctrl+Alt+letter, Ctrl+Space, Ctrl+brackets, backslash, caret, underscore, at sign); add Shift or use Super

## Settings window (writing pupitre.toml)

edition-invalide-ligne = pupitre.toml contains an error (line { $ligne }): fix it first.
edition-invalide = pupitre.toml contains an error: fix it first.
edition-syntaxe = pupitre.toml could not be changed: { $detail }
edition-pas-une-table = "{ $cle }" is not a table in pupitre.toml; setting not saved.
edition-ecriture = pupitre.toml could not be written: { $erreur }
reglages-titre = Pupitre settings
reglages-ouvrir-fichier = Open the configuration file…
reglages-enregistre = Saved.
reglages-police = Font
reglages-taille = Font size
reglages-theme = Theme
reglages-theme-systeme = System
reglages-theme-sombre = Dark
reglages-theme-clair = Light
reglages-theme-contraste-sombre = High contrast dark
reglages-theme-contraste-clair = High contrast light
reglages-theme-personnalise = Custom (file)
reglages-shell = Shell for new tabs
reglages-shell-connexion = Login shell
reglages-invite = Command prompt
reglages-invite-starship = Starship
reglages-invite-shell = The shell's own
reglages-annonce = Announce the end of commands
reglages-annonce-longues = Long commands
reglages-annonce-toutes = All commands
reglages-annonce-aucune = None
reglages-copie-selection = Copy text selected with the mouse
reglages-bandeau = Keyboard layout indicator
reglages-bandeau-drapeau = Flag (and variant)
reglages-bandeau-nom = Full name
reglages-bandeau-code = Short code
reglages-bandeau-masque = Hidden
reglages-notif-fin-onglet = End of command: indicator on the tab
reglages-notif-fin-bulle = End of command: desktop notification
reglages-notif-prog-onglet = Program notification: indicator on the tab
reglages-notif-prog-bulle = Program notification: desktop notification
reglages-notif-presse-papiers = Copy requested by a program: message
reglages-notif-cloche = Bell: indicator on the tab
reglages-modes-indiquer = Show the mode of each tab
menu-reglages = Settings…

# Tab mode (root, SSH, admin): label, announcements, tooltip.
# The symbols ⇄ ⚙ ⚠ ✦ are part of the format and stay in the code.
mode-mot-root = ROOT
mode-mot-admin = ADMIN
mode-mot-ia = AI
mode-separateur = { " · " }
mode-annonce-root = Root
mode-annonce-fin-root = End of root
mode-annonce-ssh = SSH connection to { $cible }
mode-annonce-admin = Admin
mode-annonce-ia = Conversation with { $nom }
mode-annonce-fin-ia = End of the conversation with { $nom }
mode-annonce-admin-ssh = SSH connection to { $cible }, admin
mode-infobulle-root = Root: commands run with full privileges
mode-infobulle-root-distant = Root on { $cible }: commands run with full privileges
mode-infobulle-ssh = SSH connection to { $cible }
mode-infobulle-admin = SSH connection to { $cible }, administrator account
mode-infobulle-ia = Conversation with { $nom } (AI)
mode-nom-ia = { $titre }, conversation with { $nom }
mode-nom-ssh = { $titre }, SSH connection
mode-nom-admin = { $titre }, admin, SSH connection
mode-nom-root = { $titre }, root
mode-nom-root-distant = { $titre }, root, SSH connection
