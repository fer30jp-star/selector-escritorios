#!/usr/bin/env python3
"""Genera qml/ con el tablero de Caelestia ya adaptado por el anfitrión (tessel/widgets/cae.tablero, que sale de
`plasmoides/widgets.py --destino tessel`) más propio/Escena.qml, que sustituye a main.qml (Plasmoid, PlasmaCore.Dialog).
Pal decide claro u oscuro por el perfil (caelestia / caelestia-oscuro) y no por la paleta del sistema."""
import os, shutil

AQUI = os.path.dirname(os.path.abspath(__file__))
ORIGEN = os.path.join(AQUI, "..", "widgets", "cae.tablero", "contents", "ui")
DESTINO = os.path.join(AQUI, "qml")


def sub(t, a, b):
    assert a in t, a
    return t.replace(a, b)


def generar():
    shutil.rmtree(DESTINO, ignore_errors=True)
    shutil.copytree(ORIGEN, DESTINO, ignore=shutil.ignore_patterns("main.qml", "Ajustes.qml"))
    p = os.path.join(DESTINO, "Pal.qml")
    t = open(p, encoding="utf-8").read()
    t = sub(t, "import QtQuick\n", "import QtQuick\nimport TableroPy\n")
    t = sub(t, "readonly property bool oscuro: sistema.window.hslLightness < 0.5", "readonly property bool oscuro: Estado.oscuro")
    open(p, "w", encoding="utf-8").write(t)
    for f in os.listdir(os.path.join(AQUI, "propio")):
        shutil.copy(os.path.join(AQUI, "propio", f), DESTINO)
    print("qml/: listo")


if __name__ == "__main__":
    generar()
