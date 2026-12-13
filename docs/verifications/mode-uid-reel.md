# Mesure de la règle « uid réel » (mode par onglet, spec §4.1)

Porte d'entrée de l'indication de mode : ROOT si un processus du groupe au premier plan du
terminal, ou un de ses descendants, a l'uid réel 0 — et jamais pendant la demande de mot de passe.

## Environnement

- VM Debian 13 (trixie), noyau standard, celle de `scripts/vm.sh sway` ; rien n'a été fait sur la
  machine hôte.
- `sudo` 1.9.16p2, `use_pty` actif (`sudo -l` : `Defaults … use_pty`). Dans la VM seulement :
  mot de passe jetable pour `essai` et `root`, règle `NOPASSWD` de cloud-init remplacée par
  `essai ALL=(ALL:ALL) ALL`, `sudo -k` avant chaque essai.
- `pkexec`, `doas` : non installés. `run0` : présent. `vim`, `less` présents.

## Méthode

Préparation de la VM (jamais sur la machine hôte), en tant que `essai` :

```
sudo sh -c 'echo essai:MDP | chpasswd; echo root:MDP | chpasswd;
  rm -f /etc/sudoers.d/90-cloud-init-users;
  echo "essai ALL=(ALL:ALL) ALL" > /etc/sudoers.d/91-essai; chmod 440 /etc/sudoers.d/91-essai'
sudo -k; sudo -n true            # doit répondre « a password is required »
sudo -l | grep Defaults          # use_pty doit apparaître
```

(`MDP` : mot de passe jetable.) Puis copier `scripts/mesurer-uid-mode.sh` et
`scripts/piloter-uid-mode.py` dans la VM et lancer, par exemple :

```
SORTIE=/tmp/m PUPITRE_MDP=MDP INTERVALLE=0.02 python3 piloter-uid-mode.py \
  "sudo -i|sudo -k; sudo -i|MDP|exit\n" "su -|su -|MDP|exit\n" \
  "sudo vim|sudo -k; sudo vim /tmp/x|MDP|:q\r" "sudo faux|sudo -k; sudo -i|faux|\x03\x03"
```

Le pilote lance un `bash -i` dans un pseudo-terminal (terminal de contrôle, comme un onglet) et
`scripts/mesurer-uid-mode.sh <pid-du-shell>` dessus : à chaque cycle, groupe au premier plan
(`ps -o tpgid=`), puis ses membres et tous leurs descendants avec uid réel/effectif
(`/proc/<pid>/status`, ligne `Uid:`). Le pilote attend 3 s après la commande (invite du mot de
passe), envoie la saisie, attend 3 s encore. Lecture seule, aucun signal. Les résultats sont dans
`$SORTIE/mesure.out` et `mesure.marques`.

**Période réelle** : le script lance plusieurs processus par cycle (`ps`, `awk`, `cat`), donc la
période dépasse `INTERVALLE`. Mesuré dans la VM sans pause (`INTERVALLE=0`) : environ 120 ms par
cycle au repos, 140 ms avec `sudo` en cours. Période effective : environ 0,33 s pour le défaut
(0,2 s), environ 0,15 s pour `INTERVALLE=0.02`. Un flash plus court que cela peut échapper.

## Observations

« réel/effectif ». Seuls les processus présents plus d'un instant sont listés ; les flashs
sont traités plus bas.

| Programme | Phase | Processus vus (comm : réel/effectif) |
|---|---|---|
| `sudo -i` | mot de passe demandé | `sudo` 1000/0 |
| `sudo -i` | authentifié | `sudo` 1000/0 ; `sudo` 1000/0 (enfant, pty) ; `bash` **0/0** |
| `su -` | mot de passe demandé | `su` 1000/0 |
| `su -` | authentifié | `bash` **0/0** (seul ; `su` a disparu, pas de pty) |
| `sudo vim /tmp/x` | mot de passe demandé | `sudo` 1000/0 |
| `sudo vim /tmp/x` | authentifié | `sudo` 1000/0 ; `sudo` 1000/0 ; `vim` **0/0** |
| `sudo less /etc/hostname` | mot de passe demandé | `sudo` 1000/0 |
| `sudo less /etc/hostname` | authentifié | `sudo` 1000/0 ; `sudo` 1000/0 ; `less` **0/0** |
| `sudo -s` | mot de passe demandé | `sudo` 1000/0 |
| `sudo -s` | authentifié | `sudo` 1000/0 ; `sudo` 1000/0 ; `bash` **0/0** |
| `run0 sleep 4` | invite polkit | `run0` 1000/1000, `pkttyagent` 1000/1000, `polkit-agent-he` 1000/0 (le processus root est hors du terminal : non vu, comme prévu au §4.2 ter) |
| `pkexec`, `doas` | — | non installés, non mesurés |

Retour au shell (`exit`, `:q`, `q`) : groupe au premier plan = le shell de l'onglet, 1000/1000.

### Flash d'uid réel 0 hors authentification

Un enfant de `sudo` / `su` apparaît brièvement avec l'uid réel 0 : **`unix_chkpwd`** (assistant
de PAM, setuid, environ 100 à 300 ms), lancé par `pam_unix`. Mesures à `INTERVALLE=0.02` :

- au lancement de `sudo` et de `su -` (avant l'invite) : `unix_chkpwd 0/0` ;
- à l'envoi d'un mot de passe, **juste ou faux** (vérification) : `unix_chkpwd 0/0`.

### Mot de passe faux et Ctrl+C (mesurés, `INTERVALLE=0.02`)

| Cas | Processus d'uid réel 0 vus |
|---|---|
| `sudo -i`, mot de passe faux, puis Ctrl+C | seulement `unix_chkpwd` 0/0 (lancement, vérification) ; `sudo` reste 1000/0 ; au retour, `sudo` sans uid lisible (en sortie) puis `bash` 1000/1000 |
| `sudo -i`, Ctrl+C à l'invite | aucun (`sudo` 1000/0 seul, puis `bash` 1000/1000) (la mesure de ce cas n'a pas vu `unix_chkpwd`, flash probablement plus court que la période) |
| `su -`, mot de passe faux, puis Ctrl+C | seulement `unix_chkpwd` 0/0 ; `su` 1000/0 ; retour à `bash` 1000/1000 |
| `su -`, Ctrl+C à l'invite | aucun processus d'uid réel 0 ; retour à `bash` 1000/1000 |

Rien d'autre que `unix_chkpwd` n'a l'uid réel 0 hors authentification réussie.

### Pourquoi `su` disparaît du groupe au premier plan

`su -` ne fait pas `exec` : mesuré par un pilote qui lance `su -` directement (pid 20629), le
shell root affiche `echo $$` = 20633, un autre pid. `su` crée un enfant qui devient le groupe au
premier plan du terminal ; `su` reste son parent, dans l'ancien groupe, qui n'est plus au premier
plan. La règle (groupe au premier plan et descendants) voit donc le `bash` 0/0 directement.

## Conclusion

- Pendant l'invite, `sudo`, `su`, `run0` et leurs auxiliaires ont l'uid réel 1000 **sauf
  l'assistant `unix_chkpwd`** (uid réel 0, 100 à 300 ms, à l'ouverture de l'invite et à la
  vérification d'un mot de passe, juste ou faux). L'uid effectif 0 de `sudo`/`su` est bien le
  piège que la règle écarte.
- Après authentification, un processus d'uid réel 0 est présent dans le groupe au premier plan
  ou ses descendants (le shell, `vim`, `less`), y compris derrière le pty de `sudo` (les
  descendants sont nécessaires). **Vrai.**
- **Verdict** : la règle telle qu'écrite (« un processus d'uid réel 0 ») viole l'objectif
  « jamais ROOT pendant la demande de mot de passe », à cause de `unix_chkpwd`. Elle est
  corrigée en **ignorant les assistants d'authentification** (le §4.1 de la spec le dit
  désormais).
- **Noms à ignorer** (`comm`) : `unix_chkpwd`, `unix_update`, `polkit-agent-helper-1`. Le
  noyau tronque `comm` à 15 caractères : `polkit-agent-helper-1` apparaît comme
  **`polkit-agent-he`** (vu avec `run0`), la comparaison doit donc se faire sur le préfixe de
  15 caractères. `unix_update` n'a pas été observé (il sert au changement de mot de passe).
  Un délai de confirmation (deux contrôles) ne suffit pas : un flash de 100 à 300 ms peut durer
  plus de 250 ms.

**Conséquence (relevée le 2026-12-13)** : la règle `NOPASSWD` n'a pas été rétablie après la
mesure, et le mot de passe jetable n'a pas été conservé. Dans la VM Sway, `sudo` demande donc un
mot de passe : l'arrêt propre de `scripts/vm.sh sway arreter` échoue. `arreter` le signale
désormais, vérifie que QEMU s'arrête et, sinon, l'arrête par son pid. Pour retrouver un sudo
sans mot de passe, recréer la VM (`scripts/vm.sh sway creer`).

