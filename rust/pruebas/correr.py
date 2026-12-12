#!/usr/bin/env python3
"""Corre una orden de `temas` en un HOME de pruebas e imprime la huella de cada archivo que deja.

correr.py <orden…>          con los guiones originales de Python
correr.py --rust <orden…>   con el programa en Rust
"""
import gzip, hashlib, json, os, shutil, subprocess, sys, tempfile
RAIZ = os.path.realpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '../..'))
a = sys.argv[1:]; rust = a[:1] == ['--rust']; a = a[rust:]
SCRIPT = {'generar': 'temas/{}/gen.py', 'fondos': 'temas/{}/fondos.py', 'perfil': 'temas/{}/crear_perfil.py'}
WWRS = '''#!/bin/sh
case "$1" in
displays) echo '[{"key": "DP-2"}, {"key": "DP-1"}]';;
*) cat <<F
[%s]
F
esac
'''
FONDOS = ['persona5-animado', 'persona5-take-your-heart', 'persona3-animado', 'persona3-luna', 'naruto-luna', 'naruto-konoha', 'caelestia-cristal', 'caelestia-noche']
# perfil «original» inventado: lo mínimo que espera temas/persona5/crear_perfil.py
APPLETS = '''[Containments][1]
ItemGeometries-1920x1080=Applet-5:0,0,100,100,0;Applet-6:10,10,50,50,0;
lastScreen=0
plugin=org.kde.desktopcontainment

[Containments][1][Applets][5]
plugin=com.github.prayag2.modernclock

[Containments][1][Applets][6]
plugin=Small.Weather.Plasma6

[Containments][1][Applets][7]
plugin=org.kde.plasma.catwalk

[Containments][2]
formfactor=2
lastScreen=0
location=4
plugin=org.kde.panel

[Containments][2][Applets][3]
plugin=org.kde.plasma.kickoff

[Containments][2][Applets][4]
plugin=luisbocanegra.panel.colorizer

[Containments][2][Applets][8]
plugin=org.kde.plasma.digitalclock

[Containments][2][General]
AppletOrder=3;4;8

[Containments][9]
lastScreen=0
location=3
plugin=org.kde.panel

[Containments][9][Applets][10]
plugin=org.kde.plasma.icontasks
'''
def preparar(h):
    d = h + '/.local/share/'; e = d + 'escritorios/'
    for x in ('.local/bin', '.icons', 'Pictures/Wallpapers', '.local/share/escritorios/original/archivos'): os.makedirs(f'{h}/{x}')
    shutil.copytree(RAIZ + '/fuentes', d + 'fonts')
    p = h + '/.local/bin/wwrs'
    open(p, 'w').write(WWRS % ', '.join(f'{{"name": "{n}", "id": {i}, "type": "video"}}' for i, n in enumerate(FONDOS, 10))); os.chmod(p, 0o755)
    o = e + 'original/archivos/'
    open(o + 'plasma-org.kde.plasma.desktop-appletsrc', 'w').write(APPLETS)
    open(o + 'plasmashellrc', 'w').write('[PlasmaViews][Panel 2]\nfloating=0\n\n[PlasmaViews][Panel 2][Defaults]\nthickness=44\n')
    open(o + 'kdeglobals', 'w').write('[Colors:View]\nBackgroundNormal=1,2,3\n\n[General]\nAccentColor=1,1,1\nColorScheme=Ñandú\n\n[WM]\nactiveFont=x\n')
    open(e + 'actual', 'w').write('original\n')
    amb = dict(os.environ, HOME=h, XDG_DATA_HOME=h + '/.local/share', XDG_CACHE_HOME=h + '/.cache', XDG_CONFIG_HOME=h + '/.config', PYTHONDONTWRITEBYTECODE='1', PYTHONHASHSEED='0')
    esc = RAIZ + '/target/release/escritorio'
    r = subprocess.run([esc, 'importar', RAIZ + '/perfiles/persona5.escritorio'], env=amb, capture_output=True, text=True)
    if r.returncode: sys.exit('no pude importar persona5: ' + r.stderr)
    # `importar` quita p5.waywallen si no hay Waywallen: se repone, y se añaden el clima, el gato y un lanzador, que los guiones buscan
    s = json.load(open(RAIZ + '/perfiles/persona5.escritorio'))['archivos']['plasma-org.kde.plasma.desktop-appletsrc']
    s += ''.join(f'\n[Containments][{c}][Applets][{n}]\nimmutability=1\nplugin={p}\n' for c, n, p in (
        (127, 901, 'Small.Weather.Plasma6'), (127, 902, 'org.kde.plasma.catwalk'), (128, 903, 'org.kde.plasma.icon'), (432, 904, 'org.kde.plasma.icon'), (432, 905, 'org.ejemplo.otro')))
    s += '\n[Containments][128][Applets][903][Configuration]\nurl=file:///usr/share/applications/org.kde.konsole.desktop\n'
    open(e + 'persona5/archivos/plasma-org.kde.plasma.desktop-appletsrc', 'w').write(s)
    if not os.path.exists(e + 'persona5/archivos/plasmashellrc'): sys.exit('el perfil de prueba no trae plasmashellrc')
    return amb
def huella(p, h):
    if os.path.islink(p): return 'enlace ' + os.readlink(p).replace(h, '~')
    b = open(p, 'rb').read()
    if p.endswith('.svgz'): b = gzip.decompress(b)
    return hashlib.sha256(b.replace(h.encode(), b'~')).hexdigest()[:24]
def arbol(h):
    r = {}
    for d, ds, fs in os.walk(h):
        ds[:] = [x for x in ds if x not in ('fonts', '.cache')]
        for x in fs + [x for x in ds if os.path.islink(d + '/' + x)]: p = d + '/' + x; r[os.path.relpath(p, h)] = huella(p, h)
    return r
with tempfile.TemporaryDirectory() as h:
    amb = preparar(h)
    previas = []
    if '+tema' in a: a.remove('+tema'); previas.append(['generar', a[1]])      # el perfil toma los colores del tema ya instalado
    if '+en-uso' in a: a.remove('+en-uso'); open(h + '/.local/share/escritorios/actual', 'w').write(a[1])
    if '+fuera' in a: a.remove('+fuera'); open(h + '/.local/share/escritorios/actual', 'w').write('otro')
    def orden(a):
        a = [x.replace('~', h) for x in a]
        if rust: return [RAIZ + '/target/release/temas', *a]
        if a and a[0] in SCRIPT: return ['python3', f'{RAIZ}/{SCRIPT[a[0]].format(a[1])}', *a[2:]]
        return ['python3', f'{RAIZ}/herramientas/{a[0].replace("-", "_")}.py', *a[1:]]
    for x in previas: subprocess.run(orden(x), env=amb, check=True, stdout=subprocess.DEVNULL)
    if a[0] in ('barra-apps', 'integrar') and a[1] == 'caelestia':
        for x in (['generar', 'caelestia'], ['perfil', 'caelestia']): subprocess.run(orden(x), env=amb, check=True, stdout=subprocess.DEVNULL)
    antes = arbol(h)
    r = subprocess.run(orden(a), env=amb, capture_output=True, text=True, cwd=h)
    print(r.stdout.replace(h, '~'), end=''); print(r.stderr.replace(h, '~'), end='', file=sys.stderr)
    ahora = arbol(h)
    for p in sorted(set(antes) | set(ahora)):
        if antes.get(p) != ahora.get(p): print(ahora.get(p, 'BORRADO'), p)
    sys.exit(r.returncode)
