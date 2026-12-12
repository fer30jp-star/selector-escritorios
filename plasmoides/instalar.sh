#!/bin/bash
# Copia las piezas comunes a cada widget y los instala o actualiza.
# --solo-generar: los deja listos sin instalarlos en Plasma (Tessel los toma de aquí con `widgets.py --destino tessel`).
cd "$(dirname "$0")" || exit 1
python3 derivar.py && python3 widgets.py || exit 1
for t in p5 p3 nar cae; do cp $t.juegos/contents/ui/JuegosPantalla.qml $t.menu/contents/ui/; done
for p in p5.* p3.* nar.* esc.* cae.*; do
    [ -f "$p/metadata.json" ] || continue
    cp comun/*.qml "$p/contents/ui/"
    case $p in esc.*) cp comun-esc/*.qml "$p/contents/ui/";; p3.*) cp comun-p3/*.qml "$p/contents/ui/";; nar.*) cp comun-nar/*.qml "$p/contents/ui/";; cae.*) cp comun-cae/* "$p/contents/ui/";; esac
    [ "$1" = --solo-generar ] && continue
    kpackagetool6 -t Plasma/Applet -u "$p" >/dev/null 2>&1 || kpackagetool6 -t Plasma/Applet -i "$p" || exit 1
done
