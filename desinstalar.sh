#!/bin/bash
# Quita la aplicación y sus widgets. Antes hay que volver al escritorio «original» (en Tessel, «tessel-original»).
# Los escritorios guardados no se borran. En Tessel quita solo los atajos y el arranque que añadió instalar.sh.
B=~/.local/bin D=~/.local/share/escritorios WC=~/.config/tessel-wc
if [ -f "$D/actual-tessel" ]; then
    a=$(cat "$D/actual-tessel")
    [ "$a" = tessel-original ] || [ "$a" = original ] || { echo "Primero vuelve al escritorio de Tessel de siempre: python3 <carpeta>/tessel/aplicar.py tessel-original"; exit 1; }
elif [ -x "$B/escritorio" ] && command -v plasmashell >/dev/null; then
    [ "$("$B/escritorio" actual)" = original ] || { echo "Primero entra al escritorio «original»: escritorio usar original"; exit 1; }
fi
if command -v kpackagetool6 >/dev/null; then
    for p in ~/.local/share/plasma/plasmoids/{p5,p3,nar,esc,cae}.*; do [ -d "$p" ] && grep -q "Selector de escritorios" "$p/metadata.json" && kpackagetool6 -t Plasma/Applet -r "$(basename "$p")" >/dev/null 2>&1; done
fi
rm -f "$B"/{escritorio,juegos,sonido,selector-escritorios} ~/.local/share/applications/{selector-escritorios,escritorio-alternar}.desktop
rm -rf ~/.local/share/fonts/SelectorEscritorios

# Tessel: lanzadores (solo los nuestros), piezas copiadas y layer-shell-qt si lo bajó instalar.sh
for l in anfitrion-widgets menu-escritorio tablero-escritorio; do
    f=$B/$l
    if [ -L "$f" ]; then [[ "$(readlink "$f")" == */tessel/*/"$l" ]] && rm -f "$f"
    elif [ -f "$f" ] && grep -qE 'Selector de escritorios|tessel/(anfitrion|menu|tablero)/' "$f"; then rm -f "$f"; fi
done
rm -rf ~/.local/share/selector-escritorios
[ -f ~/.local/opt/layer-shell-qt/.selector-escritorios ] && rm -rf ~/.local/opt/layer-shell-qt
# rc.xml: los atajos que apuntan a los programas del selector (con copia previa)
if [ -f "$WC/rc.xml" ] && python3 - "$WC/rc.xml" "$B" <<'PY'
import re, sys
p, b = sys.argv[1:]
t = open(p).read()
prog = r'(?:%s/)?(?:selector-escritorios|escritorio alternar|menu-escritorio(?: --juegos)?|tablero-escritorio --alternar)' % re.escape(b)
n = re.sub(r'^[ \t]*<!-- Selector de escritorios -->[ \t]*\n', '', t, flags=re.M)
n = re.sub(r'^[ \t]*<keybind key="[^"]*"><action name="Execute" command="%s"/></keybind>[ \t]*\n' % prog, '', n, flags=re.M)
if n == t:
    sys.exit(1)
open(p + '.selector-nuevo', 'w').write(n)
PY
then
    cp -p "$WC/rc.xml" "$WC/rc.xml.antes-desinstalar"; mv -f "$WC/rc.xml.selector-nuevo" "$WC/rc.xml"
    echo "Atajos quitados de rc.xml (copia en rc.xml.antes-desinstalar); se aplican al volver a entrar o con: tessel-wc -r"
fi
# autostart.local: el bloque del selector (y la forma antigua, sin marcas)
if [ -f "$WC/autostart.local" ] && grep -qE 'anfitrion-widgets|menu-escritorio|tablero-escritorio' "$WC/autostart.local"; then
    cp -p "$WC/autostart.local" "$WC/autostart.local.antes-desinstalar"
    sed -i -e '/^# >>> Selector de escritorios/,/^# <<< Selector de escritorios/d' \
           -e '/^# Anfitrión de widgets del Selector de escritorios/d' -e '/^# Menú y juegos (tessel\/menu)/d' \
           -e '/\.local\/bin\/\(anfitrion-widgets\|menu-escritorio\|tablero-escritorio\)/d' "$WC/autostart.local"
fi
echo "Quitado. Tus escritorios guardados siguen en $D"
