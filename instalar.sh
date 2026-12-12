#!/bin/bash
# Compila e instala el selector, los widgets y los temas. No necesita sudo ni cambia tu escritorio.
set -e
cd "$(dirname "$(realpath "$0")")"
B=~/.local/bin A=~/.local/share/applications D=~/.local/share/escritorios
falta=""
for c in plasmashell kpackagetool6 python3 qdbus; do command -v $c >/dev/null || falta="$falta $c"; done
python3 -c "import cairo" 2>/dev/null || falta="$falta python3-cairo"
[ -d bin ] || command -v cargo >/dev/null || falta="$falta cargo"
[ -z "$falta" ] || { echo "Falta instalar:$falta"; exit 1; }
if [ -d bin ]; then R=bin; else cargo build --release; R=target/release; fi # el paquete trae los programas hechos
mkdir -p "$B" "$A" "$D" ~/.local/share/fonts/SelectorEscritorios ~/Pictures/Wallpapers
for f in fuentes/*.ttf; do fc-list | grep -q "/$(basename "$f")" || cp "$f" ~/.local/share/fonts/SelectorEscritorios/; done
fc-cache -f >/dev/null 2>&1 || true
[ ! -d imagenes ] || cp -n imagenes/* ~/Pictures/Wallpapers/
for b in escritorio juegos sonido selector-escritorios; do install -m755 "$R/$b" "$B/.$b.nuevo"; mv "$B/.$b.nuevo" "$B/$b"; done
plasmoides/instalar.sh
install -m644 herramientas/icono.svg "$D/icono.svg"
entrada() { # archivo, nombre, comentario, orden, atajo
cat > "$A/$1.desktop" <<FIN
[Desktop Entry]
Type=Application
Name=$2
Comment=$3
Exec=$B/$4
Icon=$D/icono.svg
Categories=Utility;Settings;
Keywords=escritorio;tema;persona;persona3;naruto;caelestia;
Terminal=false
StartupNotify=false
X-KDE-Shortcuts=$5
FIN
}
entrada selector-escritorios "Selector de escritorios" "Elige entre tus escritorios" selector-escritorios "Meta+Alt+E"
entrada escritorio-alternar "Escritorio anterior" "Vuelve al último escritorio usado" "escritorio alternar" "Meta+Alt+5"
kbuildsycoca6 >/dev/null 2>&1 || true
[ -d "$D/original" ] || "$B/escritorio" guardar original # tu escritorio de siempre, por si quieres volver
for t in persona5 persona3 naruto caelestia; do python3 "temas/$t/gen.py"; done
for t in persona5 persona3 naruto caelestia caelestia-oscuro; do
    [ -d "$D/$t" ] || "$B/escritorio" importar "perfiles/$t.escritorio"
done
echo "Listo. Abre «Selector de escritorios» en el menú, o pulsa Meta+Alt+E."
