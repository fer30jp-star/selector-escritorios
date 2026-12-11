#!/bin/bash
# Correr UNA VEZ al entrar por primera vez a Tessel: atajos del selector y el perfil en uso.
set -e
RC=~/.config/tessel-wc/rc.xml
if [ ! -f "$RC" ]; then
  for d in /etc/xdg/tessel-wc/rc.xml /usr/share/tessel/tessel-wc/rc.xml; do [ -f "$d" ] && { mkdir -p "${RC%/*}"; cp "$d" "$RC"; break; }; done
fi
if [ -f "$RC" ] && ! grep -q 'selector-escritorios' "$RC"; then
  cp "$RC" "$RC.antes-selector"
  python3 - "$RC" <<'P'
import sys
p = sys.argv[1]; t = open(p).read()
atajos = ('    <keybind key="W-A-e"><action name="Execute" command="selector-escritorios"/></keybind>\n'
          '    <keybind key="W-A-5"><action name="Execute" command="escritorio alternar"/></keybind>\n')
if '</keyboard>' not in t:
    sys.exit('rc.xml sin <keyboard>; agrega los atajos a mano')
open(p, 'w').write(t.replace('</keyboard>', atajos + '  </keyboard>', 1))
P
  pkill -HUP -x tessel-wc || true   # labwc relee rc.xml con SIGHUP
  echo "Atajos: Meta+Alt+E selector, Meta+Alt+5 escritorio anterior."
fi
n=$(escritorio actual)
rm -f ~/.local/share/escritorios/actual
escritorio usar "${n:-persona5}"
