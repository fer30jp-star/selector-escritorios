#!/usr/bin/env python3
"""Traduce los perfiles de KDE a Tessel: escribe <perfil>/tessel.json.

Se corre mientras KDE sigue instalado (necesita los perfiles y Waywallen).
tessel.json guarda lo que Tessel entiende:
  dock   claves de ~/.config/tessel/dock/config.json (acento y fondos, sin colores del fondo de pantalla)
  gtk    claves de org.gnome.desktop.interface (iconos, cursor, letra, claro/oscuro)
  fondos conector -> {archivo, tipo, id}; tipo image/video los pone tessel-shell (mpvpaper),
         scene/web solo Waywallen: `archivo` es su vista previa por si Waywallen no está.
Uso: a_tessel.py [perfil…]   (sin argumentos: todos)
"""
import configparser, json, os, re, subprocess, sys

R = os.path.expanduser('~/.local/share/escritorios')


def ini(p):
    c = configparser.ConfigParser(interpolation=None, strict=False)
    c.optionxform = str
    try:
        c.read(p)
    except configparser.Error:
        pass
    return c


def rgb(v, falla):
    try:
        r, g, b = [int(x) for x in v.split(',')[:3]]
        return '#%02x%02x%02x' % (r, g, b)
    except Exception:
        return falla


def claro(h):
    r, g, b = (int(h[i:i + 2], 16) for i in (1, 3, 5))
    return 0.2126 * r + 0.7152 * g + 0.0722 * b > 140


def conectores():
    """Clave de monitor de Waywallen -> conector (DP-1…), por el nombre del EDID."""
    edid = {}
    for d in os.listdir('/sys/class/drm'):
        try:
            texto = open(f'/sys/class/drm/{d}/edid', 'rb').read().decode('latin1')
        except OSError:
            continue
        m = re.match(r'card\d+-(.+)', d)
        if m and texto:
            edid[m.group(1)] = texto
    out = {}
    try:
        for x in json.loads(subprocess.run(['wwrs', 'displays', '--json'], capture_output=True, text=True).stdout):
            for con, texto in edid.items():
                if x['name'] and x['name'] in texto:
                    out[x['key']] = con
    except Exception:
        pass
    return out


def biblioteca():
    try:
        return {w['id']: w for w in json.loads(subprocess.run(['wwrs', 'list', '--json', '-l', '100000'],
                                                              capture_output=True, text=True).stdout)}
    except Exception:
        return {}


def letra(v):
    # «Barlow Condensed,13,-1,5,700,1,…» -> «Barlow Condensed Bold Italic 11»
    p = (v or '').split(',')
    if len(p) < 2:
        return None
    nombre, tam = p[0], p[1]
    estilo = ''
    if len(p) > 4 and p[4].isdigit() and int(p[4]) >= 600:
        estilo += ' Bold'
    if len(p) > 5 and p[5] == '1':
        estilo += ' Italic'
    return f'{nombre}{estilo} {tam}'


def traducir(nombre, mon, lib):
    d = os.path.join(R, nombre)
    a = os.path.join(d, 'archivos')
    kg, ki = ini(os.path.join(a, 'kdeglobals')), ini(os.path.join(a, 'kcminputrc'))
    meta = json.load(open(os.path.join(d, 'perfil.json')))
    g = lambda s, k, f=None: kg.get(s, k, fallback=f)
    fondo = rgb(g('Colors:Window', 'BackgroundNormal', ''), '#202020')
    vista = rgb(g('Colors:View', 'BackgroundNormal', ''), fondo)
    barra = rgb(g('WM', 'activeBackground', ''), fondo)
    acento = meta.get('acento') or rgb(g('Colors:Selection', 'BackgroundNormal', ''), '#3daee9')
    oscuro = not claro(fondo)
    t = {
        'version': 1,
        'titulo': meta.get('titulo', nombre),
        'dock': {
            'match_wallpaper': False, 'app_dock_match_wallpaper': False,
            'accent_color': acento, 'apps_background_color': vista, 'background_color': barra,
            'app_dock_background_color': barra,
            # Lo pedido para todos los escritorios: que nada a pantalla completa quite visibilidad.
            'transparency_enabled': True, 'transparency': 25, 'frosted': True,
            'apps_transparency_enabled': True, 'apps_transparency': 12,
        },
        'gtk': {
            'color-scheme': 'prefer-dark' if oscuro else 'prefer-light',
            'icon-theme': g('Icons', 'Theme'),
            'cursor-theme': ki.get('Mouse', 'cursorTheme', fallback=None),
            'cursor-size': int(ki.get('Mouse', 'cursorSize', fallback='24') or 24),
            'font-name': letra(g('General', 'font')),
        },
        'fondos': {},
    }
    t['gtk'] = {k: v for k, v in t['gtk'].items() if v}
    for linea in open(os.path.join(d, 'fondos')).read().split('\n') if os.path.exists(os.path.join(d, 'fondos')) else []:
        p = linea.split()
        if len(p) != 2 or p[0] not in mon:
            continue
        w = lib.get(p[1])
        if not w:
            continue
        tipo = w.get('type')
        archivo = w.get('resource') if tipo in ('image', 'video') else w.get('preview')
        t['fondos'][mon[p[0]]] = {'archivo': archivo, 'tipo': tipo, 'id': p[1]}
    if meta.get('imagen'):
        t['imagen'] = os.path.expanduser('~/Pictures/Wallpapers/' + meta['imagen'])
    json.dump(t, open(os.path.join(d, 'tessel.json'), 'w'), ensure_ascii=False, indent=2)
    return t


def main():
    nombres = sys.argv[1:] or sorted(n for n in os.listdir(R)
                                     if os.path.isfile(os.path.join(R, n, 'perfil.json')))
    mon, lib = conectores(), biblioteca()
    if not mon:
        sys.exit('no pude relacionar los monitores con sus conectores (¿Waywallen corriendo?)')
    for n in nombres:
        t = traducir(n, mon, lib)
        print(f"{n}: acento {t['dock']['accent_color']}, {t['gtk'].get('color-scheme')}, "
              + ', '.join(f"{k} {v['tipo']}" for k, v in t['fondos'].items()))


if __name__ == '__main__':
    main()
