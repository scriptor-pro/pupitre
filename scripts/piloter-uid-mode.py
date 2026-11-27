#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
# Pilote de la mesure « uid réel » (docs/verifications/mode-uid-reel.md) : lance un bash dans un
# pseudo-terminal (terminal de contrôle, comme un onglet), démarre scripts/mesurer-uid-mode.sh
# dessus, puis déroule des cas. À lancer là où l'on veut mesurer (dans la VM) ; ne touche à rien
# d'autre que ce shell. Le mot de passe est lu dans la variable PUPITRE_MDP (jamais écrit en dur).
#
# Usage : PUPITRE_MDP=... piloter-uid-mode.py "nom|commande|saisie|sortie" ...
#   commande : tapée au shell (suivie de Entrée) ; attente 3 s (phase « mot de passe demandé »)
#   saisie   : « MDP » = le mot de passe, « faux » = un mot de passe faux, « ^C » = Ctrl+C,
#              vide = rien ; puis attente 3 s (phase « authentifié » ou échec)
#   sortie   : texte envoyé ensuite (séquences \n, \r), vide = rien
# Sorties : $SORTIE/mesure.out (mesureur) et $SORTIE/mesure.marques (instants des phases),
# $SORTIE défaut = /tmp.
import os, pty, select, subprocess, sys, time

SORTIE = os.environ.get("SORTIE", "/tmp")
MDP = os.environ.get("PUPITRE_MDP", "")
MESUREUR = os.path.join(os.path.dirname(os.path.abspath(__file__)), "mesurer-uid-mode.sh")

pid, fd = pty.fork()
if pid == 0:
    os.execvp("bash", ["bash", "--norc", "--noprofile", "-i"])

def lire(secondes):
    fin = time.time() + secondes
    while time.time() < fin:
        if select.select([fd], [], [], 0.1)[0]:
            try:
                os.read(fd, 4096)
            except OSError:
                return

def envoyer(texte):
    os.write(fd, texte.encode())

def marque(texte):
    with open(os.path.join(SORTIE, "mesure.marques"), "a") as f:
        f.write(f"{time.strftime('%T')} {texte}\n")

lire(1)
mesureur = subprocess.Popen([MESUREUR, str(pid)],
                            stdout=open(os.path.join(SORTIE, "mesure.out"), "w"))
for cas in sys.argv[1:]:
    nom, commande, saisie, sortie = cas.split("|")
    marque(f"== {nom} : lancement")
    envoyer(commande + "\n")
    lire(3)
    marque(f"{nom} : mot de passe demandé")
    if saisie:
        envoyer({"MDP": MDP + "\n", "faux": "faux-mdp\n", "^C": "\x03"}[saisie])
        marque(f"{nom} : saisie envoyée ({'mot de passe' if saisie == 'MDP' else saisie})")
        lire(3)
        marque(f"{nom} : après saisie")
    if sortie:
        envoyer(sortie.encode().decode("unicode_escape"))
        lire(2)
        marque(f"{nom} : sortie envoyée")
    lire(1)
envoyer("exit\n")
lire(1)
