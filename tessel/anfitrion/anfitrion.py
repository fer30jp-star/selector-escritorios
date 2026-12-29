#!/usr/bin/env python3
"""Anfitrión de widgets para Tessel: muestra los widgets QML del Selector sin Plasma.

Lee el widgets.json del perfil activo (~/.local/share/escritorios/<actual-tessel>/tessel/widgets.json;
si no hay, ~/.config/escritorios-tessel/widgets.json), una lista de
  {"id", "plugin", "monitor", "x", "y", "ancho", "alto", "barra", "config": {...}}
y abre cada widget (generado con `widgets.py --destino tessel` en tessel/widgets/<plugin>)
en su propia ventana layer-shell, en la capa Bottom. Alt + arrastrar mueve y guarda x/y;
los cambios de Plasmoid.configuration se guardan en "config". "barra": true lo dibuja como en el panel.
Recarga sola cuando cambia el perfil activo o su widgets.json. Solo corre una instancia:
volver a lanzarlo hace que la que ya corre recargue.

  anfitrion.py [--config RUTA] [--solo ID,ID] [--ejemplo]
"""
import argparse, json, os, signal, subprocess, sys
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

from PySide6.QtCore import QFileSystemWatcher, QObject, QMargins, QTimer, QUrl, Slot, qInstallMessageHandler, QtMsgType
from PySide6.QtGui import QGuiApplication, QIcon
from PySide6.QtNetwork import QLocalServer, QLocalSocket
from PySide6.QtQuick import QQuickItem  # noqa: F401 (registra el conversor de QQuickItem*)
from PySide6.QtQml import qmlContext, QQmlApplicationEngine, QQmlComponent, QQmlProperty, QQmlPropertyMap, qmlRegisterSingletonInstance
from proveedores import Ejecutor, Espacios, Reproductor, Sensores, Volumen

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
        return next((w for w in self.lista if w.get("id") == wid), None)

    def guardar(self):
        self._guardar.stop()
        os.makedirs(os.path.dirname(self.ruta), exist_ok=True)
        self.texto = json.dumps(self.lista, ensure_ascii=False, indent=2)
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
            v.setProperty("visible", False); v.deleteLater()
        for m in self.mapas.values():
            m.deleteLater()
        self.ventanas, self.mapas = {}, {}

    @Slot()
    def recargar(self):
        self.cerrar()
        self.ruta = self.ruta_fija or ruta_activa()
        try:
            self.texto = open(self.ruta).read()
            self.lista = json.loads(self.texto)
        except (OSError, ValueError) as e:
            print(f"! {self.ruta}: {e}", file=sys.stderr)
            self.texto, self.lista = None, []
        self._vigilar()
        self.abrir()

    def pantalla(self, nombre):
        pantallas = QGuiApplication.screens()
        if isinstance(nombre, int) or (isinstance(nombre, str) and nombre.isdigit()):
            return pantallas[int(nombre)] if int(nombre) < len(pantallas) else QGuiApplication.primaryScreen()
        return next((s for s in pantallas if s.name() == nombre), QGuiApplication.primaryScreen())

    def abrir(self):
        for w in self.lista:
            wid, plugin = w.get("id") or w.get("plugin"), w.get("plugin")
            w.setdefault("id", wid)
            if self.solo and wid not in self.solo:
                continue
            main = os.path.join(WIDGETS, plugin, "contents/ui/main.qml")
            if not os.path.exists(main):
                print(f"! {wid}: no existe {main} (¿falta `widgets.py --destino tessel`?)", file=sys.stderr); continue
            mapa = QQmlPropertyMap()
            for k, v in {**por_defecto(plugin), **w.get("config", {})}.items():
                mapa.insert(k, v)
            mapa.valueChanged.connect(lambda k, v, wid=wid: self._cambio_config(wid, k, v))
            self.mapas[wid] = mapa
            ventana = self.plantilla.createWithInitialProperties({"wid": wid, "px": int(w.get("x", 0)), "py": int(w.get("y", 0))})
            if ventana is None:
                print("! " + self.plantilla.errorString(), file=sys.stderr); return
            ventana.setScreen(self.pantalla(w.get("monitor", "")))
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
    proveedores = dict(Anfitrion=anf, Ejecutor=Ejecutor(), Sensores=Sensores(), Volumen=Volumen(), Reproductor=Reproductor(), Espacios=Espacios())
    for nombre, obj in proveedores.items():
        qmlRegisterSingletonInstance(type(obj), "Anfitrion", 1, 0, nombre, obj)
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

    anf.recargar()
    r = app.exec()
    anf.cerrar()
    return r


if __name__ == "__main__":
    sys.exit(main())
