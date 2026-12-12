#!/bin/bash
# Crea un paquete para instalar en otro equipo con KDE Plasma 6 o Tessel, sin datos personales y sin necesidad de Rust.
set -e
cd "$(dirname "$(realpath "$0")")"
# Sin las rutas (ni el nombre) de quien compila
RUSTFLAGS="--remap-path-prefix=$HOME=casa" cargo build --release --target-dir target/paquete
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT; P=$T/selector-escritorios
mkdir -p "$P/bin" "$P/imagenes"
git ls-files -z -- instalar.sh desinstalar.sh README.md LICENSE herramientas plasmoides temas perfiles fuentes tessel | xargs -0 cp --parents -t "$P"
# Tessel: sus piezas aún sin subir (widgets y menús ya generados incluidos), sin cachés ni salidas de pruebas
git ls-files -z --others --exclude-standard -- tessel herramientas/vista-previa-tessel.sh \
    | grep -zv -e '__pycache__/' -e '\.pyc$' -e '^tessel/PENDIENTES' -e '^tessel/anfitrion/pruebas/.*\.\(png\|jpg\|log\|json\)$' \
    | xargs -0 -r cp --parents -t "$P"
cp target/paquete/release/{escritorio,juegos,sonido,selector-escritorios} "$P/bin/"
cp ~/Pictures/Wallpapers/{persona5-take-your-heart,persona5-phantom-city,persona3-luna,persona3-hora-oscura,persona3-agua,naruto-konoha,caelestia-cristal,caelestia-noche}.png "$P/imagenes/"
# Nada con tu carpeta personal ni tu nombre de usuario: las notas se quitan, cualquier otra cosa detiene el paquete
personal=$(grep -rlI -e "$HOME" -e "$(id -un)" "$P" || true)
for f in $personal; do
    case $f in *.md) echo "Fuera del paquete (tiene rutas personales): ${f#"$P"/}"; rm -f "$f";;
               *) echo "Tiene rutas personales: ${f#"$P"/}"; exit 1;; esac
done
mkdir -p dist
tar -C "$T" --owner=0 --group=0 -czf dist/selector-escritorios.tar.gz selector-escritorios
ls -lh dist/selector-escritorios.tar.gz
