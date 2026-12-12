#!/usr/bin/env python3
"""Convierte la disposición de widgets de un perfil de Plasma al widgets.json del anfitrión de Tessel.

Lee <perfil>/archivos/plasma-org.kde.plasma.desktop-appletsrc:
- escritorio (contenedores org.kde.plasma.folder): posición y tamaño de ItemGeometries-<ancho>x<alto>
  (la resolución del monitor; si no está, ItemGeometriesHorizontal) y el monitor de lastScreen;
- paneles (org.kde.panel): cada panel de KDE pasa entero a «paneles» (borde, pantalla por orden de x, grosor,
  largo, alineación, flotante y visibilidad de plasmashellrc; applets en el orden de AppletOrder con su config).
  El anfitrión los pinta él mismo; los gestores de tareas (icontasks) los hace el dock de Tessel (tessel/disposicion.py).
  Los perfiles sin applets propios en sus paneles (original) siguen como antes: corredor y sonido sueltos junto al dock.
Conserva la configuración de cada applet ([Configuration][General]) y escribe <perfil>/tessel/widgets.json:
  {"widgets": [...], "paneles": [...], "tema": <tema de Plasma>}  (el anfitrión también lee la lista antigua).

  disposicion.py [PERFIL...] [--todos] [--salida RUTA] [--ver] [--monitores DP-2,DP-1]
"""
import argparse, configparser, json, os, re, subprocess, sys

AQUI = os.path.dirname(os.path.abspath(__file__))
PERFILES = os.path.expanduser("~/.local/share/escritorios")
WIDGETS = os.path.join(AQUI, "..", "widgets")
DE_PANEL = ("corredor", "sonido")
SEP = 8  # px entre el dock y los widgets de panel
# Applets de KDE de terceros sin versión para Tessel: se cambian por el widget del Selector de la estética del perfil
# (el primero que exista de la lista), con la misma geometría.
SUSTITUTOS = {"Small.Weather.Plasma6": ("tiempo",), "com.github.prayag2.modernclock": ("reloj", "calendario"),
              "org.kde.plasma.modernclock": ("reloj", "calendario"), "org.kde.plasma.catwalk": ("corredor",)}


MONITORES = None  # --monitores: nombres de izquierda a derecha (sin preguntar a la sesión)


def monitores():
    """[(nombre, x, y, ancho, alto)] ordenados por posición, como Plasma numeraba las pantallas (0 = la de la izquierda)."""
    if MONITORES:
        return [(n, 1920 * i, 0, 1920, 1080) for i, n in enumerate(MONITORES)]
    m = []
    try:
        s = subprocess.run(["busctl", "--user", "call", "org.tessel.Dock", "/org/tessel/Dock/Settings", "org.tessel.Dock.Settings", "GetWorkareas"],
                           capture_output=True, text=True, timeout=3).stdout
        j = json.loads(json.loads(s.split(" ", 1)[1]))
        m = [(x["name"], *x["geometry"]) for x in j["monitors"]]
    except (OSError, ValueError, KeyError, IndexError, subprocess.SubprocessError):
        try:
            nombre = None
            for l in subprocess.run(["wlr-randr"], capture_output=True, text=True, timeout=3).stdout.splitlines():
                if l and not l[0].isspace():
                    nombre, tam, pos = l.split()[0], None, (0, 0)
                elif "current" in l and nombre:
                    tam = tuple(map(int, l.split()[0].split("x")))
                elif "Position:" in l and nombre:
                    pos = tuple(map(int, l.split()[1].split(",")))
                    if tam: m.append((nombre, *pos, *tam))
        except (OSError, subprocess.SubprocessError):
            pass
    return sorted(m, key=lambda x: (x[1], x[2])) or [("", 0, 0, 1920, 1080)]


def leer_ini(ruta):
    c = configparser.RawConfigParser(strict=False, interpolation=None, delimiters=("=",))
    c.optionxform = str
    c.read(ruta, encoding="utf-8")
    return c


def valor(texto, tipo):
    """Pasa el texto de KConfig al tipo de main.xml."""
    texto = texto.replace("\\s", " ").replace("\\n", "\n").replace("\\t", "\t").replace("\\\\", "\\")
    if tipo is bool:
        return texto.strip().lower() == "true"
    if tipo is int:
        try:
            return int(texto)
        except ValueError:
            return texto
    return texto


def tipos(plugin):
    sys.path.insert(0, AQUI)
    from anfitrion import por_defecto  # noqa: E402 (sin arrancar Qt: el re-exec solo ocurre en __main__)
    return {k: type(v) for k, v in por_defecto(plugin).items()}


def config_applet(ini, cont, applet, plugin):
    s = f"Containments][{cont}][Applets][{applet}][Configuration][General"
    if not ini.has_section(s):
        return {}
    t = tipos(plugin)
    return {k: valor(v, t.get(k, str)) for k, v in ini.items(s) if k in t}


def geometrias(ini, sec, ancho, alto):
    g = ini.get(sec, f"ItemGeometries-{ancho}x{alto}", fallback="") or ini.get(sec, "ItemGeometriesHorizontal", fallback="")
    return {int(a): tuple(map(int, (x, y, w, h))) for a, x, y, w, h in re.findall(r"Applet-(\d+):(-?\d+),(-?\d+),(\d+),(\d+)", g)}


def estetica(ini):
    """Prefijo de los widgets del Selector que más usa el perfil (p5, nar, esc…), o "" si no usa ninguno."""
    cuenta = {}
    for s in ini.sections():
        f = ini.get(s, "plugin", fallback="").split(".")[0]
        if f in ("p5", "p3", "nar", "esc", "cae"):
            cuenta[f] = cuenta.get(f, 0) + 1
    return max(cuenta, key=cuenta.get) if cuenta else ""


def sustituto(p, pre, hay):
    """Plugin del Selector que sustituye a `p`, o None."""
    return next((f"{pre}.{w}" for w in SUSTITUTOS.get(p, ()) if pre and f"{pre}.{w}" in hay), None)


def config_sustituto(ini, cont, applet, viejo, nuevo):
    """Config del widget nuevo: la del applet que coincida por nombre y lo que se pueda traducir del viejo."""
    cfg = config_applet(ini, cont, applet, nuevo)
    s = f"Containments][{cont}][Applets][{applet}][Configuration][General"
    v = dict(ini.items(s)) if ini.has_section(s) else {}
    if viejo == "Small.Weather.Plasma6":
        if v.get("coordinatesIP", "true").lower() == "false" and v.get("latitudeC") and v.get("longitudeC"):
            cfg["latitud"], cfg["longitud"] = v["latitudeC"], v["longitudeC"]  # si no, la de la zona horaria
        if v.get("temperatureUnit") == "1":
            cfg["unidad"] = "fahrenheit"
    return cfg


def junto_al_dock(borde, grueso, mon, ancho, alto, ocupado):
    """Posición dentro del monitor, pegada al dock por su lado de dentro, al final del borde."""
    _, _, _, mw, mh = mon
    if borde == "top":
        return mw - ocupado - ancho - SEP, grueso + SEP
    if borde == "left":
        return grueso + SEP, mh - ocupado - alto - SEP
    if borde == "right":
        return mw - grueso - ancho - SEP, mh - ocupado - alto - SEP
    return mw - ocupado - ancho - SEP, mh - grueso - alto - SEP  # bottom


UBICACION = {3: "top", 4: "bottom", 5: "left", 6: "right"}
TAREAS = ("org.kde.plasma.icontasks", "org.kde.plasma.taskmanager")
FAMILIAS = ("nar.", "p5.", "p3.", "cae.")


def entero(v, defecto=0):
    try:
        return int(v)
    except (TypeError, ValueError):
        return defecto


def leer_desktop(ruta):
    d, dentro = {}, False
    try:
        for l in open(ruta, encoding="utf-8", errors="replace"):
            l = l.strip()
            if l.startswith("["):
                dentro = l == "[Desktop Entry]"
            elif dentro and "=" in l:
                k, v = l.split("=", 1)
                d.setdefault(k.strip(), v.strip())
    except OSError:
        pass
    return d


def lanzador(cfg):
    """org.kde.plasma.icon: nombre, icono y qué abrir (el .desktop de localPath o de url)."""
    url = cfg.get("url", "").replace("file://", "", 1)
    local = cfg.get("localPath", "")
    for r in (local, url):
        if r and r.endswith(".desktop") and os.path.exists(r):
            d = leer_desktop(r)
            nombre = d.get("Name[es]") or d.get("Name") or os.path.basename(r)[:-8]
            return {"nombre": nombre, "icono": d.get("Icon", "application-x-executable"), "abrir": r}
    if url and os.path.exists(url):
        return {"nombre": os.path.basename(url), "icono": "application-x-executable", "abrir": url}
    return None


def alineacion(v):
    v = entero(v, 4)
    return "izquierda" if v & 1 else "derecha" if v & 2 else "centro"


def paneles_kde(ini, shell, mons, con_tareas=False):
    """Lista de paneles para el anfitrión (sin los de solo tareas, que hace el dock de Tessel)."""
    hay = set(os.listdir(WIDGETS)) if os.path.isdir(WIDGETS) else set()
    res = []
    conts = sorted({int(m[1]) for s in ini.sections() if (m := re.fullmatch(r"Containments\]\[(\d+)", s))})
    for c in conts:
        sec = f"Containments][{c}"
        if ini.get(sec, "plugin", fallback="") != "org.kde.panel":
            continue
        applets = {str(m[1]): ini.get(s, "plugin", fallback="") for s in ini.sections()
                   if (m := re.fullmatch(rf"Containments\]\[{c}\]\[Applets\]\[(\d+)", s))}
        orden = [a for a in ini.get(f"{sec}][General", "AppletOrder", fallback="").split(";") if a in applets]
        orden += sorted((a for a in applets if a not in orden), key=int)
        if all(applets[a] in TAREAS for a in orden) and not con_tareas:
            continue
        vista = f"PlasmaViews][Panel {c}"
        g = lambda k, d=None: shell.get(vista, k, fallback=d) if shell.has_section(vista) else d
        grosor = entero(shell.get(vista + "][Defaults", "thickness", fallback="0") if shell.has_section(vista + "][Defaults") else 0)
        if not grosor:
            grosor = next((entero(shell.get(s, "thickness")) for s in shell.sections() if s.startswith(vista) and shell.has_option(s, "thickness")), 44)
        lista = []
        for a in orden:
            p = applets[a]
            e = {"id": f"{p}-{a}", "plugin": p}
            if p in hay:
                e["config"] = config_applet(ini, c, a, p)
            else:
                crudo = {}
                for sub in ("][Configuration", "][Configuration][General"):
                    s2 = f"{sec}][Applets][{a}{sub}"
                    if ini.has_section(s2):
                        crudo.update(dict(ini.items(s2)))
                if p == "org.kde.plasma.icon":
                    l = lanzador(crudo)
                    if not l:
                        continue
                    e["lanzador"] = l
                elif p == "org.kde.plasma.panelspacer":
                    e["expandir"] = crudo.get("expanding", "true") != "false"
                    if crudo.get("length"):
                        e["largo"] = entero(crudo["length"])
                elif p.split(".")[0] + "." in FAMILIAS:
                    continue  # applet propio sin versión para Tessel
            lista.append(e)
        n = entero(ini.get(sec, "lastScreen", fallback="0"))
        res.append({"id": c, "pantalla": n if n < len(mons) else 0, "borde": UBICACION.get(entero(ini.get(sec, "location", fallback="4")), "bottom"),
                    "grosor": grosor, "flotante": g("floating", "0") == "1",
                    "largo": "llenar" if g("panelLengthMode", "0") == "0" else "ajustar",
                    "alineacion": alineacion(g("alignment", "132")), "visibilidad": entero(g("panelVisibility", "0")),
                    "applets": lista})
    return res


def disposicion(perfil):
    d = os.path.join(PERFILES, perfil)
    ini = leer_ini(os.path.join(d, "archivos", "plasma-org.kde.plasma.desktop-appletsrc"))
    try:
        dock = json.load(open(os.path.join(d, "tessel", "dock.json")))
    except (OSError, ValueError):
        dock = {}
    borde, grueso = dock.get("edge", "bottom"), int(dock.get("bar_height") or dock.get("icon_size") or 48)
    mons = monitores()
    hay = set(os.listdir(WIDGETS)) if os.path.isdir(WIDGETS) else set()
    pre = estetica(ini)
    shell = leer_ini(os.path.join(d, "archivos", "plasmashellrc"))
    tema = leer_ini(os.path.join(d, "archivos", "plasmarc")).get("Theme", "name", fallback="")
    paneles = paneles_kde(ini, shell, mons)
    propios = any(a["plugin"].startswith(FAMILIAS) for p in paneles for a in p["applets"])
    if not propios:
        paneles = []
    lista, ocupado, avisos = [], {}, []
    conts = sorted({int(m[1]) for s in ini.sections() if (m := re.fullmatch(r"Containments\]\[(\d+)", s))})
    for c in conts:
        sec = f"Containments][{c}"
        tipo = ini.get(sec, "plugin", fallback="")
        n = int(ini.get(sec, "lastScreen", fallback="0") or 0)
        mon = mons[n] if n < len(mons) else mons[0]
        applets = {int(m[1]): ini.get(s, "plugin", fallback="") for s in ini.sections()
                   if (m := re.fullmatch(rf"Containments\]\[{c}\]\[Applets\]\[(\d+)", s))}
        if tipo == "org.kde.plasma.folder":
            for a, (x, y, w, h) in geometrias(ini, sec, mon[3], mon[4]).items():
                p = applets.get(a)
                if not p:
                    continue  # geometría de un applet que ya no existe
                if p in SUSTITUTOS and (nuevo := sustituto(p, pre, hay)):
                    cfg, p = config_sustituto(ini, c, a, p, nuevo), nuevo
                elif p not in hay:
                    avisos.append(p); continue
                else:
                    cfg = config_applet(ini, c, a, p)
                lista.append({"id": f"{p}-{a}", "plugin": p, "monitor": mon[0], "x": max(0, x), "y": max(0, y),
                              "ancho": w, "alto": h, "config": cfg})
        elif tipo == "org.kde.panel" and not propios:
            for a, p in sorted(applets.items()):
                if p.split(".")[-1] not in DE_PANEL or p not in hay:
                    continue
                cfg = config_applet(ini, c, a, p)
                alto = grueso if borde in ("top", "bottom") else 72
                if p.endswith("sonido"):
                    ancho = int(cfg.get("ancho", 180))
                else:  # corredor: el dibujo es de 230x96 (124x96 sin número)
                    ancho = round(alto * (230 if cfg.get("numero", True) else 124) / 96)
                if borde in ("left", "right"):
                    ancho, alto = grueso * 2, round(grueso * 2 * 96 / 230)
                ya = ocupado.get(mon[0], 0)
                x, y = junto_al_dock(borde, grueso, mon, ancho, alto, ya)
                ocupado[mon[0]] = ya + (ancho if borde in ("top", "bottom") else alto) + SEP
                lista.append({"id": f"{p}-{a}", "plugin": p, "monitor": mon[0], "x": x, "y": y,
                              "ancho": ancho, "alto": alto, "barra": True, "config": cfg})
    # En Plasma los widgets del escritorio se colocan dentro del área libre: lo que reservan los paneles visibles de
    # arriba y de la izquierda desplaza x/y (un panel flotante reserva además su hueco de 8 px por cada lado).
    todos = paneles_kde(ini, shell, mons, con_tareas=True) if propios else []
    for w in lista:
        n = next((i for i, m in enumerate(mons) if m[0] == w["monitor"]), 0)
        for q in todos:
            visible = q["visibilidad"] != 1 or any(a["plugin"].endswith(".menu") for a in q["applets"])
            if q["pantalla"] == n and visible and q["borde"] in ("top", "left"):
                w["y" if q["borde"] == "top" else "x"] += q["grosor"] + (16 if q["flotante"] else 0)
    return {"widgets": lista, "paneles": paneles, "tema": tema}, sorted(set(avisos))


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("perfiles", nargs="*")
    ap.add_argument("--todos", action="store_true", help="todos los perfiles con appletsrc")
    ap.add_argument("--salida", help="escribir aquí (solo con un perfil)")
    ap.add_argument("--ver", action="store_true", help="mostrar sin escribir")
    ap.add_argument("--monitores", help="nombres de los monitores de izquierda a derecha, p. ej. DP-2,DP-1")
    a = ap.parse_args()
    global MONITORES
    MONITORES = a.monitores.split(",") if a.monitores else None
    ps = a.perfiles or ([p for p in sorted(os.listdir(PERFILES)) if os.path.exists(os.path.join(PERFILES, p, "archivos", "plasma-org.kde.plasma.desktop-appletsrc"))] if a.todos else [])
    if not ps:
        ap.error("di un perfil o --todos")
    for p in ps:
        datos, avisos = disposicion(p)
        lista = datos["widgets"]
        texto = json.dumps(datos, ensure_ascii=False, indent=2)
        if a.ver:
            print(f"== {p}  (tema {datos['tema']})"); [print(f"  {w['id']:28} {w['monitor']:5} {w['x']:5},{w['y']:<5} {w['ancho']}x{w['alto']}{'  (barra)' if w.get('barra') else ''}") for w in lista]
            for q in datos["paneles"]:
                print(f"  panel {q['id']} pantalla {q['pantalla']} {q['borde']} {q['grosor']}px {q['largo']} {q['alineacion']}{' flotante' if q['flotante'] else ''} vis={q['visibilidad']}: "
                      + " ".join(x["plugin"].replace("org.kde.plasma.", "") for x in q["applets"]))
        else:
            ruta = a.salida or os.path.join(PERFILES, p, "tessel", "widgets.json")
            os.makedirs(os.path.dirname(ruta), exist_ok=True)
            open(ruta + ".tmp", "w").write(texto); os.replace(ruta + ".tmp", ruta)
            print(f"{p}: {len(lista)} widgets y {len(datos['paneles'])} paneles → {ruta}")
        if avisos:
            print(f"  sin versión para Tessel: {', '.join(avisos)}", file=sys.stderr)


if __name__ == "__main__":
    main()
