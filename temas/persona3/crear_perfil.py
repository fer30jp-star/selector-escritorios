#!/usr/bin/env python3
"""Crea el perfil «persona3» a partir de «persona5»: la misma distribución con los widgets y el tema de P3
(una vez; --forzar lo rehace)."""
import os, re, shutil, sys, json, subprocess
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../herramientas'))
from editar_paneles import *
H = os.path.expanduser('~'); R = H + '/.local/share/escritorios/'; O = R + 'persona5/'; P = R + 'persona3/'
if os.path.exists(P) and '--forzar' not in sys.argv: sys.exit('El perfil persona3 ya existe (usa --forzar para rehacerlo).')
if open(R + 'actual').read().strip() == 'persona3': sys.exit('Sal primero del escritorio persona3.')
shutil.rmtree(P, ignore_errors=True); shutil.copytree(O, P); F = P + 'archivos/'
shutil.rmtree(P + 'deshacer', ignore_errors=True)
for x in ('vista.png', 'perfil.json', 'fondos'):
    if os.path.exists(P + x): os.remove(P + x)
rd = lambda f: open(F + f).read() if os.path.exists(F + f) else ''
def wr(f, t): open(F + f, 'w').write(t)
C = lambda c: f'[Containments][{c}]'
# ---- widgets: cada p5.* pasa a su gemelo p3.*
f = 'plasma-org.kde.plasma.desktop-appletsrc'; s = parse(rd(f))
for c, a, p in list(applets(s)):
    if p.startswith('p5.'): put(s, f'{C(c)}[Applets][{a}]', 'plugin', 'p3.' + p[3:])
wr(f, dump(s))
# ---- tema
k = parse(rd('kdeglobals')); k = [x for x in k if not re.match(r'\[(Colors:|ColorEffects:|WM\])', x[0])]
k += [x for x in parse(open(H + '/.local/share/color-schemes/Persona3.colors').read()) if re.match(r'\[(Colors:|ColorEffects:|WM\])', x[0])]
for h, a, v in (('[General]', 'ColorScheme', 'Persona3'), ('[Icons]', 'Theme', 'Tela-circle-black-dark'), ('[KDE]', 'LookAndFeelPackage', 'Persona3'), ('[KDE]', 'contrast', '6'),
                ('[WM]', 'activeFont', 'Barlow Condensed,13,-1,5,700,1,0,0,0,0,0,0,0,0,0,1')):
    put(k, h, a, v)
wr('kdeglobals', dump(k))
for f, h, a, v in (('plasmarc', '[Theme]', 'name', 'Persona3'), ('kwinrc', '[org.kde.kdecoration2]', 'library', 'org.kde.kwin.aurorae.v2'), ('kwinrc', '[org.kde.kdecoration2]', 'theme', '__aurorae__svg__Persona3'),
                   ('kcminputrc', '[Mouse]', 'cursorTheme', 'Persona3-cursors'), ('ksplashrc', '[KSplash]', 'Engine', 'KSplashQML'), ('ksplashrc', '[KSplash]', 'Theme', 'Persona3'),
                   ('kscreenlockerrc', '[Greeter][Wallpaper][org.kde.image][General]', 'Image', f'file://{H}/Pictures/Wallpapers/persona3-hora-oscura.png'),
                   ('konsolerc', '[Desktop Entry]', 'DefaultProfile', 'Persona3.profile')):
    k = parse(rd(f)); put(k, h, a, v); wr(f, dump(k))
json.dump({'titulo': 'Persona 3', 'descripcion': 'Memento mori', 'acento': '#1e9bff', 'imagen': 'persona3-luna.png'}, open(P + 'perfil.json', 'w'), ensure_ascii=False)
# ---- fondos: animado en el primer monitor, la luna en el segundo
ws = lambda a: json.loads(subprocess.check_output([H + '/.local/bin/wwrs', *a]))
w = {x['name']: x['id'] for x in ws(['list', '--json', '-s', 'persona3'])}; ds = ws(['displays', '--json'])
open(P + 'fondos', 'w').write(''.join(f"{x['key']} {w[['persona3-animado', 'persona3-luna'][i % 2]]}\n" for i, x in enumerate(ds)))
print('perfil persona3 creado')
