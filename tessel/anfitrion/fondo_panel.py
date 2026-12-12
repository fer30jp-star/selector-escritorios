"""Fondo de un panel con el tema de Plasma del perfil (widgets/panel-background.svgz), como FrameSvg.

Pinta en una imagen del tamaño exacto del panel las nueve piezas del marco (esquinas, bordes estirados y centro),
con el prefijo del borde (north/south/west/east) si el tema lo trae, y sin las piezas del lado pegado a la pantalla
cuando el panel no flota (igual que Plasma desactiva esos bordes). Devuelve la ruta de un PNG en la caché.
"""
import hashlib, os
from PySide6.QtCore import QRectF, Qt
from PySide6.QtGui import QImage, QPainter
from PySide6.QtSvg import QSvgRenderer

TEMAS = [os.path.expanduser("~/.local/share/plasma/desktoptheme"), "/usr/share/plasma/desktoptheme"]
CACHE = os.path.join(os.environ.get("XDG_CACHE_HOME") or os.path.expanduser("~/.cache"), "escritorios-tessel", "paneles")
PREFIJO = {"top": "north-", "bottom": "south-", "left": "west-", "right": "east-"}
_svg = {}


def archivo_tema(tema, pieza="widgets/panel-background"):
    for d in TEMAS:
        for ext in (".svgz", ".svg"):
            r = os.path.join(d, tema, pieza + ext)
            if os.path.exists(r):
                return r
    return ""


def _render(ruta):
    if ruta not in _svg:
        _svg[ruta] = QSvgRenderer(ruta)
    return _svg[ruta]


def margenes(tema, borde, flotante, pieza="widgets/panel-background"):
    """(izq, arriba, der, abajo) que ocupa el marco: el contenido va dentro."""
    r = archivo_tema(tema, pieza)
    if not r:
        return (0, 0, 0, 0)
    s = _render(r)
    p = "" if flotante or not s.elementExists(PREFIJO.get(borde, "") + "center") else PREFIJO.get(borde, "")
    def tam(e, eje):
        for nombre in (p + "hint-" + e + "-margin", p + e):
            if s.elementExists(nombre):
                b = s.boundsOnElement(nombre)
                return round(b.width() if eje == "w" else b.height())
        return 0
    m = [tam("left", "w"), tam("top", "h"), tam("right", "w"), tam("bottom", "h")]
    if not flotante:  # el lado pegado a la pantalla no tiene marco
        m[{"left": 0, "top": 1, "right": 2, "bottom": 3}.get(borde, 3)] = 0
    return tuple(m)


def pintar(tema, borde, flotante, ancho, alto, pegado_inicio=False, pegado_fin=False, pieza="widgets/panel-background"):
    """PNG del fondo. pegado_inicio/fin: el panel llega al extremo de la pantalla por ese lado (sin marco ahí)."""
    r = archivo_tema(tema, pieza)
    ancho, alto = int(ancho), int(alto)
    if not r or ancho <= 0 or alto <= 0:
        return ""
    clave = hashlib.md5(f"{r}|{os.path.getmtime(r)}|{borde}|{flotante}|{ancho}x{alto}|{pegado_inicio}|{pegado_fin}".encode()).hexdigest()
    salida = os.path.join(CACHE, clave + ".png")
    if os.path.exists(salida):
        return salida
    s = _render(r)
    p = PREFIJO.get(borde, "")
    if flotante or not s.elementExists(p + "center"):
        p = ""
    # bordes activos (como FrameSvg.enabledBorders)
    activos = {"left", "top", "right", "bottom"}
    if not flotante:
        activos.discard(borde)
        horizontal = borde in ("top", "bottom")
        if pegado_inicio:
            activos.discard("left" if horizontal else "top")
        if pegado_fin:
            activos.discard("right" if horizontal else "bottom")

    def tam(e):
        n = p + e
        return s.boundsOnElement(n) if s.elementExists(n) else QRectF()
    izq = tam("left").width() if "left" in activos else 0
    der = tam("right").width() if "right" in activos else 0
    arr = tam("top").height() if "top" in activos else 0
    aba = tam("bottom").height() if "bottom" in activos else 0
    izq, der = min(izq, ancho / 2), min(der, ancho / 2)
    arr, aba = min(arr, alto / 2), min(aba, alto / 2)

    img = QImage(ancho, alto, QImage.Format_ARGB32_Premultiplied)
    img.fill(Qt.transparent)
    q = QPainter(img)
    q.setRenderHint(QPainter.SmoothPixmapTransform)
    def pon(e, x, y, w, h):
        if w > 0 and h > 0 and s.elementExists(p + e):
            s.render(q, p + e, QRectF(x, y, w, h))
    cw, ch = ancho - izq - der, alto - arr - aba
    pon("center", izq, arr, cw, ch)
    if arr: pon("top", izq, 0, cw, arr)
    if aba: pon("bottom", izq, alto - aba, cw, aba)
    if izq: pon("left", 0, arr, izq, ch)
    if der: pon("right", ancho - der, arr, der, ch)
    if arr and izq: pon("topleft", 0, 0, izq, arr)
    if arr and der: pon("topright", ancho - der, 0, der, arr)
    if aba and izq: pon("bottomleft", 0, alto - aba, izq, aba)
    if aba and der: pon("bottomright", ancho - der, alto - aba, der, aba)
    q.end()
    os.makedirs(CACHE, exist_ok=True)
    img.save(salida)
    return salida
