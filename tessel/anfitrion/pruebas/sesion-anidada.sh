#!/bin/bash
# Sesión de prueba: tessel-wc sin pantalla (headless, pixman) con DOS salidas de 1920x1080, en segundo plano,
# con XDG_RUNTIME_DIR, TMPDIR, bus de D-Bus y carpeta de escritorios propios: no toca la sesión real.
# Deja en $T/env las variables para hablarle desde fuera (source "$T/env"; luego grim, wlrctl, programas…).
# Las órdenes que lanzarían algo se apuntan en $T/registro.log (ESCRITORIOS_REGISTRO) en vez de ejecutarse.
#   sesion-anidada.sh CARPETA PERFIL     → arranca (CARPETA vacía o nueva) y vuelve
#   sesion-anidada.sh CARPETA --parar    → la cierra (todo lo que corre con su XDG_RUNTIME_DIR)
set -e
T=$(realpath -m "$1"); P=${2:-persona5}
if [ "$P" = --parar ]; then
    # dos pasadas: los ayudantes de tessel (red, tiempo, teclado, impresoras) pueden arrancar mientras se cierra
    for _ in 1 2 3; do
        for p in $(pgrep -u "$USER"); do grep -qz "^XDG_RUNTIME_DIR=$T/run\$" /proc/$p/environ 2>/dev/null && kill $p 2>/dev/null; done
        sleep 1
    done
    fusermount -u "$T/run/doc" 2>/dev/null; exit 0
fi
mkdir -p "$T"; mkdir -m 700 -p "$T/run" "$T/tmp" "$T/wc" "$T/esc/$P/tessel"
# sin menú al pulsar en el fondo: un clic de prueba que caiga fuera no debe dejar un menú que se quede el ratón
cat > "$T/wc/rc.xml" <<'RC'
<?xml version="1.0"?><labwc_config><desktops number="3"/><mouse><default/><context name="Root">
<mousebind button="Left" action="Press"><action name="None"/></mousebind>
<mousebind button="Right" action="Press"><action name="None"/></mousebind>
<mousebind button="Middle" action="Press"><action name="None"/></mousebind>
</context></mouse></labwc_config>
RC
# copia del perfil: el anfitrión guarda ahí lo que cambie (posiciones, ajustes)
cp ~/.local/share/escritorios/"$P"/tessel/widgets.json "$T/esc/$P/tessel/widgets.json"
[ -d ~/.local/share/escritorios/"$P"/archivos ] && ln -sfn ~/.local/share/escritorios/"$P"/archivos "$T/esc/$P/archivos"
echo "$P" > "$T/esc/actual-tessel"; echo "$P" > "$T/esc/actual"
# bus propio sin activación de servicios: así no arrancan portales (ni el FUSE de documentos) dentro de la prueba
cat > "$T/bus.conf" <<BUS
<!DOCTYPE busconfig PUBLIC "-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN" "http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd">
<busconfig><type>session</type><listen>unix:dir=$T/run</listen><auth>EXTERNAL</auth>
<policy context="default"><allow send_destination="*" eavesdrop="true"/><allow eavesdrop="true"/><allow own="*"/></policy></busconfig>
BUS
L=~/.local/opt/layer-shell-qt/usr/lib64
cat > "$T/dentro.sh" <<IN
wlr-randr --output HEADLESS-1 --custom-mode 1920x1080 --pos 0,0 --output HEADLESS-2 --custom-mode 1920x1080 --pos 1920,0
env | grep -E '^(WAYLAND_DISPLAY|DBUS_SESSION_BUS_ADDRESS)=' | sed 's/^/export /' > "$T/env.dentro"
exec sleep infinity
IN
cat > "$T/env" <<EN
unset DISPLAY
export XDG_RUNTIME_DIR="$T/run" TMPDIR="$T/tmp" ESCRITORIOS_DIR="$T/esc" ESCRITORIOS_REGISTRO="$T/registro.log"
export QT_QUICK_BACKEND=software QT_QPA_PLATFORM=wayland LD_LIBRARY_PATH=$L QT_PLUGIN_PATH=$L/qt6/plugins:/usr/lib64/qt6/plugins
export PERFIL_JSON="$T/esc/$P/tessel/widgets.json"
[ -f "$T/env.dentro" ] && . "$T/env.dentro"
EN
( env -u WAYLAND_DISPLAY -u DISPLAY -u DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR="$T/run" TMPDIR="$T/tmp" \
    WLR_BACKENDS=headless WLR_HEADLESS_OUTPUTS=2 WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 \
    dbus-run-session --config-file="$T/bus.conf" -- tessel-wc -C "$T/wc" -S "bash $T/dentro.sh" > "$T/wc.log" 2>&1 & echo $! > "$T/pid" )
for _ in $(seq 50); do [ -s "$T/env.dentro" ] && break; sleep 0.2; done
[ -s "$T/env.dentro" ] || { echo "tessel-wc no arrancó; ver $T/wc.log"; exit 1; }
echo "$T"
