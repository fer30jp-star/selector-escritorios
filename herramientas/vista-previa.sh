#!/bin/bash
# Captura un perfil en una sesión virtual, sin tocar el escritorio real ni mostrar tus ventanas.
# Uso: vista-previa.sh <perfil> <salida.png> [imagen de fondo] [órdenes extra dentro de la sesión]
P=~/.local/share/escritorios/$1; OUT=$(realpath -m "$2"); W=$3; EXTRA=$4
[ -d "$P/archivos" ] || { echo "No existe el perfil «$1»"; exit 1; }
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
cp "$P"/archivos/* "$T"/; cp -r ~/.config/{kdedefaults,menus,kactivitymanagerdrc,konsolerc} "$T"/ 2>/dev/null
A=$T/plasma-org.kde.plasma.desktop-appletsrc
sed -i 's/=org.waywallen.kde$/=org.kde.image/' "$A"
[ -n "$W" ] && python3 - "$A" "$W" <<'PY'
import sys,re
p,w=sys.argv[1:]; t=open(p).read()
for c in re.findall(r'^\[Containments\]\[(\d+)\]\n(?:(?!\[).*\n)*?plugin=org.kde.plasma.folder',t,re.M):
    h=f'[Containments][{c}][Wallpaper][org.kde.image][General]'
    t=re.sub(re.escape(h)+r'\n(?:(?!\[).*\n)*','',t); t+=f'\n{h}\nImage=file://{w}\n'
open(p,'w').write(t)
PY
sed -i 's/^Active=true/Active=false/' "$T/kwinrc"
cat > "$T/dentro.sh" <<IN
export QT_FORCE_STDERR_LOGGING=1 XDG_CURRENT_DESKTOP=KDE QT_QPA_PLATFORM=wayland
dbus-update-activation-environment WAYLAND_DISPLAY DISPLAY QT_QPA_PLATFORM XDG_CONFIG_HOME XDG_CURRENT_DESKTOP
foto(){ spectacle -b -n -f -o "\$1"; sleep 2; }
plasmashell --no-respawn > "$T/registro" 2>&1 & sleep 9
foto "$OUT"
$EXTRA
grep -E 'plasmoids/(p5|nar|esc|cae)\.' "$T/registro" >&3
IN
export XDG_CONFIG_HOME=$T; unset WAYLAND_DISPLAY DISPLAY
timeout 70 dbus-run-session -- kwin_wayland --virtual --width 1920 --height 1080 --no-lockscreen --socket wayland-vista-$$ --exit-with-session "bash $T/dentro.sh" 3>&1 >/dev/null 2>&1
[ -s "$OUT" ]
