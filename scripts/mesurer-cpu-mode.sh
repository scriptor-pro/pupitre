#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Mesure le processeur de pupitre-fond et de pupitre pendant 30 s, dans un écran virtuel isolé.
# Usage : scripts/mesurer-cpu-mode.sh DOSSIER_BINAIRES SCENARIO [SECONDES]
#   SCENARIO : repos | flux | faux-sudo
#     repos     : invite d'un shell au repos
#     flux      : sortie continue (`seq 1 5000000` en boucle)
#     faux-sudo : un faux « sudo » (script du même nom) au premier plan, au repos : le fond
#                 sonde alors le mode à chaque contrôle (chemin « élévateur présent »)
# Rien n'approche la session du porteur : Xvfb privé, HOME et XDG_RUNTIME_DIR jetables,
# bus D-Bus propre, socket du fond propre. Affiche : « fond_pct pupitre_pct ».
set -euo pipefail
[ $# -ge 2 ] || { echo "usage : $0 DOSSIER_BINAIRES repos|flux|faux-sudo [SECONDES]" >&2; exit 2; }
case $2 in repos|flux|faux-sudo) ;; *) echo "scénario inconnu : $2" >&2; exit 2 ;; esac
bin=$(realpath "$1"); scenario=$2; duree=${3:-30}
# Le dossier jetable est créé avant xvfb-run pour que le bus D-Bus et gvfs héritent déjà de
# l'environnement isolé (jamais de /run/user/UID du porteur).
tmp=${PUPITRE_MESURE_TMP:-$(mktemp -d)}; export PUPITRE_MESURE_TMP=$tmp
pid_fond=""
# Le fond se détache de l'interface : on l'arrête aussi, et seulement lui (identifié plus bas).
trap 'kill $(jobs -p) $pid_fond 2>/dev/null || true; fusermount3 -uz "$tmp/run/doc" 2>/dev/null; rm -rf "$tmp"' EXIT
export HOME=$tmp/home XDG_CONFIG_HOME=$tmp/home/.config XDG_RUNTIME_DIR=$tmp/run
export XDG_DATA_HOME=$tmp/home/.local/share XDG_CACHE_HOME=$tmp/home/.cache
export GIO_USE_VFS=local GDK_DEBUG=no-portals GDK_BACKEND=x11 LANGUAGE=fr
unset WAYLAND_DISPLAY SSH_AUTH_SOCK DBUS_SESSION_BUS_ADDRESS GRESOURCE_OVERLAY
mkdir -p "$HOME" "$XDG_RUNTIME_DIR" "$tmp/bin"; chmod 700 "$XDG_RUNTIME_DIR"
if [ -z "${PUPITRE_MESURE_INTERNE:-}" ]; then
  command -v xvfb-run >/dev/null || { echo "xvfb-run manquant" >&2; exit 1; }
  export PUPITRE_MESURE_INTERNE=1
  exec xvfb-run -a -s "-screen 0 1280x800x24" dbus-run-session -- "$0" "$bin" "$scenario" "$duree"
fi
printf '#!/bin/sh\nsh -i\n' > "$tmp/bin/sudo"; chmod +x "$tmp/bin/sudo"
export PUPITRE_FOND=$bin/pupitre-fond
"$bin/pupitre" >"$tmp/pupitre.log" 2>&1 &
pid_ui=$!
fenetre=""
for _ in $(seq 1 40); do
  fenetre=$(xdotool search --pid "$pid_ui" 2>/dev/null | tail -1 || true)
  [ -n "$fenetre" ] && break; sleep 0.5
done
[ -n "$fenetre" ] || { echo "pas de fenêtre" >&2; cat "$tmp/pupitre.log" >&2; exit 1; }
sleep 3
xdotool windowfocus "$fenetre" 2>/dev/null || true
saisir() { xdotool type --delay 20 "$1"; xdotool key Return; }
case $scenario in
  repos) ;;
  flux) saisir 'while :; do seq 1 5000000; done' ;;
  faux-sudo) saisir "PATH=$tmp/bin:\$PATH"; sleep 0.5; saisir 'sudo' ;;
  *) echo "scénario inconnu : $scenario" >&2; exit 1 ;;
esac
sleep 5
pid_fond=$(pgrep -u "$(id -u)" -x pupitre-fond | while read -r p; do
  tr '\0' ' ' < /proc/$p/environ 2>/dev/null | grep -q "XDG_RUNTIME_DIR=$XDG_RUNTIME_DIR" && echo "$p"; done | head -1)
[ -n "$pid_fond" ] || { echo "pupitre-fond introuvable" >&2; exit 1; }
ps -o pid,stat,comm -p "$pid_ui" >&2 || echo "ui disparu" >&2
ticks() { awk '{print $14+$15}' "/proc/$1/stat"; }
hz=$(getconf CLK_TCK)
f0=$(ticks "$pid_fond"); u0=$(ticks "$pid_ui"); sleep "$duree"
f1=$(ticks "$pid_fond"); u1=$(ticks "$pid_ui")
awk -v f="$((f1-f0))" -v u="$((u1-u0))" -v h="$hz" -v d="$duree" 'BEGIN{printf "%.2f %.2f\n", 100*f/h/d, 100*u/h/d}'
