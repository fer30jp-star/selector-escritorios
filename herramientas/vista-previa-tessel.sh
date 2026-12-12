#!/bin/bash
# Vista previa de un perfil en Tessel: tessel-wc sin pantalla (headless) y grim.
# Nunca toca ni captura la pantalla real: el compositor no tiene salidas físicas ni ve tus ventanas,
# la configuración es una copia temporal y D-Bus es una sesión aparte.
# Uso: vista-previa-tessel.sh <perfil> <salida.png> [imagen de fondo] [órdenes extra dentro de la sesión]
P=~/.local/share/escritorios/$1; OUT=$(realpath -m "$2"); W=$3; EXTRA=$4
[ -d "$P" ] || { echo "No existe el perfil «$1»"; exit 1; }
T=$(mktemp -d); trap 'fusermount -uqz "$T/run/doc" 2>/dev/null; rm -rf "$T" 2>/dev/null' EXIT
C=$T/config; mkdir -p "$C" "$T/wc"; mkdir -m 700 "$T/run"   # run propio: sus sockets (tessel-shell.sock…) no pisan los reales
cp -r ~/.config/tessel "$C"/; cp -r ~/.config/gtk-3.0 ~/.config/gtk-4.0 "$C"/ 2>/dev/null
rm -f "$C/tessel/shell/wallpapers.json"
# Fondo: el que se pase o el primero del perfil (tessel.json → fondos)
[ -z "$W" ] && [ -f "$P/tessel.json" ] && W=$(python3 -c '
import json,sys,os
f=json.load(open(sys.argv[1])).get("fondos") or {}
for v in f.values():
    a=v.get("archivo","")
    if os.path.isfile(a): print(a); break' "$P/tessel.json")
# Dock y colores GTK del perfil
python3 - "$P" "$C" <<'PY'
import json,sys,os,shutil
p,c=sys.argv[1:]; d=c+'/tessel/dock/config.json'
cfg=json.load(open(d)) if os.path.exists(d) else {}
for f in (p+'/tessel.json', p+'/tessel/dock.json'):
    if os.path.exists(f):
        j=json.load(open(f)); cfg.update(j.get('dock',{}) if f.endswith('tessel.json') else j)
os.makedirs(os.path.dirname(d),exist_ok=True); json.dump(cfg,open(d,'w'),indent=1)
css=p+'/tessel/gtk/colors.css'
if os.path.exists(css):
    for g in ('gtk-3.0','gtk-4.0'):
        os.makedirs(f'{c}/{g}',exist_ok=True); shutil.copy(css,f'{c}/{g}/colors.css')
PY
# Tema de ventanas, esquema claro/oscuro, iconos y cursor como hace tessel/aplicar.py, pero en la copia
python3 - "$P" "$T" <<'PY2'
import json,sys,os,re
p,t=sys.argv[1:]; a={}
if os.path.exists(p+'/tessel/apariencia.json'): a=json.load(open(p+'/tessel/apariencia.json'))
rc=open(os.path.expanduser('~/.config/tessel-wc/rc.xml')).read()
m=re.search(r'<theme>.*?</theme>',rc,re.S); tema=m.group(0) if m else '<theme></theme>'
if a:
    tema=re.sub(r'(<theme>)\s*<name>[^<]*</name>',r'\1',tema)
    tema=tema.replace('<theme>',f'<theme><name>{a["ventanas"]}</name>',1)
    tema=re.sub(r'<cornerRadius>\d+</cornerRadius>',f'<cornerRadius>{a["radio"]}</cornerRadius>',tema)
    tema=re.sub(r'(<font place="(?:Active|Inactive)Window">\s*<name>)[^<]*(</name>)',lambda x:x.group(1)+a['letra']+x.group(2),tema)
open(t+'/wc/rc.xml','w').write(f'<?xml version="1.0"?><labwc_config>{tema}</labwc_config>')
o=a.get('oscuro',True)
for g in ('gtk-3.0','gtk-4.0'):
    os.makedirs(f'{t}/config/{g}',exist_ok=True)
    open(f'{t}/config/{g}/settings.ini','w').write('[Settings]\ngtk-application-prefer-dark-theme=%d\n'%o
        +(f'gtk-icon-theme-name={a["iconos"]}\ngtk-cursor-theme-name={a["cursor"]}\n' if a else ''))
with open(t+'/entorno','w') as e:
    e.write(f'export ADW_DEBUG_COLOR_SCHEME={"prefer-dark" if o else "prefer-light"}\n')
    if a: e.write(f'export XCURSOR_THEME={a["cursor"]} XCURSOR_SIZE={a["cursor_tam"]}\n')
    # gsettings va al dconf de la sesión D-Bus aparte, que escribe en la copia ($XDG_CONFIG_HOME/dconf)
    gs='gsettings set org.gnome.desktop.interface'
    e.write(f'{gs} color-scheme {"prefer-dark" if o else "prefer-light"}\n')
    if a: e.write(f'{gs} icon-theme {a["iconos"]}; {gs} cursor-theme {a["cursor"]}\n')
PY2
cat > "$T/dentro.sh" <<IN
. "$T/entorno"
wlr-randr --output HEADLESS-1 --custom-mode 1920x1080
/usr/lib/tessel/tessel-shell > "$T/registro" 2>&1 &
/usr/lib/tessel/tessel-dock >> "$T/registro" 2>&1 &
sleep 4
[ -n "$W" ] && /usr/lib/tessel/tessel-shell set --monitor all --file "$W" --mode Fill >> "$T/registro" 2>&1
# VISTA_VENTANAS=1: una ventana con marco del compositor (vlc, Qt) y otra GTK (ptyxis) para ver bordes y botones
if [ -n "\$VISTA_VENTANAS" ]; then
  command -v vlc >/dev/null && QT_QPA_PLATFORM=wayland vlc --no-qt-privacy-ask --no-video-title-show >> "$T/registro" 2>&1 &
  command -v ptyxis >/dev/null && ptyxis --new-window >> "$T/registro" 2>&1 &
  sleep 3
fi
sleep 4
grim "$OUT"
$EXTRA
IN
env -u WAYLAND_DISPLAY -u DISPLAY WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 \
  GSK_RENDERER=cairo GDK_BACKEND=wayland GTK_USE_PORTAL=0 XDG_CONFIG_HOME="$C" XDG_RUNTIME_DIR="$T/run" \
  timeout 60 dbus-run-session -- tessel-wc -C "$T/wc" -S "bash $T/dentro.sh" >/dev/null 2>&1
[ -s "$OUT" ]
