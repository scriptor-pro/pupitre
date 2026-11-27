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

Un shell `bash -i` est lancé dans un pseudo-terminal (script Python `pty.fork`, donc un
terminal de contrôle comme dans un onglet). `scripts/mesurer-uid-mode.sh <pid-du-shell>` tourne
à côté : toutes les 200 ms (puis à 20 ms pour une seconde série, `INTERVALLE=0.02`), groupe au
premier plan (`ps -o tpgid=`), puis ses membres et tous leurs descendants avec uid réel/effectif
(`/proc/<pid>/status`, ligne `Uid:`). Le pilote attend 3 s après la commande (invite du mot de
passe), puis envoie le mot de passe et attend 3 s encore. Lecture seule, aucun signal.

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

Au niveau 20 ms et 200 ms, un enfant de `sudo` / `su` apparaît brièvement avec l'uid réel 0 :
**`unix_chkpwd`** (assistant de PAM, setuid, 100 à 300 ms), lancé par `pam_unix` :

- au lancement de `su -` (avant l'invite) : `7098 unix_chkpwd 0/0` ;
- au lancement de `sudo less` (avant l'invite) : `3079 unix_chkpwd 0/0` ;
- à l'envoi du mot de passe (vérification), pour `sudo -i` : `6158 unix_chkpwd 0/0`.

Un mot de passe faux ferait donc aussi apparaître ce flash. Il n'a pas été vu à chaque essai à
200 ms (trop bref pour l'échantillonnage) : il peut se produire à chaque `sudo`/`su`.

## Conclusion

- Pendant l'invite, `sudo`, `su`, `run0` et ses auxiliaires ont tous l'uid réel 1000 (l'uid
  effectif 0 de `sudo`/`su` est bien le piège écarté par la règle). **Vrai.**
- Après authentification, un processus d'uid réel 0 est présent dans le groupe au premier plan
  ou ses descendants (le shell, `vim`, `less`), y compris derrière le pty de `sudo`
  (descendants nécessaires). **Vrai.**
- **Mais la règle brute n'est pas tout à fait exacte** : `unix_chkpwd` (uid réel 0) donne un
  faux ROOT de 100 à 300 ms pendant l'invite ou la vérification. À 250 ms de période, il peut
  être vu une fois.

**Règle corrigée proposée** : ROOT si un descendant du groupe au premier plan a l'uid réel 0
**et** n'est pas un assistant d'authentification connu (`unix_chkpwd`, et par prudence
`pam_*`, `polkit-agent-helper-1`), **ou** — alternative sans liste — si l'état « uid réel 0 »
est vu sur deux contrôles consécutifs (≥ 250 ms) avant de basculer en ROOT. Les deux se
combinent bien ; la liste d'exclusion est la plus simple et déterministe. Le §4.1 et la Task 2
du plan n'ont pas été modifiés (à décider par l'appelant).
