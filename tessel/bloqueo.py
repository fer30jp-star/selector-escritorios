#!/usr/bin/env python3
"""Pantalla de bloqueo, avisos y OSD de Tessel con la estética de un perfil.
Uso: bloqueo.py <perfil>          (tessel-original = deja todo como estaba)

Qué toca (todo en el usuario, sin root, sin reiniciar nada):
  ~/.config/tessel/lock-screen.json     fondo del bloqueo (imagen del perfil) y color de respaldo.
                                        tessel-lock lo relee en cada tick mientras está abierto;
                                        si no, lo lee al bloquear la próxima vez.
  ~/.config/gtk-4.0/escritorio-bloqueo.css   CSS nuestro: acento, fondo, texto, radio y letra
                                        para .tessel-lock, .tessel-notifications y .adjustment-osd.
  ~/.config/gtk-4.0/gtk.css             una sola línea @import al principio. GTK lo carga con
                                        prioridad USER (800), por encima del CSS propio de esas apps
                                        (APPLICATION+30 = 630). El dock conserva nuestras líneas y solo
                                        añade/quita su import al final.
GTK lee gtk.css al arrancar cada proceso: el bloqueo lo coge en el próximo bloqueo (es un proceso
nuevo cada vez); los avisos y el OSD de volumen/brillo, cuando sus servicios se reinicien
(tessel-notifications, tessel-audio, tessel-brightness) o en la próxima sesión.
Copia única de lo que había en ~/.local/share/escritorios/tessel-original/bloqueo/."""
import os, sys, json, glob, shutil

H = os.path.expanduser('~')
R = H + '/.local/share/escritorios/'
C = os.environ.get('XDG_CONFIG_HOME') or H + '/.config'
FONDOS = H + '/Pictures/Wallpapers/'
ORIG = R + 'tessel-original/bloqueo/'
BLOQUEO = C + '/tessel/lock-screen.json'
GTKCSS = C + '/gtk-4.0/gtk.css'
NUESTRO = C + '/gtk-4.0/escritorio-bloqueo.css'
IMPORT = '@import url("escritorio-bloqueo.css"); /* Selector de escritorios: bloqueo, avisos y OSD */\n'
CABECERA = '/* Generado por SelectorEscritorios/tessel/bloqueo.py: no editar a mano. */\n'
# Archivos que respaldamos (ruta relativa a ~/.config → ruta real)
TOCADOS = {'tessel/lock-screen.json': BLOQUEO, 'gtk-4.0/gtk.css': GTKCSS,
           'gtk-4.0/escritorio-bloqueo.css': NUESTRO}
# Claves que acepta LockConfig::parse (crates/locking/src/config.rs); las demás se ignoran al leer
CLAVES = ('wallpaper_mode', 'picture', 'slideshow', 'interval', 'placement', 'background_color',
          'follow_appearance', 'transparency_enabled', 'transparency', 'blur', 'blur_strength',
          'show_assistant_name', 'show_voice', 'assistant_name', 'voice_log', 'show_weather',
          'show_forecast', 'pause_media', 'show_media', 'show_battery', 'show_notifications',
          'notification_app_names')
IMAGENES = ('.png', '.jpg', '.jpeg', '.webp', '.bmp', '.tif', '.tiff', '.avif')  # IMAGE_EXTENSIONS


def escribe(ruta, texto, modo=None):
    """Escritura atómica (temporal + os.replace), conservando el modo si no se indica otro."""
    os.makedirs(os.path.dirname(ruta), exist_ok=True)
    if modo is None and os.path.exists(ruta):
        modo = os.stat(ruta).st_mode & 0o7777
    tmp = ruta + '.nuevo'
    with open(tmp, 'w') as f:
        f.write(texto)
    if modo is not None:
        os.chmod(tmp, modo)
    os.replace(tmp, ruta)


def guardar_original():
    """Una sola vez: copia de lo que había y lista de los que no existían."""
    if os.path.exists(ORIG + 'listo'):
        return
    os.makedirs(ORIG, exist_ok=True)
    ausentes = []
    for rel, ruta in TOCADOS.items():
        if os.path.isfile(ruta):
            os.makedirs(os.path.dirname(ORIG + rel), exist_ok=True)
            shutil.copy2(ruta, ORIG + rel)
        else:
            ausentes.append(rel)
    json.dump({'ausentes': ausentes}, open(ORIG + 'ausentes.json', 'w'), indent=1)
    open(ORIG + 'listo', 'w').write('1\n')


def sin_import(texto):
    return ''.join(l for l in texto.splitlines(True) if l != IMPORT and l.rstrip('\n') != IMPORT.rstrip('\n'))


def poner_import():
    """Nuestra línea va la primera: así el bloque «separador + import» del dock sigue
    contiguo al final y el dock lo quita y lo vuelve a poner sin tocarnos."""
    actual = open(GTKCSS).read() if os.path.exists(GTKCSS) else ''
    bom = '﻿' if actual.startswith('﻿') else ''
    nuevo = bom + IMPORT + sin_import(actual[len(bom):])
    if nuevo != actual:
        escribe(GTKCSS, nuevo, None if os.path.exists(GTKCSS) else 0o644)


def quitar_import():
    if os.path.exists(GTKCSS):
        actual = open(GTKCSS).read()
        nuevo = sin_import(actual)
        if nuevo != actual:
            escribe(GTKCSS, nuevo)


def imagen_del_perfil(p):
    """perfil.json → «imagen»; si no hay, el primer PNG/JPG de Wallpapers que empiece por «<perfil>-»."""
    try:
        img = json.load(open(R + p + '/perfil.json')).get('imagen')
    except (OSError, ValueError):
        img = None
    if img:
        ruta = img if img.startswith('/') else FONDOS + img
        if os.path.isfile(ruta):
            return ruta
    for ruta in sorted(glob.glob(FONDOS + p + '-*')):
        if ruta.lower().endswith(IMAGENES) and os.path.isfile(ruta):
            return ruta
    return None


def leer_bloqueo():
    try:
        d = json.load(open(BLOQUEO))
        return {k: v for k, v in d.items() if k in CLAVES} if isinstance(d, dict) else {}
    except (OSError, ValueError):
        return {}


def hexa(c):
    c = (c or '').strip()
    return c.lower() if len(c) == 7 and c[0] == '#' and all(x in '0123456789abcdefABCDEF' for x in c[1:]) else None


def rgba(h, a):
    return 'rgba(%d,%d,%d,%.2f)' % (int(h[1:3], 16), int(h[3:5], 16), int(h[5:7], 16), a)


def css(c, radio, letra, oscuro):
    """CSS por componente. Solo selectores con la clase de la app: no afecta a otras ventanas GTK."""
    fondo, texto, acento = c['fondo'], c['texto'], c['acento']
    sobre = c.get('sobre') or ('#000000' if oscuro else '#ffffff')
    rojo = c.get('rojo') or acento
    r = max(0, int(radio))
    letra_css = f'font-family: "{letra}";' if letra else ''
    return CABECERA + f"""
/* ── Pantalla de bloqueo (tessel-lock; tessel-login es del sistema y no se toca) ── */
.tessel-lock .lock-clock, .tessel-lock .family-clock {{ {letra_css} color: white;
    text-shadow: 0 2px 10px {rgba(acento, .55)}, 0 2px 6px rgba(0,0,0,.8); }}
.tessel-lock .lock-date, .tessel-lock .family-date {{ {letra_css} color: {acento};
    text-shadow: 0 1px 6px rgba(0,0,0,.85); }}
.tessel-lock .family-avatar {{ border-color: {acento}; background-color: {rgba(fondo, .55)}; }}
.tessel-lock entry.lock-password, .tessel-lock entry.family-password {{
    background-color: {rgba(fondo, .82)}; color: {texto}; border: 1px solid {rgba(acento, .55)}; }}
.tessel-lock entry.lock-password:focus-within, .tessel-lock entry.family-password:focus-within {{
    border-color: {acento}; box-shadow: 0 0 0 2px {rgba(acento, .45)}; }}
.tessel-lock button.lock-action, .tessel-lock menubutton.family-action > button {{
    background-color: {rgba(fondo, .78)}; color: {texto}; border-color: {rgba(acento, .45)}; }}
.tessel-lock button.lock-action.suggested-action {{ background-color: {acento}; color: {sobre}; border-color: {acento}; }}
.tessel-lock button.lock-action.suggested-action:hover {{ background-color: shade({acento}, 1.12); }}
.tessel-lock .lock-hint {{ background: {rgba(fondo, .96)}; color: {texto}; border-color: {rgba(acento, .5)}; border-radius: {r}px; }}
.tessel-lock popover contents {{ background-color: {fondo}; color: {texto}; border-radius: {r}px; }}

/* ── Avisos (tessel-notifications: tarjetas emergentes, historial y ajustes) ── */
.tessel-notifications .popup-surface {{ background-color: {rgba(fondo, .96)}; color: {texto};
    border: 1px solid {rgba(acento, .45)}; border-radius: {r}px; }}
.tessel-notifications .notification-card, .tessel-notifications .notification-card.popup-surface,
.tessel-notifications .settings-card, .tessel-notifications .dnd-card {{ border-radius: {r}px; }}
.tessel-notifications .notification-card.popup-surface {{ border-left: 4px solid {acento}; }}
.tessel-notifications .notification-card.critical {{ border-color: {rojo}; }}
.tessel-notifications .notification-summary {{ {letra_css} }}
.tessel-notifications .notification-app, .tessel-notifications .notification-unread {{ color: {acento}; }}
.tessel-notifications .count-badge {{ background-color: {acento}; color: {sobre}; }}
.tessel-notifications button {{ border-radius: {r}px; }}
.tessel-notifications button.primary, .tessel-notifications button.suggested-action {{ background-color: {acento}; color: {sobre}; }}
.tessel-notifications progressbar progress {{ background-color: {acento}; }}

/* ── OSD de volumen y brillo (crates/gtk/src/osd.rs, ventana .adjustment-osd) ── */
.adjustment-osd .popup-surface {{ background-color: {rgba(fondo, .95)}; color: {texto};
    border: 1px solid {rgba(acento, .5)}; border-radius: {r}px; }}
.adjustment-osd .osd-title, .adjustment-osd .osd-value {{ {letra_css} }}
.adjustment-osd .osd-value {{ color: {acento}; }}
.adjustment-osd progressbar trough {{ background: {rgba(texto, .14)}; }}
.adjustment-osd progressbar progress {{ background: {acento}; }}
"""


def restaurar():
    if not os.path.exists(ORIG + 'listo'):
        sys.exit('No hay copia previa en ' + ORIG + ': nada que restaurar.')
    ausentes = json.load(open(ORIG + 'ausentes.json')).get('ausentes', [])
    # lock-screen.json: la copia, o borrarlo si antes no existía (Tessel vuelve a sus valores por defecto)
    rel = 'tessel/lock-screen.json'
    if rel in ausentes:
        if os.path.exists(BLOQUEO):
            os.remove(BLOQUEO)
    elif os.path.exists(ORIG + rel):
        shutil.copy2(ORIG + rel, BLOQUEO)
    # gtk.css: no se copia la versión vieja (el dock la habrá cambiado); solo se quita nuestra línea
    quitar_import()
    if os.path.exists(NUESTRO):
        os.remove(NUESTRO)
    if 'gtk-4.0/escritorio-bloqueo.css' not in ausentes and os.path.exists(ORIG + 'gtk-4.0/escritorio-bloqueo.css'):
        shutil.copy2(ORIG + 'gtk-4.0/escritorio-bloqueo.css', NUESTRO)
    print('Bloqueo, avisos y OSD: restaurados como estaban antes del selector')


def aplicar(p):
    guardar_original()
    if p == 'tessel-original':
        return restaurar()
    T = R + p + '/tessel/'
    if not os.path.exists(T + 'apariencia.json'):
        sys.exit(f'«{p}» no está convertido: ejecuta perfiles.py {p}')
    a = json.load(open(T + 'apariencia.json'))
    c = {k: hexa(v) for k, v in a.get('colores', {}).items()}
    if not (c.get('fondo') and c.get('texto') and c.get('acento')):
        sys.exit(f'«{p}»: faltan colores fondo/texto/acento en apariencia.json')

    # 1) Fondo del bloqueo. Sin imagen propia se queda en «desktop» (el fondo de Tessel).
    d = leer_bloqueo()
    img = imagen_del_perfil(p)
    if img:
        d.update(wallpaper_mode='picture', picture=img, placement='fill')
    else:
        d.update(wallpaper_mode='desktop', picture='')
        print(f'«{p}» no tiene imagen de fondo: el bloqueo usa el fondo del escritorio de Tessel')
    d['background_color'] = c['fondo']  # color de respaldo mientras carga o si falla la imagen
    # Orden de campos de LockConfig.to_map; JSON con sangría 2 y modo 0600 como el propio Tessel
    d = {k: d[k] for k in CLAVES if k in d}
    escribe(BLOQUEO, json.dumps(d, indent=2, ensure_ascii=False) + '\n', 0o600)

    # 2) CSS de usuario para bloqueo, avisos y OSD
    escribe(NUESTRO, css(c, a.get('radio', 8), a.get('letra'), a.get('oscuro', True)), 0o644)
    poner_import()
    print(f'«{p}» aplicado al bloqueo{" (" + os.path.basename(img) + ")" if img else ""}, avisos y OSD.\n'
          'El bloqueo lo verá la próxima vez que bloquees; avisos y OSD cuando se reinicien sus servicios.')


aplicar(sys.argv[1] if len(sys.argv) > 1 else sys.exit(__doc__))
