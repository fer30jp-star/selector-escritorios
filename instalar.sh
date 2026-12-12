#!/bin/bash
# Compila e instala el selector, los widgets y los temas. No necesita sudo.
# Sirve para KDE Plasma 6 y para Tessel (se detecta solo; ESCRITORIO_DESTINO=kde|tessel lo fuerza).
# No cambia tu escritorio: en Tessel solo añade atajos a rc.xml (con copia previa) y el arranque de los widgets.
set -e
cd "$(dirname "$(realpath "$0")")"
B=~/.local/bin A=~/.local/share/applications D=~/.local/share/escritorios
LSQ=~/.local/opt/layer-shell-qt QMLSIS=/usr/lib64/qt6/qml/org/kde/layershell
WC=~/.config/tessel-wc
tiene() { command -v "$1" >/dev/null; }

# ¿KDE o Tessel?
if [ -n "$ESCRITORIO_DESTINO" ]; then modo=$ESCRITORIO_DESTINO
elif [[ ":${XDG_CURRENT_DESKTOP,,}:" == *:tessel:* ]]; then modo=tessel
elif [[ ":${XDG_CURRENT_DESKTOP,,}:" == *:kde:* ]] && tiene plasmashell; then modo=kde
elif tiene plasmashell; then modo=kde
elif tiene tessel-wc; then modo=tessel
else echo "No encuentro KDE Plasma 6 ni Tessel."; exit 1; fi
case $modo in kde|tessel) ;; *) echo "ESCRITORIO_DESTINO debe ser kde o tessel"; exit 1;; esac
echo "Instalando para: $([ $modo = kde ] && echo 'KDE Plasma 6' || echo Tessel)"

falta="" aviso=""
tiene python3 || falta="$falta python3"
python3 -c "import cairo" 2>/dev/null || falta="$falta python3-cairo"
[ -d bin ] || tiene cargo || falta="$falta cargo"
if [ $modo = kde ]; then
    for c in plasmashell kpackagetool6 qdbus; do tiene $c || falta="$falta $c"; done
else
    for c in tessel-wc gsettings flock; do tiene $c || falta="$falta $c"; done
    python3 -c "import PySide6.QtQuick, PySide6.QtQml, PySide6.QtNetwork" 2>/dev/null || falta="$falta python3-pyside6"
    # layer-shell-qt: el del sistema, el ya extraído o uno que se baja ahora (sin sudo)
    lsq=""
    if [ ! -f "$QMLSIS/qmldir" ] && [ ! -f "$LSQ/usr/lib64/qt6/qml/org/kde/layershell/qmldir" ]; then
        lsq=bajar
        for c in dnf rpm2cpio cpio; do tiene $c || falta="$falta $c(para-layer-shell-qt)"; done
    fi
    tiene grim || aviso="$aviso grim(vista-previa)"
    tiene dbus-run-session || aviso="$aviso dbus-daemon(vista-previa)"
    tiene wpctl || aviso="$aviso wireplumber(volumen-de-los-widgets)"
    tiene wwrs || [ -x "$B/wwrs" ] || aviso="$aviso wwrs(fondos-de-Waywallen)"
fi
[ -z "$aviso" ] || echo "Opcional, no está:$aviso"
[ -z "$falta" ] || { echo "Falta instalar:$falta"; [ $modo = kde ] || echo "  (en Fedora/Nobara: sudo dnf install python3-pyside6 python3-cairo grim)"; exit 1; }

if [ -d bin ]; then R=bin; else cargo build --release; R=target/release; fi # el paquete trae los programas hechos
mkdir -p "$B" "$A" "$D" ~/.local/share/fonts/SelectorEscritorios ~/Pictures/Wallpapers
for f in fuentes/*.ttf; do fc-list | grep -q "/$(basename "$f")" || cp "$f" ~/.local/share/fonts/SelectorEscritorios/; done
fc-cache -f >/dev/null 2>&1 || true
[ ! -d imagenes ] || cp -n imagenes/* ~/Pictures/Wallpapers/
for b in escritorio juegos sonido selector-escritorios; do install -m755 "$R/$b" "$B/.$b.nuevo"; mv "$B/.$b.nuevo" "$B/$b"; done
[ $modo = kde ] && plasmoides/instalar.sh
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
if [ $modo = kde ]; then
    kbuildsycoca6 >/dev/null 2>&1 || true
    [ -d "$D/original" ] || "$B/escritorio" guardar original # tu escritorio de siempre, por si quieres volver
fi
for t in persona5 persona3 naruto caelestia; do python3 "temas/$t/gen.py"; done
nuevos=""
for t in persona5 persona3 naruto caelestia caelestia-oscuro; do
    [ -d "$D/$t" ] || { n=$("$B/escritorio" importar "perfiles/$t.escritorio"); nuevos="$nuevos ${n:-$t}"; }
done

if [ $modo = kde ]; then echo "Listo. Abre «Selector de escritorios» en el menú, o pulsa Meta+Alt+E."; exit 0; fi

# ------------------------------------------------------------------ Tessel
# layer-shell-qt sin sudo: el RPM de los repositorios del sistema, extraído en ~/.local/opt
if [ "$lsq" = bajar ]; then
    echo "Bajando layer-shell-qt (no está en el sistema)…"
    tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
    if dnf download -q --arch "$(uname -m)" --destdir "$tmp" layer-shell-qt >/dev/null 2>&1 \
       && ls "$tmp"/*.rpm >/dev/null 2>&1 && rpm -K --quiet "$tmp"/*.rpm; then
        rm -rf "$LSQ.nuevo"; mkdir -p "$LSQ.nuevo"
        for r in "$tmp"/*.rpm; do rpm2cpio "$r" | (cd "$LSQ.nuevo" && cpio -idm --quiet); done
        if [ -f "$LSQ.nuevo/usr/lib64/qt6/qml/org/kde/layershell/qmldir" ]; then
            touch "$LSQ.nuevo/.selector-escritorios"  # desinstalar.sh solo lo borra si lo bajó el selector
            rm -rf "$LSQ"; mv "$LSQ.nuevo" "$LSQ"; echo "  en $LSQ ($(basename "$tmp"/*.rpm .rpm))"
        else rm -rf "$LSQ.nuevo"; echo "  Aviso: el RPM no trae el módulo QML; los widgets no se verán."; fi
    else
        echo "  Aviso: no pude bajar layer-shell-qt (¿sin red?). Vuelve a ejecutar ./instalar.sh más tarde."
    fi
fi

# Piezas de Tessel: desde un clon de git se usan en su sitio; desde el paquete se copian
if [ -d .git ]; then T=$PWD/tessel
else
    T=~/.local/share/selector-escritorios/tessel
    mkdir -p "${T%/*}/herramientas"
    rm -rf "$T.nuevo"; cp -r tessel "$T.nuevo"
    rm -rf "$T.nuevo/anfitrion/pruebas"; find "$T.nuevo" -name __pycache__ -prune -exec rm -rf {} +
    rm -rf "$T"; mv "$T.nuevo" "$T"
    install -m755 herramientas/vista-previa-tessel.sh "${T%/*}/herramientas/"
fi
# Widgets, menús y tablero sin Plasma: el paquete los trae hechos; en un clon nuevo se generan aquí
hacer=""; generados="tessel/widgets tessel/menu/qml tessel/tablero/qml"
for g in $generados; do [ -n "$(ls -A "$g" 2>/dev/null)" ] || hacer=1; done
if [ -n "$hacer" ]; then
    echo "Generando los widgets, el menú y el tablero para Tessel…"
    plasmoides/instalar.sh --solo-generar
    (cd plasmoides && python3 widgets.py --destino tessel >/dev/null)
    python3 tessel/menu/generar.py >/dev/null
    python3 tessel/tablero/generar.py >/dev/null
    [ -d .git ] || for g in $generados; do rm -rf "${T%/tessel}/$g"; cp -r "$g" "${T%/tessel}/$g"; done
fi

lanzador() { # nombre, descripción, programa de python
    printf '#!/bin/sh\n# %s (Selector de escritorios)\nexec python3 "%s" "$@"\n' "$2" "$3" > "$B/.$1.nuevo"
    chmod 755 "$B/.$1.nuevo"; mv -T "$B/.$1.nuevo" "$B/$1"
}
lanzador anfitrion-widgets "anfitrion-widgets: los widgets en Tessel, sin Plasma" "$T/anfitrion/anfitrion.py"
lanzador menu-escritorio "menu-escritorio [--juegos|--residente]: menú o juegos con la estética del escritorio actual" "$T/menu/menu.py"
lanzador tablero-escritorio "tablero-escritorio [--alternar]: tablero y marco de Caelestia (solo con ese perfil)" "$T/tablero/tablero.py"

# Versión para Tessel de los escritorios importados ahora (y de los que aún no la tengan)
conv="$nuevos"
for p in "$D"/*/; do p=$(basename "$p"); [ -d "$D/$p/archivos" ] && [ ! -f "$D/$p/tessel/apariencia.json" ] && [[ " $conv " != *" $p "* ]] && conv="$conv $p"; done
# shellcheck disable=SC2086
[ -z "$conv" ] || python3 "$T/perfiles.py" $conv
# tessel.json (fondos por conector) necesita Waywallen: si no está, se puede hacer luego con herramientas/a_tessel.py
sin=""; for p in $conv; do [ -f "$D/$p/tessel.json" ] || sin="$sin $p"; done
# shellcheck disable=SC2086
[ -z "$sin" ] || python3 herramientas/a_tessel.py $sin 2>/dev/null || echo "Aviso: sin Waywallen no pude preparar los fondos de:$sin (luego: herramientas/a_tessel.py$sin)"

# Atajos en rc.xml: solo se añaden los que faltan, tras una copia de rc.xml
cambio=""
if [ -f "$WC/rc.xml" ]; then
    if python3 - "$WC/rc.xml" "$B" <<'PY'
import re, sys
p, b = sys.argv[1:]
t = open(p).read()
if '</keyboard>' not in t:
    sys.exit('Aviso: rc.xml no tiene <keyboard>; añade los atajos a mano (README)')
atajos = [('W-A-e', f'{b}/selector-escritorios'), ('W-A-5', f'{b}/escritorio alternar'),
          ('W-space', f'{b}/menu-escritorio'), ('W-g', f'{b}/menu-escritorio --juegos'),
          ('W-d', f'{b}/tablero-escritorio --alternar')]
nuevas = []
for k, c in atajos:
    if f'command="{c}"' in t:
        continue
    if re.search(r'<keybind\s+key="%s"' % re.escape(k), t):
        print(f'Aviso: {k} ya tiene otro uso en rc.xml; no lo cambio', file=sys.stderr)
        continue
    nuevas.append(f'    <keybind key="{k}"><action name="Execute" command="{c}"/></keybind>\n')
if not nuevas:
    sys.exit(3)
marca = '<!-- Selector de escritorios -->'
bloque = ('' if marca in t else f'    {marca}\n') + ''.join(nuevas)
i = t.rfind('</keyboard>')
i = t.rfind('\n', 0, i) + 1  # al principio de la línea de </keyboard>
open(p + '.selector-nuevo', 'w').write(t[:i] + bloque + t[i:])
PY
    then
        copia=$WC/rc.xml.antes-selector; [ ! -e "$copia" ] || copia=$copia.$(date +%Y%m%d-%H%M%S)
        cp -p "$WC/rc.xml" "$copia"; mv -f "$WC/rc.xml.selector-nuevo" "$WC/rc.xml"
        echo "Atajos añadidos a rc.xml (copia en ${copia##*/}): Meta+Alt+E, Meta+Alt+5, Meta+Espacio, Meta+G, Meta+D"
        cambio=1
    fi
else
    echo "Aviso: no hay $WC/rc.xml todavía; entra una vez en Tessel y vuelve a ejecutar ./instalar.sh para los atajos."
fi
# Arranque (autostart.local: Tessel lo lee y nunca lo sobrescribe): widgets, menú precargado y tablero de Caelestia.
# Solo se añaden las líneas cuyo programa aún no aparece.
arranque=""
grep -qs 'anfitrion-widgets' "$WC/autostart.local" || arranque+='flock -n "${XDG_RUNTIME_DIR:-/tmp}/anfitrion-widgets.lock" ~/.local/bin/anfitrion-widgets >/dev/null 2>&1 &'$'\n'
grep -qs 'menu-escritorio' "$WC/autostart.local" || arranque+='~/.local/bin/menu-escritorio --residente >/dev/null 2>&1 &'$'\n'
grep -qs 'tablero-escritorio' "$WC/autostart.local" || arranque+='~/.local/bin/tablero-escritorio >/dev/null 2>&1 &'$'\n'
if [ -n "$arranque" ]; then
    mkdir -p "$WC"
    printf '# >>> Selector de escritorios (flock evita dos anfitriones; el tablero solo se queda con caelestia*)\n%s# <<< Selector de escritorios\n' "$arranque" >> "$WC/autostart.local"
    echo "Widgets, menú y tablero arrancarán solos al entrar en Tessel (~/.config/tessel-wc/autostart.local)."
fi
# Recargar tessel-wc solo si es tu sesión de verdad (no en pruebas con otro HOME)
if [ -n "$cambio" ] && [ -n "$WAYLAND_DISPLAY" ] && [ "$HOME" = "$(getent passwd "$(id -un)" | cut -d: -f6)" ]; then
    tessel-wc -r >/dev/null 2>&1 || true
fi
echo "Listo. Meta+Alt+E abre el selector; Meta+Espacio el menú, Meta+G los juegos y Meta+D el tablero de Caelestia."
