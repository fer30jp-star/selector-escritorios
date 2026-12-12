#!/bin/bash
# Quita la aplicación y sus widgets. Antes hay que volver al escritorio «original». Los escritorios guardados no se borran.
B=~/.local/bin D=~/.local/share/escritorios
[ "$("$B/escritorio" actual)" = original ] || { echo "Primero entra al escritorio «original»: escritorio usar original"; exit 1; }
for p in ~/.local/share/plasma/plasmoids/{p5,p3,nar,esc,cae}.*; do [ -d "$p" ] && grep -q "Selector de escritorios" "$p/metadata.json" && kpackagetool6 -t Plasma/Applet -r "$(basename "$p")" >/dev/null 2>&1; done
rm -f "$B"/{escritorio,juegos,sonido,temas,selector-escritorios} ~/.local/share/applications/{selector-escritorios,escritorio-alternar}.desktop
rm -rf ~/.local/share/fonts/SelectorEscritorios
echo "Quitado. Tus escritorios guardados siguen en $D"
