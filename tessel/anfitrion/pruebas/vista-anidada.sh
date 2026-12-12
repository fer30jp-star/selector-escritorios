#!/bin/bash
# Prueba el anfitrión en un tessel-wc sin pantalla (headless, pixman: solo CPU) y saca una captura con grim.
# No toca ni captura la pantalla real. Uso: vista-anidada.sh salida.png [widgets.json] [segundos]
OUT=$(realpath -m "$1"); CFG=${2:-}; S=${3:-6}
A=$(dirname "$(realpath "$0")")/..
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
# Carpetas propias para los sockets: wayland/dbus van a XDG_RUNTIME_DIR y QLocalServer (instancia única) a TMPDIR;
# con las de verdad, el anfitrión de prueba hablaría con el que ya corre en /tmp y /run/user.
mkdir -m 700 "$T/run" "$T/tmp"
mkdir -p "$T/wc"; echo '<?xml version="1.0"?><labwc_config><desktops number="3"/></labwc_config>' > "$T/wc/rc.xml"
[ -n "$CFG" ] && cp "$CFG" "$T/widgets.json"
L=~/.local/opt/layer-shell-qt/usr/lib64
PROG="$A/anfitrion.py"; [ "$PRUEBA" = arrastre ] && PROG="$A/pruebas/arrastre.py"
cat > "$T/dentro.sh" <<IN
wlr-randr --output HEADLESS-1 --custom-mode 1280x720
LD_LIBRARY_PATH=$L QT_PLUGIN_PATH=$L/qt6/plugins:/usr/lib64/qt6/plugins python3 "$PROG" --config "$T/widgets.json" --ejemplo > "$T/registro" 2>&1 &
sleep $S
grim "$OUT"
IN
env -u WAYLAND_DISPLAY -u DISPLAY -u DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR="$T/run" TMPDIR="$T/tmp" WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 QT_QUICK_BACKEND=software \
  timeout 60 dbus-run-session -- tessel-wc -C "$T/wc" -S "bash $T/dentro.sh" >/dev/null 2>&1
cat "$T/registro"
[ -s "$OUT" ]
