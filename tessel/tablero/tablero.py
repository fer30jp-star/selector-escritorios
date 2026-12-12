#!/usr/bin/env python3
"""Tablero y marco de Caelestia en Tessel, sin Plasma.

`tablero-escritorio` lo deja residente (marco en cada pantalla y franja arriba que despliega el tablero);
`tablero-escritorio --alternar [--pantalla NOMBRE]` lo abre o lo cierra (arranca el residente si hace falta), en la
pantalla NOMBRE si se da (la del panel donde se pulsó).
Solo vive con el perfil caelestia o caelestia-oscuro: con otro no arranca, y si se cambia de perfil, termina.
"""
import ctypes, glob, json, os, sys
from PySide6.QtCore import QObject, Property, Signal, Slot, QTimer, QFileSystemWatcher, QMetaObject, Q_ARG, qInstallMessageHandler
from PySide6.QtGui import QGuiApplication, QIcon, QScreen
from PySide6.QtNetwork import QLocalServer, QLocalSocket
from PySide6.QtQml import QQmlApplicationEngine, QQmlEngine, qmlRegisterSingletonInstance

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(AQUI, "..", "menu"))
sys.path.insert(0, os.path.join(AQUI, "..", "anfitrion"))
from menu import argumento, estetica, ESCRITORIOS, LAYERSHELL  # noqa: E402
from proveedores import Ejecutor, Sensores, Volumen, Reproductor  # noqa: E402

SOCKET = f"tablero-escritorio-{os.getuid()}"
DOCK = os.path.join(os.environ.get("XDG_CONFIG_HOME") or os.path.expanduser("~/.config"), "tessel/dock/config.json")


def es_caelestia(est):
    return est.startswith("caelestia")


def borde_dock():
    try:
        return json.load(open(DOCK)).get("edge", "bottom")
    except (OSError, ValueError):
        return "bottom"


class Estado(QObject):
    """Lo que el QML necesita saber del escritorio: claro u oscuro y dónde está el dock."""
    cambiado = Signal()

    def __init__(self):
        super().__init__()
        self._oscuro, self._borde = False, "bottom"
        self.leer()

    def leer(self):
        o, b = estetica().endswith("oscuro"), borde_dock()
        if (o, b) != (self._oscuro, self._borde):
            self._oscuro, self._borde = o, b
            self.cambiado.emit()

    @Slot(int, result=QScreen)
    def pantalla(self, i):
        """QScreen n.º i de Qt.application.screens (en QML son QQuickScreenInfo, y layer-shell quiere un QScreen)."""
        p = QGuiApplication.screens()
        if not 0 <= i < len(p):
            return None
        QQmlEngine.setObjectOwnership(p[i], QQmlEngine.CppOwnership)  # si no, el recolector de JS borraría el QScreen
        return p[i]

    oscuro = Property(bool, lambda s: s._oscuro, notify=cambiado)
    bordeDock = Property(str, lambda s: s._borde, notify=cambiado)


def alternar(raiz, pantalla=""):
    """Abre o cierra el tablero; con nombre de pantalla, en esa (si no, en la última)."""
    i = next((n for n, s in enumerate(QGuiApplication.screens()) if s.name() == pantalla), -1) if pantalla else -1
    if i < 0:
        QMetaObject.invokeMethod(raiz, "alternar")
    else:
        QMetaObject.invokeMethod(raiz, "alternarEn", Q_ARG("QVariant", i))


def mensajes(tipo, ctx, msg):
    print(f"qml: {msg}", file=sys.stderr, flush=True)


def main():
    orden = "alternar" if "--alternar" in sys.argv else ""
    pantalla = argumento("--pantalla")
    s = QLocalSocket()
    s.connectToServer(SOCKET)
    if s.waitForConnected(300):
        if orden:
            s.write(f"{orden} {pantalla}".strip().encode()); s.flush(); s.waitForBytesWritten(300)
        s.disconnectFromServer()
        return 0
    if not es_caelestia(estetica()):
        print("tablero-escritorio: el perfil activo no es Caelestia; no se muestra nada", file=sys.stderr)
        return 0

    for lib in glob.glob(os.path.join(LAYERSHELL, "libLayerShellQtInterface.so*")):
        ctypes.CDLL(lib, mode=ctypes.RTLD_GLOBAL); break
    os.environ["QT_PLUGIN_PATH"] = os.path.join(LAYERSHELL, "qt6", "plugins") + ":/usr/lib64/qt6/plugins"
    qInstallMessageHandler(mensajes)
    app = QGuiApplication(sys.argv)
    app.setQuitOnLastWindowClosed(False)
    app.setApplicationName("tablero-escritorio")
    if QIcon.themeName() in ("", "hicolor"):
        import subprocess
        tema = subprocess.run(["gsettings", "get", "org.gnome.desktop.interface", "icon-theme"],
                              capture_output=True, text=True).stdout.strip().strip("'")
        if tema:
            QIcon.setThemeName(tema)

    # mismos proveedores que el anfitrión de widgets (módulo Anfitrion), más el Estado propio
    prov = dict(Ejecutor=Ejecutor(), Sensores=Sensores(), Volumen=Volumen(), Reproductor=Reproductor())
    for nombre, obj in prov.items():
        qmlRegisterSingletonInstance(type(obj), "Anfitrion", 1, 0, nombre, obj)
    estado = Estado()
    qmlRegisterSingletonInstance(Estado, "TableroPy", 1, 0, "Estado", estado)

    motor = QQmlApplicationEngine()
    motor.addImportPath(os.path.join(LAYERSHELL, "qt6", "qml"))
    motor.addImportPath(os.path.join(AQUI, "..", "anfitrion", "qml"))  # TesselShim (Mpris2Model…)
    motor.load(os.path.join(AQUI, "qml", "Escena.qml"))
    if not motor.rootObjects():
        return 1
    raiz = motor.rootObjects()[0]

    # cambio de perfil: fuera de Caelestia se termina; entre claro y oscuro se repinta
    vigia = QFileSystemWatcher([ESCRITORIOS, os.path.dirname(DOCK)])
    def revisar(*_):
        if not es_caelestia(estetica()):
            app.quit()
        else:
            estado.leer()
    vigia.directoryChanged.connect(revisar)

    servidor = QLocalServer()
    QLocalServer.removeServer(SOCKET)
    servidor.listen(SOCKET)
    def entrante():
        c = servidor.nextPendingConnection()
        def leer():
            que, _, donde = bytes(c.readAll()).decode().strip().partition(" ")
            if que == "alternar":
                alternar(raiz, donde)
        c.readyRead.connect(leer)
        c.disconnected.connect(c.deleteLater)
    servidor.newConnection.connect(entrante)

    if orden:
        QTimer.singleShot(400, lambda: alternar(raiz, pantalla))
    return app.exec()


if __name__ == "__main__":
    sys.exit(main())
