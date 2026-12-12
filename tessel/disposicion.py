#!/usr/bin/env python3
"""Lleva la disposición de los paneles de KDE de cada escritorio guardado al dock de Tessel.

Para cada perfil de ~/.local/share/escritorios/<p>/ lee archivos/plasma-org.kde.plasma.desktop-appletsrc
y archivos/plasmashellrc, y añade a <p>/tessel/dock.json (fusionando: solo toca sus propias claves):
  pins                    apps ancladas de los gestores de tareas y de los iconos sueltos del panel
  mode, edge, bar_height  barra o dock, borde y grosor del panel principal (el que tiene el menú)
  auto_hide               ocultación automática del panel principal
  group_layouts           grupos del dock en inicio/centro/final, en el orden de KDE
  group_visibility        solo se ven los grupos que tenían equivalente en KDE
  separate_app_dock, app_dock_*   dock de apps aparte, si KDE tenía uno y Tessel lo admite
Si los paneles de KDE tienen applets propios (nar.*, p5.*, p3.*, cae.*), los pinta el anfitrión de widgets
(anfitrion/disposicion.py → widgets.json «paneles») y el dock de Tessel solo hace de gestor de tareas: modo «dock»
en el borde del panel de icontasks (otro borde por monitor en monitor_overrides), con solo apps ancladas y abiertas.
Hay que ejecutarlo DESPUÉS de perfiles.py, que reescribe dock.json entero.
Uso: disposicion.py [perfil ...]   (sin argumentos: todos)
     disposicion.py --probar       autocomprobación con un appletsrc de ejemplo"""
import os, sys, json, re, subprocess
H = os.path.expanduser('~'); R = H + '/.local/share/escritorios/'

# Claves que escribe este script. Al regenerar se quitan primero, para no dejar restos.
PROPIAS = ('pins', 'mode', 'edge', 'bar_height', 'auto_hide', 'group_layouts', 'group_visibility',
           'separate_app_dock', 'app_dock_edge', 'app_dock_auto_hide', 'app_dock_expand', 'app_dock_group_layout',
           'monitor_overrides', 'icon_size', 'alignment')
FAMILIAS = ('nar.', 'p5.', 'p3.', 'cae.')

# Lo que admite tessel-dock (components/dock/src/core/config.rs y group_layout.rs)
GRUPOS = ('app_menu', 'search', 'pinned', 'running', 'files', 'workspaces', 'media', 'service_apps', 'weather',
          'clock', 'notifications', 'session', 'showdesktop', 'activities', 'focused_title')  # GROUPS
GRUPOS_DOCK_APPS = ('app_menu', 'pinned', 'running', 'files')                              # APP_DOCK_GROUPS
POSICIONES = ('start', 'center', 'end')
BORDES = ('top', 'bottom', 'left', 'right')
BORDES_DOCK_APPS = ('left', 'right', 'bottom')
ALTO_MIN, ALTO_MAX = 28, 128
# Ubicación de los paneles de Plasma (Plasma::Types::Location)
UBICACION = {3: 'top', 4: 'bottom', 5: 'left', 6: 'right'}
# Valor por defecto de «launchers» en el gestor de tareas de Plasma (si el applet no lo guarda)
LANZADORES_KDE = 'applications:systemsettings.desktop,applications:org.kde.discover.desktop,preferred://filemanager,preferred://browser'

TAREAS = ('org.kde.plasma.icontasks', 'org.kde.plasma.taskmanager')
BANDEJA = {'org.kde.plasma.systemtray', 'org.kde.plasma.volume', 'org.kde.plasma.battery', 'org.kde.kdeconnect',
           'org.kde.plasma.networkmanagement', 'org.kde.plasma.bluetooth', 'org.kde.plasma.devicenotifier',
           'KdeControlStation', 'org.kde.plasma.clipboard', 'org.kde.plasma.printmanager',
           'org.kde.plasma.keyboardlayout', 'org.kde.plasma.brightness', 'org.kde.plasma.nightcolorcontrol'}

def grupo_de(plugin):
    """Grupo de Tessel equivalente a un applet de KDE (None = sin equivalente)."""
    if not plugin: return None
    if plugin.endswith('.menu') or plugin in ('org.kde.plasma.kickoff', 'org.kde.plasma.kicker', 'org.kde.plasma.kickerdash'):
        return 'app_menu'
    if plugin.endswith('.reloj') or plugin in ('org.kde.plasma.digitalclock', 'org.kde.plasma.analogclock'): return 'clock'
    if plugin in TAREAS or plugin == 'org.kde.plasma.icon': return 'pinned'
    if plugin in BANDEJA: return 'service_apps'
    if plugin in ('org.kde.plasma.shutdownorswitch', 'org.kde.plasma.lock_logout') or plugin.endswith('.sesion'): return 'session'
    if plugin.endswith('.espacios') or plugin in ('org.kde.plasma.pager', 'org.kde.plasma.activitypager'): return 'workspaces'
    if plugin == 'org.kde.plasma.notifications': return 'notifications'
    if plugin.endswith('showdesktop') or plugin == 'org.kde.plasma.minimizeall': return 'showdesktop'
    if plugin == 'org.kde.plasma.mediacontroller': return 'media'
    return None

# ---------- lectura de KDE ----------
def ini(t):
    d = {}; s = None
    for l in t.splitlines():
        l = l.strip()
        if l.startswith('['): s = l; d.setdefault(s, {})
        elif '=' in l and s: k, v = l.split('=', 1); d[s][k] = v
    return d

def entero(v, defecto=None):
    try: return int(v)
    except (TypeError, ValueError): return defecto

def paneles(applets, shellrc):
    """Lista de paneles: id, pantalla, borde, applets en orden [(id, plugin, config)], visibilidad, grosor…"""
    res = []
    for sec, kv in applets.items():
        m = re.fullmatch(r'\[Containments\]\[(\d+)\]', sec)
        if not m or kv.get('plugin') != 'org.kde.panel': continue
        c = m.group(1); lista = {}
        for s2, kv2 in applets.items():
            m2 = re.fullmatch(rf'\[Containments\]\[{c}\]\[Applets\]\[(\d+)\]', s2)
            if m2: lista[m2.group(1)] = kv2.get('plugin', '')
        orden = [a for a in applets.get(f'[Containments][{c}][General]', {}).get('AppletOrder', '').split(';') if a in lista]
        orden += sorted((a for a in lista if a not in orden), key=int)
        # url= de los iconos va en [Configuration]; launchers= de las tareas en [Configuration][General]
        conf = lambda a: {**applets.get(f'[Containments][{c}][Applets][{a}][Configuration]', {}),
                          **applets.get(f'[Containments][{c}][Applets][{a}][Configuration][General]', {})}
        vista = shellrc.get(f'[PlasmaViews][Panel {c}]', {})
        grosor = None
        for s3, kv3 in shellrc.items():  # [Defaults] primero; si no, cualquier subsección con thickness
            if s3.startswith(f'[PlasmaViews][Panel {c}]') and 'thickness' in kv3:
                if grosor is None or s3.endswith('[Defaults]'): grosor = entero(kv3['thickness'])
        res.append(dict(id=int(c), pantalla=entero(kv.get('lastScreen'), 0), borde=UBICACION.get(entero(kv.get('location'))),
                        applets=[(a, lista[a], conf(a)) for a in orden],
                        visibilidad=entero(vista.get('panelVisibility'), 0), largo=entero(vista.get('panelLengthMode'), 0),
                        grosor=grosor))
    return sorted(res, key=lambda p: (p['pantalla'], p['id']))

# ---------- apps ancladas ----------
def ids_instalados():
    """Todos los desktop-id de los directorios XDG (subcarpeta/x.desktop → subcarpeta-x.desktop)."""
    datos = [os.environ.get('XDG_DATA_HOME') or H + '/.local/share']
    datos += (os.environ.get('XDG_DATA_DIRS') or '/usr/local/share:/usr/share').split(':')
    datos += [H + '/.local/share/flatpak/exports/share', '/var/lib/flatpak/exports/share']
    ids = set()
    for d in datos:
        base = os.path.join(d, 'applications')
        for raiz, _, archivos in os.walk(base):
            for f in archivos:
                if f.endswith('.desktop'): ids.add(os.path.relpath(os.path.join(raiz, f), base).replace('/', '-'))
    return ids

def preferidas():
    """preferred://browser y preferred://filemanager → .desktop del sistema actual."""
    def orden(*a):
        try: return subprocess.run(a, capture_output=True, text=True, timeout=10).stdout.strip()
        except (OSError, subprocess.SubprocessError): return ''
    return {'browser': orden('xdg-settings', 'get', 'default-web-browser'),
            'filemanager': orden('xdg-mime', 'query', 'default', 'inode/directory')}

def a_desktop(entrada, pref):
    entrada = entrada.strip()
    if entrada.startswith('preferred://'): d = pref.get(entrada[len('preferred://'):], '')
    elif entrada.startswith('applications:'): d = entrada[len('applications:'):]
    elif entrada.startswith('file://') or entrada.startswith('/'): d = os.path.basename(entrada.replace('file://', '', 1))
    else: d = entrada
    if not d: return None
    if not d.endswith('.desktop'):  # «applications:com.stremio.Stremio» → .desktop; un guion (.sh) no es una app
        if entrada.startswith(('file://', '/')): return None
        d += '.desktop'
    return d

def anclas(pans, instalados, pref, iconos=True):
    """Lanzadores de los gestores de tareas (en orden), después los iconos sueltos; sin duplicados ni ausentes."""
    crudo = []
    for p in pans:
        for _, plugin, conf in p['applets']:
            if plugin in TAREAS:
                crudo += [x for x in conf.get('launchers', LANZADORES_KDE).split(',') if x.strip()]
    for p in pans if iconos else []:
        for _, plugin, conf in p['applets']:
            if plugin == 'org.kde.plasma.icon' and conf.get('url'): crudo.append(conf['url'])
    vistos, pins, fuera = set(), [], []
    for x in crudo:
        d = a_desktop(x, pref)
        if not d or d in vistos: continue
        vistos.add(d)
        (pins if d in instalados else fuera).append(d)
    return pins, fuera

# ---------- disposición ----------
def zonas_de(applets):
    """Reparte los applets en start/center/end según los separadores (panelspacer) de KDE."""
    trozos = [[]]
    for a in applets:
        if a[1] == 'org.kde.plasma.panelspacer': trozos.append([])
        else: trozos[-1].append(a)
    if len(trozos) == 1: return {'start': trozos[0], 'center': [], 'end': []}
    if len(trozos) == 2: return {'start': trozos[0], 'center': [], 'end': trozos[1]}
    return {'start': trozos[0], 'center': sum(trozos[1:-1], []), 'end': trozos[-1]}

def colocar(applets):
    """Cada grupo va a la zona donde más applets suyos había (empate: la primera), en su primer puesto."""
    zonas = zonas_de(applets)
    cuenta = {}
    for z in POSICIONES:
        for _, plugin, _ in zonas[z]:
            g = grupo_de(plugin)
            if g: cuenta.setdefault(g, {}).setdefault(z, 0); cuenta[g][z] += 1
    sitio = {g: max(POSICIONES, key=lambda z: (c.get(z, 0), -POSICIONES.index(z))) for g, c in cuenta.items()}
    lay = {z: [] for z in POSICIONES}
    for z in POSICIONES:
        for _, plugin, _ in zonas[z]:
            g = grupo_de(plugin)
            if g and sitio[g] == z and g not in lay[z]:
                lay[z].append(g)
                if g == 'pinned': lay[z].append('running')  # las ventanas abiertas, junto a las ancladas
    return lay

def con_paneles_propios(pans):
    return any(pl.startswith(FAMILIAS) for p in pans for _, pl, _ in p['applets'])

def disposicion_tareas(pans, monitores=()):
    """Paneles pintados por el anfitrión: el dock solo hace de icontasks. monitores: nombres de izquierda a derecha."""
    notas = []
    tareas = [p for p in pans if p['applets'] and all(pl in TAREAS for _, pl, _ in p['applets'])]
    vis = {g: g in ('pinned', 'running') for g in GRUPOS}
    lay = {'start': [], 'center': ['pinned', 'running'], 'end': [g for g in GRUPOS if g not in ('pinned', 'running')]}
    c = dict(mode='dock', separate_app_dock=False, alignment='center', group_layouts={'dock': lay}, group_visibility=vis)
    if not tareas:
        c.update(edge='bottom', auto_hide=True, group_visibility={g: False for g in GRUPOS})
        return c, ['sin gestor de tareas en KDE: el dock queda vacío y oculto']
    prin = min(tareas, key=lambda p: (p['pantalla'], p['id']))
    c.update(edge=prin['borde'] or 'bottom', auto_hide=prin['visibilidad'] == 1)
    if prin['grosor']: c['icon_size'] = max(24, min(64, prin['grosor'] - 12))
    otros = {}
    for p in tareas:
        if p['pantalla'] != prin['pantalla'] and p['borde'] and p['borde'] != c['edge']:
            if p['pantalla'] < len(monitores): otros[monitores[p['pantalla']]] = {'edge': p['borde']}
            else: notas.append(f'panel de tareas de la pantalla {p["pantalla"]} ({p["borde"]}): no sé su nombre de monitor')
    c['monitor_overrides'] = otros
    return c, notas

def disposicion(pans):
    """Cambios de forma y grupos para el dock a partir de los paneles de KDE. Devuelve (cambios, notas)."""
    notas = []
    tiene = lambda p, f: any(f(pl) for _, pl, _ in p['applets'])
    es_menu = lambda pl: grupo_de(pl) == 'app_menu'
    principales = [p for p in pans if tiene(p, es_menu)] or pans
    if not principales: return {}, ['sin paneles']
    prin = principales[0]  # el de la pantalla principal (la de número más bajo)
    mismos = [p for p in pans if p['pantalla'] == prin['pantalla'] and p is not prin]
    con_tareas = [p for p in mismos if tiene(p, lambda pl: pl in TAREAS)]
    modo = 'bar' if prin['largo'] == 0 or tiene(prin, lambda pl: pl == 'org.kde.plasma.panelspacer') else 'dock'
    borde = prin['borde'] or 'bottom'
    c = dict(mode=modo, edge=borde, auto_hide=prin['visibilidad'] in (1, 2))
    if prin['grosor']: c['bar_height'] = max(ALTO_MIN, min(ALTO_MAX, prin['grosor']))
    lay = colocar(prin['applets'])
    visibles = {g for z in lay.values() for g in z}
    # Dock de apps aparte: Tessel solo lo usa con la barra arriba y el dock a la izquierda, derecha o abajo
    sep = None
    if con_tareas:
        d = con_tareas[0]
        if modo == 'bar' and borde == 'top' and d['borde'] in BORDES_DOCK_APPS: sep = d
        else: notas.append(f'dock de tareas de KDE ({d["borde"]}) unido a la barra: Tessel solo separa el dock con la barra arriba'
                           ' y el dock a la izquierda, derecha o abajo')
    c['separate_app_dock'] = sep is not None
    if sep:
        c.update(app_dock_edge=sep['borde'], app_dock_auto_hide=sep['visibilidad'] in (1, 2), app_dock_expand=sep['largo'] == 0)
        c['app_dock_group_layout'] = {'start': [], 'center': ['app_menu', 'pinned', 'running', 'files'], 'end': []}
        visibles |= {'pinned', 'running'}
        if 'app_menu' in visibles: notas.append('el menú pasa al dock de apps (Tessel lo saca de la barra)')
    elif con_tareas and 'pinned' not in visibles:
        lay['center'] += ['pinned', 'running']; visibles |= {'pinned', 'running'}
    # El dock añade al final de su zona por defecto los grupos que falten: los ponemos ocultos al final
    ocultos = [g for g in GRUPOS if g not in visibles]
    if sep:  # en la barra estos grupos no se pintan; si se desactiva el dock aparte, que queden en el centro
        lay['center'] += [g for g in ('pinned', 'running') if g not in lay['center'] and all(g not in z for z in lay.values())]
    lay['end'] += [g for g in ocultos if all(g not in z for z in lay.values())]
    c['group_layouts'] = {modo: lay}
    c['group_visibility'] = {g: g in visibles for g in GRUPOS}
    return c, notas

# ---------- validación (reglas de tessel-dock y tipos de Settings.Read) ----------
def config_dock():
    """Config actual del dock, solo lectura: por D-Bus (Read) o, si no está en marcha, del archivo."""
    try:
        r = subprocess.run(['gdbus', 'call', '--session', '--dest', 'org.tessel.Dock', '--object-path',
                            '/org/tessel/Dock/Settings', '--method', 'org.tessel.Dock.Settings.Read'],
                           capture_output=True, text=True, timeout=10)
        m = re.fullmatch(r"\('(.*)',\)", r.stdout.strip(), re.S)
        if r.returncode == 0 and m:
            texto = m.group(1).replace("\\'", "'").replace('\\\\', '\\')
            return json.loads(texto)['config'], 'D-Bus Settings.Read'
    except (OSError, subprocess.SubprocessError, ValueError, KeyError): pass
    try: return json.load(open(H + '/.config/tessel/dock/config.json')), 'config.json'
    except (OSError, ValueError): return None, 'nada'

def tipo(v):
    if isinstance(v, bool): return 'bool'
    if isinstance(v, int): return 'int'
    return type(v).__name__

def validar(cambios, base=None):
    """Lista de problemas (vacía = el dock lo aceptaría)."""
    e = []
    if base is not None:
        for k, v in cambios.items():
            if k not in base: e.append(f'clave desconocida para el dock: {k}')
            elif base[k] is not None and tipo(v) != tipo(base[k]) and not (tipo(base[k]) == 'float' and tipo(v) == 'int'):
                e.append(f'{k}: tipo {tipo(v)}, el dock usa {tipo(base[k])}')
    t = dict(base or {}, **cambios)
    if 'mode' in t and t['mode'] not in ('dock', 'bar'): e.append(f'mode inválido: {t["mode"]}')
    if 'edge' in t and t['edge'] not in BORDES: e.append(f'edge inválido: {t["edge"]}')
    if 'app_dock_edge' in t and t['app_dock_edge'] not in BORDES_DOCK_APPS: e.append(f'app_dock_edge inválido: {t["app_dock_edge"]}')
    if 'bar_height' in t and not (type(t['bar_height']) is int and (t['bar_height'] == 0 or ALTO_MIN <= t['bar_height'] <= ALTO_MAX)):
        e.append(f'bar_height fuera de rango: {t["bar_height"]}')
    for k in ('auto_hide', 'separate_app_dock', 'app_dock_auto_hide', 'app_dock_expand'):
        if k in t and type(t[k]) is not bool: e.append(f'{k} debe ser true/false')
    for p in t.get('pins', []):
        if not (isinstance(p, str) and p.endswith('.desktop') and len(p) > 8 and '/' not in p and '\\' not in p):
            e.append(f'pin inválido: {p!r}')
    gl = t.get('group_layouts', {})
    if not isinstance(gl, dict) or any(m not in ('dock', 'bar') for m in gl): e.append('group_layouts solo admite dock/bar')
    else:
        for m, lay in gl.items():
            if not isinstance(lay, dict) or set(lay) != set(POSICIONES): e.append(f'group_layouts.{m}: faltan start/center/end'); continue
            todos = [g for z in POSICIONES for g in lay[z]]
            if len(todos) != len(set(todos)): e.append(f'group_layouts.{m}: grupo repetido')
            if any(g not in GRUPOS for g in todos): e.append(f'group_layouts.{m}: grupo desconocido')
    adl = t.get('app_dock_group_layout', {})
    if adl:
        todos = [g for z in POSICIONES for g in adl.get(z, [])]
        if set(adl) != set(POSICIONES) or len(todos) != len(set(todos)) or any(g not in GRUPOS_DOCK_APPS for g in todos):
            e.append('app_dock_group_layout inválido')
    gv = t.get('group_visibility', {})
    if any(k not in GRUPOS and k != 'system_tray' for k in gv) or any(type(v) is not bool for v in gv.values()):
        e.append('group_visibility inválido')
    if t.get('separate_app_dock') and not (t.get('mode') == 'bar' and t.get('edge') == 'top'):
        e.append('aviso: separate_app_dock solo actúa con mode=bar y edge=top')
    return e

# ---------- perfiles ----------
def perfil(p, instalados, pref, base):
    A = R + p + '/archivos/'; T = R + p + '/tessel/'
    rc = A + 'plasma-org.kde.plasma.desktop-appletsrc'
    if not os.path.exists(rc): return print(f'{p}: sin appletsrc, se omite')
    if not os.path.exists(T + 'dock.json'): return print(f'{p}: falta tessel/dock.json (ejecuta antes perfiles.py {p})')
    lee = lambda f: open(f).read() if os.path.exists(f) else ''
    pans = paneles(ini(lee(rc)), ini(lee(A + 'plasmashellrc')))
    propios = con_paneles_propios(pans)
    cambios, notas = disposicion_tareas(pans, monitores()) if propios else disposicion(pans)
    pins, fuera = anclas(pans, instalados, pref, iconos=not propios)
    if pins: cambios['pins'] = pins
    else: notas.append('sin apps ancladas instaladas: se conservan los pins actuales del dock')
    dock = json.load(open(T + 'dock.json'))
    for k in PROPIAS: dock.pop(k, None)
    dock.update(cambios)
    problemas = validar(dock, base)
    if any(not x.startswith('aviso') for x in problemas):
        return print(f'{p}: NO se escribe, el dock lo rechazaría: ' + '; '.join(problemas))
    destino = SALIDA.get(p, T + 'dock.json')
    open(destino + '.nuevo', 'w').write(json.dumps(dock, indent=1, ensure_ascii=False))
    os.replace(destino + '.nuevo', destino)
    lay = cambios['group_layouts'][cambios['mode']]; vis = cambios['group_visibility']
    ver = lambda z: ','.join(g for g in lay[z] if vis[g]) or '-'
    print(f'{p}: {cambios["mode"]} {cambios["edge"]}, alto {cambios.get("bar_height", "auto")}, '
          f'ocultar {"sí" if cambios["auto_hide"] else "no"}, dock aparte '
          + (f'{cambios["app_dock_edge"]}' if cambios['separate_app_dock'] else 'no')
          + (f', por monitor {cambios["monitor_overrides"]}' if cambios.get('monitor_overrides') else '')
          + (' (paneles en el anfitrión: el dock solo hace de gestor de tareas)' if propios else ''))
    print(f'   barra: inicio[{ver("start")}] centro[{ver("center")}] final[{ver("end")}]')
    print(f'   anclas ({len(pins)}): {" ".join(x[:-8] for x in pins)}')
    if fuera: print(f'   descartadas (no instaladas): {" ".join(fuera)}')
    for n in notas + [x for x in problemas if x.startswith('aviso')]: print(f'   nota: {n}')

# ---------- autocomprobación ----------
EJEMPLO_APPLETS = """
[Containments][1]
lastScreen=0
location=3
plugin=org.kde.panel
[Containments][1][Applets][10]
plugin=xx.menu
[Containments][1][Applets][11]
plugin=org.kde.plasma.panelspacer
[Containments][1][Applets][12]
plugin=org.kde.plasma.digitalclock
[Containments][1][Applets][13]
plugin=org.kde.plasma.panelspacer
[Containments][1][Applets][14]
plugin=org.kde.plasma.volume
[Containments][1][Applets][15]
plugin=org.kde.plasma.shutdownorswitch
[Containments][1][Applets][16]
plugin=org.kde.plasma.icon
[Containments][1][Applets][16][Configuration]
url=file:///usr/share/applications/b.desktop
[Containments][1][Applets][17]
plugin=org.kde.plasma.pager
[Containments][1][General]
AppletOrder=10;17;11;12;13;14;15
[Containments][2]
lastScreen=0
location=4
plugin=org.kde.panel
[Containments][2][Applets][20]
plugin=org.kde.plasma.icontasks
[Containments][2][Applets][20][Configuration][General]
launchers=applications:a.desktop,preferred://browser,applications:falta.desktop,applications:a.desktop,preferred://filemanager
[Containments][3]
lastScreen=1
location=5
plugin=org.kde.panel
[Containments][3][Applets][30]
plugin=xx.menu
"""
EJEMPLO_SHELL = """
[PlasmaViews][Panel 1]
panelVisibility=2
panelLengthMode=0
[PlasmaViews][Panel 1][Defaults]
thickness=20
[PlasmaViews][Panel 2]
panelVisibility=1
panelLengthMode=1
[PlasmaViews][Panel 2][Defaults]
thickness=50
"""

def probar():
    fallos = []
    def igual(nombre, a, b):
        if a != b: fallos.append(f'{nombre}: {a!r} != {b!r}')
    pans = paneles(ini(EJEMPLO_APPLETS), ini(EJEMPLO_SHELL))
    igual('paneles', [(p['id'], p['pantalla'], p['borde']) for p in pans], [(1, 0, 'top'), (2, 0, 'bottom'), (3, 1, 'left')])
    igual('orden', [a for a, _, _ in pans[0]['applets']], ['10', '17', '11', '12', '13', '14', '15', '16'])
    pref = {'browser': 'web.desktop', 'filemanager': 'archivos.desktop'}
    pins, fuera = anclas(pans, {'a.desktop', 'b.desktop', 'web.desktop', 'archivos.desktop'}, pref)
    igual('pins', pins, ['a.desktop', 'web.desktop', 'archivos.desktop', 'b.desktop'])
    igual('descartadas', fuera, ['falta.desktop'])
    c, notas = disposicion(pans)
    igual('modo/borde', (c['mode'], c['edge'], c['bar_height'], c['auto_hide']), ('bar', 'top', 28, True))
    igual('dock aparte', (c['separate_app_dock'], c['app_dock_edge'], c['app_dock_auto_hide'], c['app_dock_expand']),
          (True, 'bottom', True, False))
    lay = c['group_layouts']['bar']
    igual('inicio', lay['start'], ['app_menu', 'workspaces'])
    igual('centro', lay['center'][:1], ['clock'])
    igual('final', lay['end'][:4], ['service_apps', 'session', 'pinned', 'running'])
    igual('visibles', sorted(g for g, v in c['group_visibility'].items() if v),
          sorted(['app_menu', 'workspaces', 'clock', 'service_apps', 'session', 'pinned', 'running']))
    igual('todos los grupos una vez', sorted(g for z in lay.values() for g in z), sorted(GRUPOS))
    igual('validación', [x for x in validar(dict(c, pins=pins)) if not x.startswith('aviso')], [])
    # Barra abajo con dock arriba: Tessel no lo separa, las anclas van a la barra
    c2, n2 = disposicion(paneles(ini(EJEMPLO_APPLETS.replace('location=3', 'location=4', 1).replace('location=4\nplugin=org.kde.panel\n[Containments][2][Applets]',
                                                                                                   'location=3\nplugin=org.kde.panel\n[Containments][2][Applets]')), ini(EJEMPLO_SHELL)))
    igual('sin dock aparte', (c2['edge'], c2['separate_app_dock'], 'pinned' in c2['group_layouts']['bar']['end']), ('bottom', False, True))
    igual('nota', bool(n2), True)
    # El validador rechaza valores que el dock no admite
    malos = validar({'edge': 'arriba', 'bar_height': 10, 'pins': ['x'], 'group_layouts': {'bar': {'start': ['foo'], 'center': [], 'end': []}}})
    igual('rechazos', len(malos), 4)
    base, origen = config_dock()
    if base is not None:
        igual(f'tipos ({origen})', [x for x in validar(dict(c, pins=pins), base) if not x.startswith('aviso')], [])
    print('autocomprobación: ' + ('correcta' if not fallos else 'FALLOS\n  ' + '\n  '.join(fallos)))
    return not fallos

MONITORES, SALIDA = None, {}

def monitores():
    """Nombres de los monitores de izquierda a derecha (como numeraba Plasma): --monitores o el anfitrión."""
    if MONITORES is not None: return MONITORES
    sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), 'anfitrion'))
    import disposicion as d_anf  # noqa: E402 (anfitrion/disposicion.py)
    return [m[0] for m in d_anf.monitores() if m[0]]

if __name__ == '__main__':
    if '--probar' in sys.argv: sys.exit(0 if probar() else 1)
    a = sys.argv[1:]
    if '--monitores' in a:
        i = a.index('--monitores'); MONITORES = a[i + 1].split(','); del a[i:i + 2]
    if '--salida' in a:  # --salida RUTA: escribe ahí el dock.json (solo con un perfil), sin tocar el del perfil
        i = a.index('--salida'); SALIDA['*'] = a[i + 1]; del a[i:i + 2]
    sys.argv[1:] = a
    if '*' in SALIDA and len(a) == 1: SALIDA[a[0]] = SALIDA.pop('*')
    base, origen = config_dock()
    print(f'validando contra: {origen}')
    instalados, pref = ids_instalados(), preferidas()
    for p in sys.argv[1:] or sorted(x for x in os.listdir(R) if os.path.isdir(R + x + '/archivos')):
        perfil(p, instalados, pref, base)
