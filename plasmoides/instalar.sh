#!/bin/bash
# Copia las piezas comunes a cada widget y los instala o actualiza.
cd "$(dirname "$0")" || exit 1
python3 derivar_naruto.py || exit 1
for p in p5.* nar.*; do
    [ -f "$p/metadata.json" ] || continue
    cp comun/*.qml "$p/contents/ui/"
    case $p in nar.*) cp comun-nar/*.qml "$p/contents/ui/";; esac
    kpackagetool6 -t Plasma/Applet -u "$p" >/dev/null 2>&1 || kpackagetool6 -t Plasma/Applet -i "$p" || exit 1
done
