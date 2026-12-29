#!/usr/bin/env python3
"""Colores del perfil para las apps Qt 6 / KDE (KF6) dentro de Tessel.
Uso: qt.py <perfil>        (tessel-original = lo que había antes)

Lo que decide de verdad los colores en Tessel (sin plasma-integration):
- Qt puro (OBS, Prism Launcher, pavucontrol-qt...): el tema de plataforma
  xdgdesktopportal solo da la paleta Fusion clara u oscura según el
  color-scheme del portal; no lee kdeglobals.  Solo qt6ct podría cambiarla.
- Apps KF6 (Dolphin, Konsole, Kate...): KColorSchemeManager aplica el esquema
  nombrado en [UiSettings] ColorScheme (se busca en el rc de la app y, por
  cascada, en kdeglobals).  Si está vacío elige Breeze / Breeze Dark según el
  portal e ignora [General] ColorScheme y las [Colors:*] de kdeglobals.
  Un «ColorScheme=» vacío en el rc de la app (konsolerc lo trae) tapa al de
  kdeglobals, así que se quita."""
import os, sys, json, re, shutil
H = os.path.expanduser('~'); R = H + '/.local/share/escritorios/'; C = H + '/.config/'
ORIG = R + 'tessel-original/qt/'          # copias de seguridad de este script
MANIFIESTO = ORIG + 'manifiesto.json'     # ruta -> existía antes (True/False)
ESQUEMAS = H + '/.local/share/color-schemes/'
# rc de apps KDE donde un [UiSettings] ColorScheme vacío bloquearía al global
RC_APPS = ('konsolerc', 'dolphinrc', 'katerc', 'kwriterc', 'okularrc', 'gwenviewrc', 'arkrc', 'spectaclerc')
QT6CT = C + 'qt6ct/qt6ct.conf'


def escribe(p, t):
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p + '.nuevo', 'w') as f: f.write(t)
    os.replace(p + '.nuevo', p)


# --- Lectura/escritura de ficheros INI de KDE conservando todo lo demás ---
def lee_ini(p):
    """Lista de [cabecera, líneas]; la primera con cabecera None (lo que va antes del primer grupo)."""
    sec = [[None, []]]
    if os.path.exists(p):
        for l in open(p).read().splitlines():
            m = re.match(r'^\[(.+)\]\s*$', l)
            if m: sec.append([m.group(1), []])
            else: sec[-1][1].append(l)
    return sec


def texto_ini(sec):
    partes = []
    # grupos en orden alfabético, como los escribe KConfig: así el resultado no depende del orden de llegada
    for cab, lineas in sorted(sec, key=lambda s: (s[0] is not None, s[0] or '')):
        while lineas and not lineas[-1].strip(): lineas.pop()   # sin huecos dobles
        if cab is None:
            if lineas: partes.append('\n'.join(lineas))
        else: partes.append('\n'.join(['[' + cab + ']'] + lineas))
    return '\n\n'.join(partes) + '\n'


def grupo(sec, cab, crear=True):
    for s in sec:
        if s[0] == cab: return s
    if not crear: return None
    s = [cab, []]; sec.append(s); return s


def pon(sec, cab, clave, valor):
    s = grupo(sec, cab)
    for i, l in enumerate(s[1]):
        if l.split('=', 1)[0].strip() == clave: s[1][i] = f'{clave}={valor}'; return
    s[1].append(f'{clave}={valor}')


def lee(sec, cab, clave):
    s = grupo(sec, cab, False)
    for l in (s[1] if s else []):
        if '=' in l and l.split('=', 1)[0].strip() == clave: return l.split('=', 1)[1].strip()
    return None


def quita(sec, cab, clave):
    s = grupo(sec, cab, False)
    if not s: return False
    antes = len(s[1])
    s[1] = [l for l in s[1] if not ('=' in l and l.split('=', 1)[0].strip() == clave)]
    if not any(l.strip() for l in s[1]): sec.remove(s)
    return len(s[1]) != antes


def es_de_color(cab):
    return cab is not None and (cab == 'WM' or cab.startswith('Colors:') or cab.startswith('ColorEffects:'))


# --- Copias de seguridad: una sola vez por fichero, antes del primer cambio ---
def manifiesto():
    return json.load(open(MANIFIESTO)) if os.path.exists(MANIFIESTO) else {}


def respalda(p):
    m = manifiesto()
    if p in m: return
    os.makedirs(ORIG, exist_ok=True)
    existia = os.path.exists(p)
    if existia:
        d = ORIG + os.path.relpath(p, H)
        os.makedirs(os.path.dirname(d), exist_ok=True); shutil.copy2(p, d)
    m[p] = existia
    escribe(MANIFIESTO, json.dumps(m, indent=2, ensure_ascii=False) + '\n')


def guarda(p, sec):
    """Escribe solo si cambia algo, y antes respalda el original."""
    nuevo = texto_ini(sec)
    if os.path.exists(p) and open(p).read() == nuevo: return False
    respalda(p); escribe(p, nuevo); return True


def restaurar():
    m = manifiesto()
    if not m: print('No hay nada que restaurar (qt.py nunca cambió nada)'); return
    for p, existia in m.items():
        if existia: shutil.copy2(ORIG + os.path.relpath(p, H), p)
        elif os.path.exists(p): os.remove(p)
    print('Colores Qt/KDE restaurados a como estaban antes de qt.py')


# --- Aplicar un perfil ---
def aplicar(p):
    if p == 'tessel-original': return restaurar()
    A = R + p + '/archivos/'
    if not os.path.exists(A + 'kdeglobals'): sys.exit(f'«{p}» no tiene archivos/kdeglobals')
    prof = lee_ini(A + 'kdeglobals')
    nombre = lee(prof, 'General', 'ColorScheme')
    if not nombre: sys.exit(f'«{p}»: su kdeglobals no dice [General] ColorScheme')
    cambios = []

    # 1) El esquema .colors debe existir: es lo que carga KColorSchemeManager.
    #    Si falta, se crea con los grupos de color del propio kdeglobals del perfil.
    esquema = ESQUEMAS + nombre + '.colors'
    if not os.path.exists(esquema):
        sec = [[None, []]] + [[c, list(l)] for c, l in prof if es_de_color(c)]
        pon(sec, 'General', 'ColorScheme', nombre); pon(sec, 'General', 'Name', nombre)
        if guarda(esquema, sec): cambios.append(esquema)

    # 2) ~/.config/kdeglobals: grupos de color del perfil + nombre del esquema; el resto se queda.
    kg = C + 'kdeglobals'
    sec = [s for s in lee_ini(kg) if not es_de_color(s[0])]
    sec += [[c, list(l)] for c, l in prof if es_de_color(c)]
    pon(sec, 'General', 'ColorScheme', nombre)
    pon(sec, 'UiSettings', 'ColorScheme', nombre)   # esta es la clave que obedecen las apps KF6
    if guarda(kg, sec): cambios.append(kg)

    # 3) Konsole: perfil por defecto del tema (y que su rc no tape el esquema global)
    pk = lee(lee_ini(A + 'konsolerc'), 'Desktop Entry', 'DefaultProfile') if os.path.exists(A + 'konsolerc') else None
    for rc in RC_APPS:
        ruta = C + rc
        if rc != 'konsolerc' and not os.path.exists(ruta): continue
        sec = lee_ini(ruta)
        if lee(sec, 'UiSettings', 'ColorScheme') == '': quita(sec, 'UiSettings', 'ColorScheme')
        if rc == 'konsolerc' and pk:
            if os.path.exists(H + '/.local/share/konsole/' + pk): pon(sec, 'Desktop Entry', 'DefaultProfile', pk)
            else: print(f'Aviso: no existe ~/.local/share/konsole/{pk}; DefaultProfile sin tocar')
        if (os.path.exists(ruta) or len(sec) > 1) and guarda(ruta, sec): cambios.append(ruta)

    # 4) qt6ct (solo si está instalado): lee los .colors de KDE directamente
    if shutil.which('qt6ct'):
        sec = lee_ini(QT6CT)
        pon(sec, 'Appearance', 'custom_palette', 'true')
        pon(sec, 'Appearance', 'color_scheme_path', esquema)
        if guarda(QT6CT, sec): cambios.append(QT6CT)

    print(f'«{p}» aplicado a Qt/KDE (esquema {nombre}); cambiados: ' + (', '.join(cambios) or 'nada'))
    print('Las apps Qt/KDE ya abiertas lo verán al reiniciarlas')


aplicar(sys.argv[1] if len(sys.argv) > 1 else sys.exit(__doc__))
