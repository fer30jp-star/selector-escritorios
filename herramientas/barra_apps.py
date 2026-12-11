#!/usr/bin/env python3
"""Caelestia: oculta sola la barra izquierda y añade en cada monitor barras ocultas y cortas (se asoman al tocar
su tramo del borde): «Apps» a la derecha, ajustes rápidos arriba a la derecha y utilidades abajo a la izquierda.

Uso: barra_apps.py <perfil>…   (el perfil no puede ser el que está en uso; se puede repetir sin duplicar nada)
"""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from editar_paneles import *

R = os.path.expanduser('~/.local/share/escritorios/')
C = lambda c: f'[Containments][{c}]'


# lado (Plasma: 3 arriba, 4 abajo, 6 derecha), forma (2 horizontal, 3 vertical), alineación (1 izq., 2 der., 132 centro), widgets
EXTRA = [
    ('6', '3', '132', ['cae.apps']),
    ('3', '2', '2', ['cae.acciones', 'org.kde.plasma.colorpicker', 'org.kde.plasma.clipboard', 'org.kde.plasma.networkmanagement',
                     'org.kde.plasma.bluetooth', 'org.kde.plasma.volume', 'org.kde.plasma.notifications']),
    ('4', '2', '1', ['cae.musica', 'cae.temporizador', 'cae.plazo', 'cae.misiones', 'cae.notas', 'org.kde.plasma.calculator']),
]


def aplicar(s, sh):
    """s: appletsrc y sh: plasmashellrc, ya leídos con parse(). Se puede repetir: no duplica."""
    barras = sorted({c for c, a, p in applets(s) if p == 'cae.menu'})
    for c in barras:
        put(sh, f'[PlasmaViews][Panel {c}]', 'panelVisibility', '1')  # se oculta sola; Personalizar la deja fija
    for pantalla in sorted({get(s, C(c), 'lastScreen') or '0' for c in barras}):
        for lado, forma, alinea, widgets in EXTRA:
            if any(p == widgets[0] and get(s, C(c), 'lastScreen') == pantalla and get(s, C(c), 'location') == lado for c, a, p in applets(s)):
                continue
            n = str(max_id(s) + 1)
            for k, v in (('activityId', ''), ('formfactor', forma), ('immutability', '1'), ('lastScreen', pantalla), ('location', lado), ('plugin', 'org.kde.panel'), ('wallpaperplugin', 'org.kde.image')):
                put(s, C(n), k, v)
            for w in widgets:
                add(s, n, w)
            v = f'[PlasmaViews][Panel {n}]'
            for k, x in (('alignment', alinea), ('floating', '1'), ('floatingApplets', '0'), ('panelLengthMode', '1'), ('panelVisibility', '1'), ('shell', 'org.kde.plasma.desktop')):
                put(sh, v, k, x)
            put(sh, v + '[Defaults]', 'thickness', '46' if forma == '2' else '52')


if __name__ == '__main__':
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    actual = open(R + 'actual').read().strip()
    for perfil in sys.argv[1:]:
        if perfil == actual:
            sys.exit(f'«{perfil}» está en uso: cambia a otro escritorio primero.')
        F = R + perfil + '/archivos/'
        fa, fs = F + 'plasma-org.kde.plasma.desktop-appletsrc', F + 'plasmashellrc'
        s, sh = parse(open(fa).read()), parse(open(fs).read())
        aplicar(s, sh)
        open(fa, 'w').write(dump(s)); open(fs, 'w').write(dump(sh))
        print(perfil, 'listo')
