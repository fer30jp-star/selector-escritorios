#!/usr/bin/env python3
"""Anfitrión de widgets para Tessel: muestra los widgets QML del Selector sin Plasma.

Lee el widgets.json del perfil activo (~/.local/share/escritorios/<actual-tessel>/tessel/widgets.json;
si no hay, ~/.config/escritorios-tessel/widgets.json): {"widgets": [...], "paneles": [...], "tema": ...}
(o solo la lista de widgets, el formato antiguo). Cada widget es
  {"id", "plugin", "monitor", "x", "y", "ancho", "alto", "barra", "config": {...}}
y abre cada widget (generado con `widgets.py --destino tessel` en tessel/widgets/<plugin>)
en su propia ventana layer-shell, en la capa Bottom. Alt + arrastrar mueve y guarda x/y;
los cambios de Plasmoid.configuration se guardan en "config". "barra": true lo dibuja como en el panel.
Cada panel (los de KDE, ver disposicion.py) es una ventana layer-shell en su borde con sus applets en modo
compacto (qml/Panel.qml); los de KDE sin versión propia usan comun-tessel/panel/ y el menú, los juegos y el
tablero abren los programas residentes.
Recarga sola cuando cambia el perfil activo o su widgets.json. Solo corre una instancia:
volver a lanzarlo hace que la que ya corre recargue.

  anfitrion.py [--config RUTA] [--solo ID,ID] [--ejemplo]
"""
import argparse, glob, json, os, shlex, shutil, signal, subprocess, sys
import xml.etree.ElementTree as ET

AQUI = os.path.dirname(os.path.abspath(__file__))
LSQ = os.path.expanduser("~/.local/opt/layer-shell-qt/usr/lib64")
WIDGETS = os.path.join(AQUI, "..", "widgets")
PERFILES = os.path.expanduser("~/.local/share/escritorios")
ACTUAL = os.path.join(PERFILES, "actual-tessel")
RESPALDO = os.path.expanduser("~/.config/escritorios-tessel/widgets.json")
ENCHUFE = f"escritorios-tessel-anfitrion-{os.getuid()}"
EJEMPLO = [
    {"id": "sistema", "plugin": "p5.sistema", "monitor": "", "x": 40, "y": 60, "config": {}},
    {"id": "corredor", "plugin": "p5.corredor", "monitor": "", "x": 40, "y": 360, "config": {}},
    {"id": "sonido", "plugin": "p5.sonido", "monitor": "", "x": 480, "y": 60, "config": {}},
]

# layer-shell-qt vive fuera del sistema: el cargador de bibliotecas lo necesita antes de arrancar
if __name__ == "__main__" and os.path.isdir(LSQ) and LSQ not in os.environ.get("LD_LIBRARY_PATH", "").split(":"):
    env = dict(os.environ)
    env["LD_LIBRARY_PATH"] = ":".join(p for p in (LSQ, env.get("LD_LIBRARY_PATH")) if p)
    env["QT_PLUGIN_PATH"] = ":".join(p for p in (LSQ + "/qt6/plugins", env.get("QT_PLUGIN_PATH"), "/usr/lib64/qt6/plugins") if p)
    os.execve(sys.executable, [sys.executable, os.path.abspath(__file__)] + sys.argv[1:], env)

from PySide6.QtCore import QCoreApplication, QEvent, QFileSystemWatcher, QObject, QMargins, QProcess, QTimer, QUrl, Slot, qInstallMessageHandler, QtMsgType
from PySide6.QtGui import QGuiApplication, QIcon, QScreen
from PySide6.QtNetwork import QLocalServer, QLocalSocket
from PySide6.QtQuick import QQuickItem  # noqa: F401 (registra el conversor de QQuickItem*)
from PySide6.QtQml import qmlContext, QQmlApplicationEngine, QQmlEngine, QQmlComponent, QQmlProperty, QQmlPropertyMap, qmlRegisterSingletonInstance, qmlRegisterType
from proveedores import Ejecutor, Espacios, Reproductor, Sensores, Tiempo, Volumen, registrar
import fondo_panel

PANEL = os.path.join(AQUI, "comun-tessel", "panel")
# applets de KDE sin versión propia → (QML de comun-tessel/panel, propiedades)
SIMBOLO = lambda icono, orden="", **k: ("Boton.qml", dict(icono=icono, orden=orden, **k))
PROPIOS_KDE = {
    "org.kde.plasma.icon": ("Lanzador.qml", {}),
    "org.kde.plasma.volume": ("Volumen.qml", {}),
    "org.kde.plasma.battery": ("Bateria.qml", {}),
    "org.kde.plasma.shutdownorswitch": SIMBOLO("system-shutdown-symbolic", "tessel-action session-menu"),
    "org.kde.plasma.lock_logout": SIMBOLO("system-shutdown-symbolic", "tessel-action session-menu"),
    "org.kde.plasma.notifications": SIMBOLO("notifications-symbolic", "/usr/lib/tessel/tessel-notifications --popup --popup-edge %borde --popup-offset %desp"),
    "org.kde.plasma.networkmanagement": SIMBOLO("network-wireless-symbolic", "/usr/lib/tessel/tessel-network --popup --popup-edge %borde --popup-offset %desp"),
    "org.kde.plasma.bluetooth": SIMBOLO("bluetooth-active-symbolic", "/usr/lib/tessel/tessel-bluetooth --popup --popup-edge %borde --popup-offset %desp"),
    "KdeControlStation": SIMBOLO("preferences-system-symbolic", "tessel-action settings"),
    "org.kde.plasma.devicenotifier": SIMBOLO("drive-removable-media-symbolic", "tessel-action files"),
    "org.kde.plasma.calculator": SIMBOLO("accessories-calculator-symbolic", "/usr/lib/tessel/tessel-calculator"),
    "org.kde.plasma.showdesktop": SIMBOLO("user-desktop-symbolic", "wlrctl toplevel minimize"),
    "org.kde.plasma.nobara.showdesktop": SIMBOLO("user-desktop-symbolic", "wlrctl toplevel minimize"),
    "org.kde.plasma.minimizeall": SIMBOLO("user-desktop-symbolic", "wlrctl toplevel minimize"),
    # solo si hay programa que los haga
    "org.kde.kdeconnect": SIMBOLO("kdeconnect-tray", "kdeconnect-app", requiere="kdeconnect-app"),
    "org.kde.plasma.colorpicker": SIMBOLO("color-picker", "hyprpicker -a", requiere="hyprpicker"),
    "org.kde.plasma.clipboard": SIMBOLO("edit-paste-symbolic", "cliphist list | wofi -d | cliphist decode | wl-copy", requiere="cliphist"),
}
# lanzadores (org.kde.plasma.icon) de programas de KDE que no están en Tessel → su equivalente
SUSTITUTOS = {"konsole": "tessel-action terminal", "plasma-systemmonitor": "tessel-system-monitor", "ksysguard": "tessel-system-monitor",
              "systemsettings": "tessel-settings", "dolphin": "tessel-action files", "spectacle": "tessel-capture --screenshot",
              "kate": "/usr/lib/tessel/tessel-text-editor", "kwrite": "/usr/lib/tessel/tessel-text-editor", "kcalc": "/usr/lib/tessel/tessel-calculator"}
# PATH con el que corren (el de systemd --user): el del anfitrión puede no tener ~/.local/bin
RUTA_ORDENES = os.pathsep.join([os.path.expanduser("~/.local/bin"), os.environ.get("PATH", "/usr/local/bin:/usr/bin")])


def orden_desktop(ruta):
    """Qué ejecutar para abrir un .desktop del panel de KDE: `gio launch`, salvo si es un enlace (Type=Link, que gio no
    lanza) o si su programa es de KDE y no está instalado (entonces el equivalente de Tessel de SUSTITUTOS)."""
    d = {}
    try:
        dentro = False
        for l in open(ruta, encoding="utf-8", errors="replace"):
            l = l.strip()
            if l.startswith("["):
                if dentro:
                    break
                dentro = l == "[Desktop Entry]"
            elif dentro and "=" in l:
                k, v = l.split("=", 1)
                d.setdefault(k.strip(), v.strip())
    except OSError:
        pass
    if d.get("Type") == "Link":
        url = d.get("URL", "")
        local = url[7:] if url.startswith("file://") else url if url.startswith("/") else ""
        if local and os.access(local, os.X_OK) and not os.path.isdir(local):
            return shlex.quote(local)
        return f"gio open {shlex.quote(url)}" if url else ""
    try:
        partes = [x for x in shlex.split(d.get("Exec", "")) if "=" not in x or x.startswith("/")]
    except ValueError:
        partes = []
    if partes and partes[0] == "env":
        partes = partes[1:]
    prog = os.path.basename(partes[0]) if partes else ""
    if prog in SUSTITUTOS and not shutil.which(partes[0], path=RUTA_ORDENES):
        return SUSTITUTOS[prog]
    return f"gio launch {shlex.quote(ruta)}"


# applets propios que en el panel abren un programa residente
# (%pantalla: la del panel, para que se abran donde se pulsó y no en la que elija el compositor)
RESIDENTES = {"menu": "\"$HOME/.local/bin/menu-escritorio\" --pantalla %pantalla", "juegos": "\"$HOME/.local/bin/menu-escritorio\" --juegos --pantalla %pantalla",
              "tablero": "\"$HOME/.local/bin/tablero-escritorio\" --alternar --pantalla %pantalla"}
PROPORCION = {"nar.menu": 2, "p5.menu": 1.25, "p3.menu": 1.25}


def colores_tema(tema, perfil_dir=""):
    """Color del texto del panel: [Colors:Window] ForegroundNormal del tema de Plasma, si no del kdeglobals del perfil."""
    import configparser
    for ruta in [os.path.join(d, tema, "colors") for d in fondo_panel.TEMAS] + ([os.path.join(perfil_dir, "archivos", "kdeglobals")] if perfil_dir else []):
        if os.path.exists(ruta):
            c = configparser.RawConfigParser(strict=False, interpolation=None); c.optionxform = str
            try:
                c.read(ruta, encoding="utf-8")
                v = c.get("Colors:Window", "ForegroundNormal", fallback="")
                if v:
                    r, g, b = (int(x) for x in v.split(",")[:3])
                    return "#%02x%02x%02x" % (r, g, b)
            except (configparser.Error, ValueError):
                pass
    return "#ffffff"


def icono_widget(plugin):
    try:
        return json.load(open(os.path.join(WIDGETS, plugin, "metadata.json")))["KPlugin"].get("Icon") or "plasma"
    except (OSError, ValueError, KeyError):
        return "plasma"

HORIZONTAL = 2  # PlasmaCore.Types.Horizontal


def mensajes(tipo, ctx, texto):
    if "Ambiguous" in texto or "QQmlPropertyMap" in texto:
        return
    etiqueta = {QtMsgType.QtDebugMsg: "", QtMsgType.QtInfoMsg: ""}.get(tipo, "! ")
    print(f"{etiqueta}{texto}", file=sys.stderr, flush=True)


def por_defecto(plugin):
    """Valores por defecto de contents/config/main.xml, con su tipo."""
    ruta = os.path.join(WIDGETS, plugin, "contents/config/main.xml")
    v = {}
    if not os.path.exists(ruta):
        return v
    for e in ET.parse(ruta).iter():
        if e.tag.endswith("entry"):
            d = next((c.text or "" for c in e if c.tag.endswith("default")), "")
            t = e.get("type")
            v[e.get("name")] = d == "true" if t == "Bool" else int(d or 0) if t == "Int" else d
    return v


def tam_preferido(item, eje):
    """Layout.preferredWidth/Height de la representación; si no hay, su tamaño implícito."""
    if item is None:
        return 0
    v = QQmlProperty(item, "Layout.preferred" + eje, qmlContext(item)).read() or 0
    return v if v > 0 else item.property("implicit" + eje) or 0


def tema_iconos():
    """Fuera de KDE Qt no sabe qué iconos usar: se toma el de GTK."""
    try:
        n = subprocess.run(["gsettings", "get", "org.gnome.desktop.interface", "icon-theme"], capture_output=True, text=True, timeout=2).stdout.strip().strip("'")
    except (OSError, subprocess.SubprocessError):
        n = ""
    return n or "breeze"


def ruta_activa():
    """widgets.json del perfil activo de Tessel, o el de respaldo."""
    try:
        p = open(ACTUAL).read().strip()
    except OSError:
        p = ""
    r = os.path.join(PERFILES, p, "tessel", "widgets.json") if p else ""
    return r if r and os.path.exists(r) else RESPALDO


class Anfitrion(QObject):
    def __init__(self, ruta_fija, solo, motor, plantilla):
        super().__init__()
        self.ruta_fija, self.solo, self.motor, self.plantilla = ruta_fija, solo, motor, plantilla
        self.ruta, self.lista, self.texto = "", [], None
        self.datos, self.paneles = None, []  # datos: el JSON entero si es el formato nuevo (dict)
        self.ventanas, self.mapas = {}, {}
        self._guardar = QTimer(self, singleShot=True, interval=800, timeout=self.guardar)
        self._mirar = QTimer(self, singleShot=True, interval=400, timeout=self._revisar)
        self.vigia = QFileSystemWatcher(self)
        self.vigia.fileChanged.connect(lambda *_: self._mirar.start())
        self.vigia.directoryChanged.connect(lambda *_: self._mirar.start())

    # --- llamado desde QML
    @Slot(QObject, int, int)
    def margenes(self, ls, x, y):
        if ls:
            ls.setProperty("margins", QMargins(x, y, 0, 0))

    @Slot(QObject, int, int, int, int)
    def margenes4(self, ls, i, a, d, b):
        if ls:
            ls.setProperty("margins", QMargins(i, a, d, b))

    @Slot(str, str, str, bool, int, int, bool, bool, result=str)
    def fondoPanel(self, tema, pieza, borde, flotante, ancho, alto, ini, fin):
        r = fondo_panel.pintar(tema, borde, flotante, ancho, alto, ini, fin, pieza) if tema else ""
        return QUrl.fromLocalFile(r).toString() if r else ""

    @Slot(str, str, str, bool, result="QVariantList")
    def margenesPanel(self, tema, pieza, borde, flotante):
        return list(fondo_panel.margenes(tema, borde, flotante, pieza)) if tema else [4, 4, 4, 4]

    @Slot(result=int)
    def bateria(self):
        for b in sorted(glob.glob("/sys/class/power_supply/BAT*")):
            try:
                return int(open(b + "/capacity").read().strip())
            except (OSError, ValueError):
                pass
        return -1

    @Slot(str)
    def lanzar(self, orden):
        """Programa suelto (globos de Tessel, residentes): sin esperar, y fuera del grupo del anfitrión si hay systemd."""
        if orden and not registrar(orden, "lanzar"):
            QProcess.startDetached("sh", ["-c", f"systemd-run --user --collect --quiet -p ExitType=cgroup -- sh -c {shlex.quote(orden)} 2>/dev/null || exec sh -c {shlex.quote(orden)}"])

    @Slot(str)
    def abrirDesktop(self, ruta):
        if ruta.endswith(".desktop"):
            self.lanzar(orden_desktop(ruta))
        elif ruta:
            self.lanzar(shlex.quote(ruta))

    @Slot(str, result=QObject)
    def config(self, wid):
        return self.mapas.get(wid)

    @Slot(str, result=int)
    def formFactor(self, wid):
        w = self._w(wid)
        return HORIZONTAL if w and w.get("barra") else 0

    @Slot(str, int, int)
    def guardarPosicion(self, wid, x, y):
        w = self._w(wid)
        if w is not None:
            w["x"], w["y"] = x, y; self._guardar.start()

    # --- archivo
    def _w(self, wid):
        return next((w for w in self.lista + [a for p in self.paneles for a in p.get("applets", [])] if w.get("id") == wid), None)

    def guardar(self):
        self._guardar.stop()
        os.makedirs(os.path.dirname(self.ruta), exist_ok=True)
        self.texto = json.dumps(self.datos if self.datos is not None else self.lista, ensure_ascii=False, indent=2)
        tmp = self.ruta + ".tmp"
        with open(tmp, "w") as f:
            f.write(self.texto)
        os.replace(tmp, self.ruta)

    def _cambio_config(self, wid, clave, valor):
        w = self._w(wid)
        if w is not None:
            w.setdefault("config", {})[clave] = valor
            self._guardar.start()

    def _vigilar(self):
        if self.vigia.files() + self.vigia.directories():
            self.vigia.removePaths(self.vigia.files() + self.vigia.directories())
        rutas = [ACTUAL, PERFILES] if not self.ruta_fija else []
        rutas += [self.ruta, os.path.dirname(self.ruta)]
        self.vigia.addPaths([r for r in rutas if os.path.exists(r)])

    def _revisar(self):
        """Recarga si cambió el perfil activo o el archivo (y no fue por un guardado propio)."""
        ruta = self.ruta_fija or ruta_activa()
        try:
            texto = open(ruta).read()
        except OSError:
            texto = None
        if ruta != self.ruta or texto != self.texto:
            print(f"recargando ({ruta})", file=sys.stderr, flush=True)
            self.recargar()
        else:
            self._vigilar()

    # --- ventanas
    def cerrar(self):
        if self._guardar.isActive():
            self.guardar()
        for v in self.ventanas.values():
            try:
                v.setProperty("visible", False); v.deleteLater()
            except RuntimeError:  # ya destruida
                pass
        # primero las ventanas (sus widgets leen la configuración al destruirse), después los mapas
        QCoreApplication.sendPostedEvents(None, QEvent.Type.DeferredDelete)
        for m in self.mapas.values():
            m.deleteLater()
        self.ventanas, self.mapas = {}, {}

    reinicio = None  # lo pone main(): recargar en caliente dejaba widgets zombis (cfg=null) y la RAM crecía

    @Slot()
    def recargar(self):
        if self.reinicio and getattr(self, "_cargado", False):
            QTimer.singleShot(0, self.reinicio)
            return
        self._cargado = True
        self.cerrar()
        self.ruta = self.ruta_fija or ruta_activa()
        try:
            self.texto = open(self.ruta).read()
            j = json.loads(self.texto)
            if isinstance(j, dict):
                self.datos, self.lista, self.paneles = j, j.setdefault("widgets", []), j.setdefault("paneles", [])
            else:
                self.datos, self.lista, self.paneles = None, j, []
        except (OSError, ValueError) as e:
            print(f"! {self.ruta}: {e}", file=sys.stderr)
            self.texto, self.lista, self.datos, self.paneles = None, [], None, []
        self._vigilar()
        self.abrir()

    def pantalla(self, nombre):
        # índice = orden de izquierda a derecha (Qt no las da ordenadas: en Wayland van como las anuncia el compositor)
        pantallas = sorted(QGuiApplication.screens(), key=lambda s: (s.geometry().x(), s.geometry().y()))
        if isinstance(nombre, int) or (isinstance(nombre, str) and nombre.isdigit()):
            return pantallas[int(nombre)] if int(nombre) < len(pantallas) else QGuiApplication.primaryScreen()
        return next((s for s in pantallas if s.name() == nombre), QGuiApplication.primaryScreen())

    def _mapa(self, wid, plugin, config):
        mapa = QQmlPropertyMap()
        # Si QML lo recibe sin dueño, su recolector lo borra y el widget se queda con cfg = null
        QQmlEngine.setObjectOwnership(mapa, QQmlEngine.ObjectOwnership.CppOwnership)
        for k, v in {**por_defecto(plugin), **config}.items():
            mapa.insert(k, v)
        mapa.valueChanged.connect(lambda k, v, wid=wid: self._cambio_config(wid, k, v))
        self.mapas[wid] = mapa
        return mapa

    def _applet(self, a, panel):
        """Qué QML carga un applet del panel y con qué propiedades (None = no se muestra)."""
        plugin = a.get("plugin", "")
        e = dict(a)
        if plugin == "org.kde.plasma.panelspacer":
            return e
        sufijo = plugin.rsplit(".", 1)[-1]
        ui = os.path.join(WIDGETS, plugin, "contents/ui")
        if os.path.isdir(ui) and sufijo in RESIDENTES:
            boton = os.path.join(ui, "Boton.qml")
            e.update(url=QUrl.fromLocalFile(os.path.join(PANEL, "Residente.qml")).toString(),
                     props=dict(datos=a, orden=RESIDENTES[sufijo], icono=QUrl.fromLocalFile(os.path.join(ui, "icono.svg")).toString(),
                                boton=QUrl.fromLocalFile(boton).toString() if plugin.startswith("cae.") and os.path.exists(boton) else "",
                                proporcion=PROPORCION.get(plugin, 1)))
            return e
        if os.path.isdir(ui):
            self._mapa(a["id"], plugin, a.get("config", {}))
            e.update(url=QUrl.fromLocalFile(os.path.join(ui, "main.qml")).toString(), propio=True, props=dict(tesselIcono=icono_widget(plugin)))
            return e
        if plugin in PROPIOS_KDE:
            qml, props = PROPIOS_KDE[plugin]
            props = dict(props)
            req = props.pop("requiere", None)
            if req and not shutil.which(req):
                return None
            e.update(url=QUrl.fromLocalFile(os.path.join(PANEL, qml)).toString(), props=dict(props, datos=a))
            return e
        print(f"! panel {panel.get('id')}: {plugin} sin versión para Tessel", file=sys.stderr)
        return None

    def abrir_paneles(self):
        if not self.paneles:
            return
        comp = QQmlComponent(self.motor, QUrl.fromLocalFile(os.path.join(AQUI, "qml/Panel.qml")))
        if comp.isError():
            print("! " + comp.errorString(), file=sys.stderr); return
        tema = (self.datos or {}).get("tema", "")
        perfil_dir = os.path.dirname(os.path.dirname(self.ruta))
        texto = colores_tema(tema, perfil_dir)
        for p in self.paneles:
            pantalla = self.pantalla(p.get("pantalla", 0))
            g = pantalla.geometry()
            datos = dict(p, applets=[x for x in (self._applet(a, p) for a in p.get("applets", [])) if x is not None])
            v = comp.createWithInitialProperties({"datos": datos, "tema": tema, "texto": texto, "pantallaAncho": g.width(), "pantallaAlto": g.height()})
            if v is None:
                print("! " + comp.errorString(), file=sys.stderr); continue
            for w in (v, v.property("ventanaGlobo"), v.property("ventanaAtrapa")):
                w.setScreen(pantalla)
                w.property("ls").setProperty("screen", pantalla)
            v.setProperty("visible", True)
            self.ventanas[f"panel-{p.get('id')}"] = v
            print(f"panel {p.get('id')}: {p.get('borde')} en {pantalla.name()}, {len(datos['applets'])} applets", file=sys.stderr)

    def abrir(self):
        self.abrir_paneles()
        for w in self.lista:
            wid, plugin = w.get("id") or w.get("plugin"), w.get("plugin")
            w.setdefault("id", wid)
            if self.solo and wid not in self.solo:
                continue
            main = os.path.join(WIDGETS, plugin, "contents/ui/main.qml")
            if not os.path.exists(main):
                print(f"! {wid}: no existe {main} (¿falta `widgets.py --destino tessel`?)", file=sys.stderr); continue
            self._mapa(wid, plugin, w.get("config", {}))
            ventana = self.plantilla.createWithInitialProperties({"wid": wid, "px": int(w.get("x", 0)), "py": int(w.get("y", 0))})
            if ventana is None:
                print("! " + self.plantilla.errorString(), file=sys.stderr); return
            pantalla = self.pantalla(w.get("monitor", ""))
            ventana.setScreen(pantalla)
            # layer-shell-qt no mira QWindow.screen(): sin su propia «screen» el compositor elige la salida
            ventana.property("ls").setProperty("screen", pantalla)
            ventana.cargar(QUrl.fromLocalFile(main))
            item = ventana.property("widget")
            if item is None:
                print(f"! {wid}: no cargó", file=sys.stderr); ventana.deleteLater(); continue
            ancho, alto = w.get("ancho"), w.get("alto")
            if not (ancho and alto):
                rep = item.property("representacion")
                ancho = ancho or tam_preferido(rep, "Width") or 300
                alto = alto or tam_preferido(rep, "Height") or 200
            ventana.setProperty("width", int(ancho)); ventana.setProperty("height", int(alto))
            ventana.setProperty("visible", True)
            self.ventanas[wid] = ventana
            print(f"{wid}: {plugin} {int(ancho)}x{int(alto)} en {w.get('x', 0)},{w.get('y', 0)} ({ventana.screen().name()})", file=sys.stderr)


def otra_instancia():
    """Si ya corre un anfitrión, le pide que recargue y devuelve True."""
    s = QLocalSocket()
    s.connectToServer(ENCHUFE)
    if not s.waitForConnected(500):
        return False
    s.write(b"recargar\n"); s.flush(); s.waitForBytesWritten(500); s.disconnectFromServer()
    return True


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--config", default="", help="usar este archivo en vez del del perfil activo")
    ap.add_argument("--solo", default="", help="ids separados por comas")
    ap.add_argument("--ejemplo", action="store_true", help="crea la configuración de respaldo con p5.sistema, p5.corredor y p5.sonido si no existe")
    a = ap.parse_args()
    destino = a.config or RESPALDO
    if a.ejemplo and not os.path.exists(destino):
        os.makedirs(os.path.dirname(destino), exist_ok=True)
        json.dump(EJEMPLO, open(destino, "w"), ensure_ascii=False, indent=2)

    qInstallMessageHandler(mensajes)
    app = QGuiApplication(sys.argv)
    app.setQuitOnLastWindowClosed(False)
    if otra_instancia():
        print("Ya había un anfitrión: le pedí que recargue.", file=sys.stderr)
        return 0
    servidor = QLocalServer()
    QLocalServer.removeServer(ENCHUFE)
    servidor.listen(ENCHUFE)

    if not QIcon.themeName() or QIcon.themeName() == "hicolor":
        QIcon.setThemeName(tema_iconos())
    QIcon.setFallbackThemeName("breeze")
    for s in (signal.SIGTERM, signal.SIGINT):
        signal.signal(s, lambda *_: app.quit())
    latido = QTimer(interval=500, timeout=lambda: None); latido.start()  # deja a Python atender las señales

    # los singletons se registran antes de crear el motor (si no, QML confunde los tipos)
    anf = Anfitrion(os.path.abspath(a.config) if a.config else "", set(filter(None, a.solo.split(","))), None, None)
    proveedores = dict(Anfitrion=anf, Ejecutor=Ejecutor(), Sensores=Sensores(), Volumen=Volumen(), Reproductor=Reproductor(), Espacios=Espacios(), Tiempo=Tiempo())
    for nombre, obj in proveedores.items():
        qmlRegisterSingletonInstance(type(obj), "Anfitrion", 1, 0, nombre, obj)
    # Kicker.RootModel (cae.apps y los menús) con el lector de .desktop del menú residente
    try:
        sys.path.insert(0, os.path.join(AQUI, "..", "menu"))
        from menu import RootModel
        qmlRegisterType(RootModel, "org.kde.plasma.private.kicker", 0, 1, "RootModel")
    except ImportError as e:
        print(f"! sin RootModel del menú: {e}", file=sys.stderr)
    motor = anf.motor = QQmlApplicationEngine()
    motor.addImportPath(os.path.join(AQUI, "qml"))
    motor.addImportPath(LSQ + "/qt6/qml")
    plantilla = anf.plantilla = QQmlComponent(motor, QUrl.fromLocalFile(os.path.join(AQUI, "qml/Ventana.qml")))
    if plantilla.isError():
        sys.exit(plantilla.errorString())

    def conexion():
        c = servidor.nextPendingConnection()
        c.readyRead.connect(lambda c=c: (c.readAll(), anf.recargar()))
        c.disconnected.connect(c.deleteLater)
    servidor.newConnection.connect(conexion)

    def reinicio():
        # se vuelve a ejecutar desde cero: mismo PID, sin restos del perfil anterior
        anf.cerrar()
        QCoreApplication.sendPostedEvents(None, QEvent.Type.DeferredDelete)
        for obj in proveedores.values():
            for proc in obj.findChildren(QProcess):
                proc.kill(); proc.waitForFinished(500)
        servidor.close()
        sys.stdout.flush(); sys.stderr.flush()
        os.execv(sys.executable, [sys.executable, os.path.abspath(__file__)] + sys.argv[1:])
    anf.reinicio = reinicio

    anf.recargar()
    r = app.exec()
    anf.cerrar()
    # destruye ya las ventanas, mientras los proveedores (Sensores…) siguen vivos para su Component.onDestruction
    QCoreApplication.sendPostedEvents(None, QEvent.Type.DeferredDelete)
    return r


if __name__ == "__main__":
    sys.exit(main())
