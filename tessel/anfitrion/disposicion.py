#!/usr/bin/env python3
"""Convierte la disposición de widgets de un perfil de Plasma al widgets.json del anfitrión de Tessel.

Lee <perfil>/archivos/plasma-org.kde.plasma.desktop-appletsrc:
- escritorio (contenedores org.kde.plasma.folder): posición y tamaño de ItemGeometries-<ancho>x<alto>
  (la resolución del monitor; si no está, ItemGeometriesHorizontal) y el monitor de lastScreen;
- panel: solo los widgets con versión suelta (corredor y sonido), puestos junto al dock
  (su borde y alto salen de <perfil>/tessel/dock.json).
Conserva la configuración de cada applet ([Configuration][General]) y escribe <perfil>/tessel/widgets.json.

  disposicion.py [PERFIL...] [--todos] [--salida RUTA] [--ver]
"""
import argparse, configparser, json, os, re, subprocess, sys

AQUI = os.path.dirname(os.path.abspath(__file__))
PERFILES = os.path.expanduser("~/.local/share/escritorios")
WIDGETS = os.path.join(AQUI, "..", "widgets")
DE_PANEL = ("corredor", "sonido")
SEP = 8  # px entre el dock y los widgets de panel


def monitores():
    """[(nombre, x, y, ancho, alto)] ordenados por posición, como Plasma numeraba las pantallas (0 = la de la izquierda)."""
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
                if p not in hay:
                    avisos.append(p); continue
                lista.append({"id": f"{p}-{a}", "plugin": p, "monitor": mon[0], "x": max(0, x), "y": max(0, y),
                              "ancho": w, "alto": h, "config": config_applet(ini, c, a, p)})
        elif tipo == "org.kde.panel":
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
    return lista, sorted(set(avisos))


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("perfiles", nargs="*")
    ap.add_argument("--todos", action="store_true", help="todos los perfiles con appletsrc")
    ap.add_argument("--salida", help="escribir aquí (solo con un perfil)")
    ap.add_argument("--ver", action="store_true", help="mostrar sin escribir")
    a = ap.parse_args()
    ps = a.perfiles or ([p for p in sorted(os.listdir(PERFILES)) if os.path.exists(os.path.join(PERFILES, p, "archivos", "plasma-org.kde.plasma.desktop-appletsrc"))] if a.todos else [])
    if not ps:
        ap.error("di un perfil o --todos")
    for p in ps:
        lista, avisos = disposicion(p)
        texto = json.dumps(lista, ensure_ascii=False, indent=2)
        if a.ver:
            print(f"== {p}"); [print(f"  {w['id']:28} {w['monitor']:5} {w['x']:5},{w['y']:<5} {w['ancho']}x{w['alto']}{'  (barra)' if w.get('barra') else ''}") for w in lista]
        else:
            ruta = a.salida or os.path.join(PERFILES, p, "tessel", "widgets.json")
            os.makedirs(os.path.dirname(ruta), exist_ok=True)
            open(ruta + ".tmp", "w").write(texto); os.replace(ruta + ".tmp", ruta)
            print(f"{p}: {len(lista)} widgets → {ruta}")
        if avisos:
            print(f"  sin versión para Tessel: {', '.join(avisos)}", file=sys.stderr)


if __name__ == "__main__":
    main()
