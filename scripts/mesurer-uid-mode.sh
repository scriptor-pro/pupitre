#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Mesure de la règle « uid réel » du mode par onglet (spec §4.1). Lecture seule, aucun signal.
# Usage : scripts/mesurer-uid-mode.sh <pid-du-shell>
# Toutes les 200 ms : groupe au premier plan du terminal du shell, puis pour les membres de ce
# groupe et tous leurs descendants : pid, comm, uid réel, uid effectif (/proc/<pid>/status).
# INTERVALLE=0.02 pour un échantillonnage plus fin (défaut 0.2 s).
# N'écrit une ligne que lorsque l'état change. S'arrête quand le shell disparaît.
set -u
pid="${1:?usage : $0 <pid-du-shell>}"

descendants() { # pid -> lui-même et tous ses descendants
  local p="$1" f
  echo "$p"
  for f in $(ps -o pid= --ppid "$p" 2>/dev/null); do descendants "$f"; done
}

dernier=""
while [ -d "/proc/$pid" ]; do
  pg="$(ps -o tpgid= -p "$pid" 2>/dev/null | tr -d ' ')"
  sortie=""
  if [ -n "$pg" ] && [ "$pg" != "-1" ]; then
    for m in $(ps -e -o pid=,pgid= | awk -v g="$pg" '$2==g {print $1}'); do
      for p in $(descendants "$m"); do
        [ -r "/proc/$p/status" ] || continue
        comm="$(cat "/proc/$p/comm" 2>/dev/null)"
        uids="$(awk '/^Uid:/ {print "reel=" $2 " effectif=" $3}' "/proc/$p/status" 2>/dev/null)"
        sortie+="  $p $comm $uids"$'\n'
      done
    done
    sortie="$(printf '%s' "$sortie" | sort -u)"
  fi
  inst="premier-plan=$pg"$'\n'"$sortie"
  if [ "$inst" != "$dernier" ]; then
    printf '%s %s\n' "$(date +%T.%N | cut -c1-12)" "$inst"
    dernier="$inst"
  fi
  sleep "${INTERVALLE:-0.2}"
done
