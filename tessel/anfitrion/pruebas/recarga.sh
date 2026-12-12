#!/bin/bash
# En un tessel-wc headless: abre un perfil, comprueba la instancia única y la recarga al cambiar el archivo, y saca capturas.
# Uso: recarga.sh perfil carpeta-de-salida
P=$1; OUT=$(realpath -m "$2"); mkdir -p "$OUT"
A=$(dirname "$(realpath "$0")")/..
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
mkdir -p "$T/wc"; echo '<?xml version="1.0"?><labwc_config><desktops number="3"/></labwc_config>' > "$T/wc/rc.xml"
cp ~/.local/share/escritorios/$P/tessel/widgets.json "$T/widgets.json"
L=~/.local/opt/layer-shell-qt/usr/lib64
cat > "$T/dentro.sh" <<IN
wlr-randr --output HEADLESS-1 --custom-mode 1920x1080
export LD_LIBRARY_PATH=$L QT_PLUGIN_PATH=$L/qt6/plugins:/usr/lib64/qt6/plugins
python3 "$A/anfitrion.py" --config "$T/widgets.json" > "$OUT/registro.txt" 2>&1 &
sleep 6; grim "$OUT/1-perfil.png"
echo "--- segundo arranque:" >> "$OUT/registro.txt"
python3 "$A/anfitrion.py" --config "$T/widgets.json" >> "$OUT/registro.txt" 2>&1
sleep 3
echo "--- cambio el archivo (dejo solo el primero, movido):" >> "$OUT/registro.txt"
python3 -c "import json;l=json.load(open('$T/widgets.json'));l=l[:1];l[0]['x']=700;l[0]['y']=400;json.dump(l,open('$T/widgets.json','w'))"
sleep 4; grim "$OUT/2-recargado.png"
IN
env -u WAYLAND_DISPLAY -u DISPLAY WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 QT_QUICK_BACKEND=software \
  timeout 60 dbus-run-session -- tessel-wc -C "$T/wc" -S "bash $T/dentro.sh" >/dev/null 2>&1
grep -v portal "$OUT/registro.txt"
