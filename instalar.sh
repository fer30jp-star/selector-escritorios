#!/bin/bash
# Compila e instala el selector, los widgets y los temas. No necesita sudo ni cambia tu escritorio.
set -e
cd "$(dirname "$(realpath "$0")")"
B=~/.local/bin A=~/.local/share/applications D=~/.local/share/escritorios
cargo build --release
mkdir -p "$B" "$A" "$D"
for b in escritorio juegos sonido selector-escritorios; do install -m755 "target/release/$b" "$B/.$b.nuevo"; mv "$B/.$b.nuevo" "$B/$b"; done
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
Keywords=escritorio;tema;persona;naruto;
Terminal=false
StartupNotify=false
X-KDE-Shortcuts=$5
FIN
}
entrada selector-escritorios "Selector de escritorios" "Elige entre tus escritorios" selector-escritorios "Meta+Alt+E"
entrada escritorio-alternar "Escritorio anterior" "Vuelve al último escritorio usado" "escritorio alternar" "Meta+Alt+5"
kbuildsycoca6 >/dev/null 2>&1 || true
# La primera vez se guarda tu escritorio tal como está, como «original».
[ -d "$D/original" ] || "$B/escritorio" guardar original
for t in persona5 naruto; do
    [ -f "temas/$t/gen.py" ] && python3 "temas/$t/gen.py"
done
echo "Listo. Crea los perfiles con temas/*/crear_perfil.py (una vez) y ábrelos con Meta+Alt+E."
