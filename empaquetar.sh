#!/bin/bash
# Crea un paquete para instalar en otro equipo con KDE Plasma 6, sin datos personales y sin necesidad de Rust.
set -e
cd "$(dirname "$(realpath "$0")")"
# Sin las rutas (ni el nombre) de quien compila
RUSTFLAGS="--remap-path-prefix=$HOME=casa" cargo build --release --target-dir target/paquete
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT; P=$T/selector-escritorios
mkdir -p "$P/bin" "$P/imagenes"
git ls-files -z -- instalar.sh desinstalar.sh README.md herramientas/icono.svg herramientas/vista-previa.sh plasmoides perfiles fuentes | xargs -0 cp --parents -t "$P"
cp target/paquete/release/{escritorio,juegos,sonido,temas,selector-escritorios} "$P/bin/"
cp ~/Pictures/Wallpapers/{persona5-take-your-heart,persona5-phantom-city,persona3-luna,persona3-hora-oscura,persona3-agua,naruto-konoha,caelestia-cristal,caelestia-noche}.png "$P/imagenes/"
mkdir -p dist
tar -C "$T" --owner=0 --group=0 -czf dist/selector-escritorios.tar.gz selector-escritorios
ls -lh dist/selector-escritorios.tar.gz
