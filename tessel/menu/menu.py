#!/usr/bin/env python3
"""Menú a pantalla completa y pantalla de juegos del Selector de escritorios, sin Plasma.

Un solo proceso residente: la primera llamada lo arranca y las siguientes le piden, por un
socket local, que muestre u oculte el menú (`menu`) o los juegos (`juegos`), en la pantalla
`--pantalla NOMBRE` si se da (la del panel donde se pulsó). Las pantallas
son los QML de los plasmoides, adaptados por generar.py en qml/<prefijo>/.
"""
import os, sys, unicodedata
from PySide6.QtCore import (QAbstractListModel, QModelIndex, QObject, Qt, Property, Signal, Slot,
                            QProcess, QUrl, QTimer, QMetaObject, QFileSystemWatcher, qInstallMessageHandler)
from PySide6.QtGui import QGuiApplication, QIcon
from PySide6.QtNetwork import QLocalServer, QLocalSocket
from PySide6.QtQml import QQmlEngine, QQmlComponent, qmlRegisterType, qmlRegisterSingletonInstance

AQUI = os.path.dirname(os.path.abspath(__file__))
LAYERSHELL = os.path.expanduser("~/.local/opt/layer-shell-qt/usr/lib64")
sys.path.insert(0, os.path.join(AQUI, "..", "anfitrion"))
from proveedores import Ejecutor, registrar  # noqa: E402  (compartido con el anfitrión de widgets)

SOCKET = f"menu-escritorio-{os.getuid()}"
ESCRITORIOS = os.environ.get("ESCRITORIOS_DIR") or os.path.expanduser("~/.local/share/escritorios")
# el de Tessel (lo escribe tessel/aplicar.py) manda; «actual» es el que dejó KDE
ACTUALES = [os.path.join(ESCRITORIOS, "actual-tessel"), os.path.join(ESCRITORIOS, "actual")]
# estética → carpeta generada; «original» no tiene menú propio: usa el de Tessel
PREFIJO = {"persona5": "p5", "naruto": "nar", "persona3": "p3", "caelestia": "cae", "original": "esc", "tessel-original": "esc"}
MENU_ORIGINAL = "/usr/bin/tessel-dock --menu-hotkey"


# ---------------------------------------------------------------- aplicaciones (.desktop)

CATEGORIAS = [  # categoría principal de freedesktop → nombre que muestra el menú
    ("Network", "Internet"), ("Game", "Juegos"), ("AudioVideo", "Multimedia"), ("Graphics", "Gráficos"),
    ("Office", "Oficina"), ("Development", "Desarrollo"), ("Education", "Educación"), ("Science", "Ciencia"),
    ("Settings", "Ajustes"), ("System", "Sistema"), ("Utility", "Utilidades"),
]


def _dirs_apps():
    casa = os.environ.get("XDG_DATA_HOME") or os.path.expanduser("~/.local/share")
    resto = (os.environ.get("XDG_DATA_DIRS") or "/usr/local/share:/usr/share").split(":")
    vistos = []
    for d in [casa] + resto:
        d = os.path.join(d, "applications")
        if d not in vistos and os.path.isdir(d):
            vistos.append(d)
    return vistos


def _leer_desktop(ruta):
    """Devuelve las claves de [Desktop Entry] (sin interpretar)."""
    datos, dentro = {}, False
    try:
        with open(ruta, encoding="utf-8", errors="replace") as f:
            for linea in f:
                linea = linea.strip()
                if linea.startswith("["):
                    if dentro:
                        break
                    dentro = linea == "[Desktop Entry]"
                elif dentro and "=" in linea and not linea.startswith("#"):
                    k, v = linea.split("=", 1)
                    datos.setdefault(k.strip(), v.strip())
    except OSError:
        pass
    return datos


def _localizado(d, clave):
    idioma = (os.environ.get("LC_MESSAGES") or os.environ.get("LANG") or "").split(".")[0]
    for k in (f"{clave}[{idioma}]", f"{clave}[{idioma.split('_')[0]}]", clave):
        if d.get(k):
            return d[k]
    return ""


def _clave_orden(s):
    return unicodedata.normalize("NFD", s.casefold()).encode("ascii", "ignore")


def leer_aplicaciones():
    escritorios = set(filter(None, os.environ.get("XDG_CURRENT_DESKTOP", "").split(":")))
    apps, ids = [], set()
    for base in _dirs_apps():
        for raiz, _sub, archivos in os.walk(base):
            for a in archivos:
                if not a.endswith(".desktop"):
                    continue
                ruta = os.path.join(raiz, a)
                did = os.path.relpath(ruta, base).replace("/", "-")
                if did in ids:  # el primero (el del usuario) manda, aunque esté oculto
                    continue
                ids.add(did)
                d = _leer_desktop(ruta)
                if d.get("Type") != "Application" or d.get("NoDisplay") == "true" or d.get("Hidden") == "true":
                    continue
                solo = set(filter(None, d.get("OnlyShowIn", "").split(";")))
                no = set(filter(None, d.get("NotShowIn", "").split(";")))
                if (solo and not solo & escritorios) or no & escritorios:
                    continue
                nombre = _localizado(d, "Name")
                if not nombre:
                    continue
                icono = d.get("Icon", "")
                if icono.startswith("/"):
                    icono = QUrl.fromLocalFile(icono).toString()
                apps.append({"nombre": nombre, "icono": icono or "application-x-executable",
                             "categorias": set(filter(None, d.get("Categories", "").split(";"))),
                             "ruta": ruta, "generico": _localizado(d, "GenericName")})
    apps.sort(key=lambda x: _clave_orden(x["nombre"]))
    return apps


def lanzar_desktop(ruta):
    # fuera del grupo del menú, como hacía `lanzar` en los plasmoides
    if registrar(f"gio launch {ruta}", "lanzar"):
        return True
    return QProcess.startDetached("systemd-run", ["--user", "--collect", "--quiet", "-p", "ExitType=cgroup", "--", "gio", "launch", ruta])[0]


class ListaApps(QAbstractListModel):
    """Sustituye al modelo de una fila de Kicker: roles display y decoration, y trigger()."""

    def __init__(self, apps=None, parent=None):
        super().__init__(parent)
        self._apps = apps or []

    def roleNames(self):
        return {Qt.DisplayRole: b"display", Qt.DecorationRole: b"decoration", Qt.UserRole + 1: b"description"}

    def rowCount(self, parent=QModelIndex()):
        return 0 if parent.isValid() else len(self._apps)

    def data(self, index, role=Qt.DisplayRole):
        if not index.isValid() or not 0 <= index.row() < len(self._apps):
            return None
        a = self._apps[index.row()]
        return {Qt.DisplayRole: a["nombre"], Qt.DecorationRole: a["icono"], Qt.UserRole + 1: a["generico"]}.get(role)

    def poner(self, apps):
        self.beginResetModel(); self._apps = apps; self.endResetModel()

    @Property(int, constant=False)
    def count(self):
        return len(self._apps)

    @Slot(int, str, "QVariant", result=bool)
    def trigger(self, fila, _accion="", _arg=None):
        if 0 <= fila < len(self._apps):
            return lanzar_desktop(self._apps[fila]["ruta"])
        return False


class RootModel(QAbstractListModel):
    """Sustituye a Kicker.RootModel: fila 0 «Todas las aplicaciones», luego una por categoría."""
    countChanged = Signal()

    def __init__(self, parent=None):
        super().__init__(parent)
        self._filas = []  # [(nombre, ListaApps)]
        self._extra = {}

    def roleNames(self):
        return {Qt.DisplayRole: b"display", Qt.DecorationRole: b"decoration"}

    def rowCount(self, parent=QModelIndex()):
        return 0 if parent.isValid() else len(self._filas)

    def data(self, index, role=Qt.DisplayRole):
        if not index.isValid() or not 0 <= index.row() < len(self._filas):
            return None
        if role == Qt.DisplayRole:
            return self._filas[index.row()][0]
        return None

    def _get_count(self):
        return len(self._filas)
    count = Property(int, _get_count, notify=countChanged)

    @Slot()
    def refresh(self):
        apps = leer_aplicaciones()
        filas = [("Todas las aplicaciones", ListaApps(apps, self))]
        for cat, nombre in CATEGORIAS:
            sel = [a for a in apps if cat in a["categorias"]]
            if sel:
                filas.append((nombre, ListaApps(sel, self)))
        self.beginResetModel(); self._filas = filas; self.endResetModel()
        self.countChanged.emit()

    @Slot(int, result=QObject)
    def modelForRow(self, fila):
        return self._filas[fila][1] if 0 <= fila < len(self._filas) else None

    # Propiedades de Kicker que los QML asignan; aquí no cambian nada
    def _g(nombre):
        return lambda self: self._extra.get(nombre)

    def _s(nombre):
        def s(self, v):
            self._extra[nombre] = v
        return s
    for _n in ("autoPopulate", "flat", "sorted", "showSeparators", "showAllApps", "showAllAppsCategorized",
               "showTopLevelItems", "showRecentApps", "showRecentDocs", "showFavoritesPlaceholder"):
        locals()[_n] = Property(bool, _g(_n), _s(_n))
    appletInterface = Property(QObject, _g("appletInterface"), _s("appletInterface"))
    del _n, _g, _s


class Destino(QObject):
    """Pantalla en la que se abre el menú o los juegos: la del panel donde se pulsó (--pantalla NOMBRE).
    Sin nombre (atajo de teclado) queda en None y la elige el compositor."""
    cambiado = Signal()

    def __init__(self):
        super().__init__()
        self._p = None

    def poner(self, nombre):
        p = next((s for s in QGuiApplication.screens() if s.name() == nombre), None) if nombre else None
        if p is not None:
            QQmlEngine.setObjectOwnership(p, QQmlEngine.CppOwnership)  # que el recolector de JS no borre el QScreen
        if p is not self._p:
            self._p = p
            self.cambiado.emit()

    pantalla = Property(QObject, lambda s: s._p, notify=cambiado)  # un QScreen (PySide no acepta QScreen* como tipo)


def argumento(nombre):
    """Valor de `--nombre VALOR` en la línea de órdenes ("" si no está)."""
    a = sys.argv
    return a[a.index(nombre) + 1] if nombre in a and a.index(nombre) + 1 < len(a) else ""


class Plasmoid(QObject):
    """Lo único que los QML leen de Plasmoid: la configuración (vacía = todo activado)."""

    def _cfg(self):
        return {}
    configuration = Property("QVariantMap", _cfg, constant=True)


# ---------------------------------------------------------------- aplicación residente

def estetica():
    for ruta in ACTUALES:
        try:
            return open(ruta).read().strip() or "original"
        except OSError:
            pass
    return "original"


def prefijo(est):
    for k, p in PREFIJO.items():
        if est == k or est.startswith(k):  # p. ej. caelestia-oscuro
            return p
    return "esc"


class Menu(QObject):
    def __init__(self, app, destino=None):
        super().__init__()
        self.app, self.destino = app, destino
        # un solo motor: los singletons con instancia (Ejecutor, Plasmoid) no se pueden compartir entre motores
        self.motor = QQmlEngine()
        self.motor.addImportPath(os.path.join(LAYERSHELL, "qt6", "qml"))
        self.raices = {}  # prefijo → objeto raíz
        self.pfx = prefijo(estetica())
        # al cambiar de escritorio se descarta la estética anterior (y se cierra si estaba abierta)
        self.vigia = QFileSystemWatcher([ESCRITORIOS])
        self.vigia.directoryChanged.connect(self.revisar)

    def revisar(self, *_):
        nuevo = prefijo(estetica())
        if nuevo == self.pfx:
            return
        self.pfx = nuevo
        for pfx in [k for k in self.raices if k != nuevo]:
            for w in self.app.topLevelWindows():
                w.hide() if w.isVisible() else None
            self.raices.pop(pfx).deleteLater()
        self.motor.trimComponentCache()
        if nuevo != "esc":
            QTimer.singleShot(0, lambda: self.raiz(nuevo))  # precarga: el siguiente atajo abre al instante

    def raiz(self, pfx):
        if pfx not in self.raices:
            c = QQmlComponent(self.motor, QUrl.fromLocalFile(os.path.join(AQUI, "qml", pfx, "main.qml")))
            r = c.create()
            if r is None:
                print(f"menu-escritorio: no se pudo cargar qml/{pfx}/main.qml: {c.errorString()}", file=sys.stderr)
                return None
            r._componente = c  # que no se libere antes que su objeto
            self.raices[pfx] = r
            print(f"menu-escritorio: estética {pfx} cargada", file=sys.stderr, flush=True)
        return self.raices[pfx]

    def orden(self, que, pantalla=""):
        if self.destino is not None:
            self.destino.poner(pantalla)
        est = estetica()
        if que == "menu" and prefijo(est) == "esc":
            if not registrar(MENU_ORIGINAL, "lanzar"):
                QProcess.startDetached("sh", ["-c", MENU_ORIGINAL])
            return
        r = self.raiz(prefijo(est))
        if r is None:
            return
        metodo = "juegos" if que == "juegos" and r.metaObject().indexOfMethod("juegos()") >= 0 else "toggle"
        QMetaObject.invokeMethod(r, metodo)


def _mensajes(tipo, ctx, msg):
    print(f"qml: {msg}", file=sys.stderr, flush=True)


def main():
    que = "juegos" if "--juegos" in sys.argv else "menu"
    pantalla = argumento("--pantalla")
    # ¿ya hay uno residente? Se lo pedimos a él.
    s = QLocalSocket()
    s.connectToServer(SOCKET)
    residente = "--residente" in sys.argv  # arrancar sin mostrar nada (para el inicio de sesión)
    if s.waitForConnected(300):
        if not residente:
            s.write(f"{que} {pantalla}".strip().encode()); s.flush(); s.waitForBytesWritten(300)
        s.disconnectFromServer()
        return 0

    # el plugin de layer-shell necesita su biblioteca; se carga por ruta porque no está en el sistema
    import ctypes, glob
    for lib in glob.glob(os.path.join(LAYERSHELL, "libLayerShellQtInterface.so*")):
        ctypes.CDLL(lib, mode=ctypes.RTLD_GLOBAL); break
    os.environ["QT_PLUGIN_PATH"] = os.path.join(LAYERSHELL, "qt6", "plugins") + ":/usr/lib64/qt6/plugins"
    qInstallMessageHandler(_mensajes)
    app = QGuiApplication(sys.argv)
    app.setQuitOnLastWindowClosed(False)
    app.setApplicationName("menu-escritorio")
    if QIcon.themeName() in ("", "hicolor"):
        p = QProcess(); p.start("gsettings", ["get", "org.gnome.desktop.interface", "icon-theme"]); p.waitForFinished(1000)
        tema = bytes(p.readAllStandardOutput()).decode().strip().strip("'")
        if tema:
            QIcon.setThemeName(tema)

    ejecutor = Ejecutor()
    qmlRegisterSingletonInstance(Ejecutor, "Anfitrion", 1, 0, "Ejecutor", ejecutor)
    qmlRegisterType(RootModel, "EscritorioPy", 1, 0, "RootModel")
    plasmoid = Plasmoid()
    qmlRegisterSingletonInstance(Plasmoid, "EscritorioPy", 1, 0, "Plasmoid", plasmoid)
    destino = Destino()
    qmlRegisterSingletonInstance(Destino, "EscritorioPy", 1, 0, "Destino", destino)

    menu = Menu(app, destino)
    servidor = QLocalServer()
    QLocalServer.removeServer(SOCKET)
    servidor.listen(SOCKET)

    def entrante():
        c = servidor.nextPendingConnection()
        def leer():
            datos = bytes(c.readAll()).decode().strip()
            if datos:
                que_, _, pantalla_ = datos.partition(" ")
                menu.orden(que_, pantalla_)
        c.readyRead.connect(leer)
        c.disconnected.connect(c.deleteLater)
    servidor.newConnection.connect(entrante)

    if residente:
        QTimer.singleShot(0, lambda: menu.raiz(menu.pfx) if menu.pfx != "esc" else None)  # precarga
    else:
        QTimer.singleShot(0, lambda: menu.orden(que, pantalla))
    return app.exec()


if __name__ == "__main__":
    sys.exit(main())
