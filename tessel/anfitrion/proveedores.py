"""Lo que en Plasma daban ksysguard, plasma5support y plasma-pa, hecho con /proc, /sys, QProcess y wpctl.

Se registran como singletons QML del módulo `Anfitrion` (Ejecutor, Sensores, Volumen).
Cada pieza es un objeto pequeño y sin estado compartido, para pasarlo a Rust (cxx-qt) uno a uno.
"""
import glob, os, re, time
from PySide6.QtCore import QObject, QProcess, QTimer, Property, Signal, Slot


def _leer(ruta, por_defecto=""):
    try:
        with open(ruta) as f:
            return f.read().strip()
    except OSError:
        return por_defecto


class Ejecutor(QObject):
    """Sustituye al motor `executable` de plasma5support: ejecuta con `sh -c` y avisa con la salida."""
    terminado = Signal(str, str, int)  # orden, stdout, código de salida

    def __init__(self):
        super().__init__()
        self._vivos = {}

    @Slot(str)
    def ejecutar(self, orden):
        if orden in self._vivos:
            return
        p = QProcess(self)
        p.setProgram("sh"); p.setArguments(["-c", orden])
        p.finished.connect(lambda codigo, _estado, p=p, o=orden: self._fin(o, p, codigo))
        p.errorOccurred.connect(lambda _e, p=p, o=orden: self._fin(o, p, 127) if p.state() == QProcess.NotRunning else None)
        self._vivos[orden] = p
        p.start()

    def _fin(self, orden, p, codigo):
        if self._vivos.pop(orden, None) is None:
            return
        salida = bytes(p.readAllStandardOutput()).decode("utf-8", "replace")
        p.deleteLater()
        self.terminado.emit(orden, salida, codigo)


def _tasa(bps):
    for u in ("B/s", "KiB/s", "MiB/s", "GiB/s"):
        if bps < 1024 or u == "GiB/s":
            return f"{bps:.0f} {u}" if u == "B/s" else f"{bps:.1f} {u}"
        bps /= 1024


class Sensores(QObject):
    """Sustituye a org.kde.ksysguard.sensors: lee el equipo solo mientras algún widget lo pide."""
    cambiado = Signal()

    def __init__(self):
        super().__init__()
        self._t = QTimer(self); self._t.timeout.connect(self._medir)
        self._subs, self._sig = {}, 0
        self._v = dict(cpu=0.0, gpu=0.0, ram=0.0, vram=0.0, disco=0.0, temp=0.0, tempGpu=0.0, bajada="0 B/s", subida="0 B/s")
        self._cpu_prev = self._red_prev = None
        tarjetas = [os.path.dirname(p) for p in glob.glob("/sys/class/drm/card*/device/gpu_busy_percent")]
        self._gpu = tarjetas[0] if tarjetas else None
        self._hw = {_leer(h + "/name"): h for h in glob.glob("/sys/class/hwmon/hwmon*")}

    @Slot(int, result=int)
    def suscribir(self, ms):
        self._sig += 1; self._subs[self._sig] = max(250, ms); self._ritmo(); self._medir()
        return self._sig

    @Slot(int)
    def anular(self, ficha):
        self._subs.pop(ficha, None); self._ritmo()

    def _ritmo(self):
        if self._subs:
            self._t.start(min(self._subs.values()))
        else:
            self._t.stop()

    def _medir(self):
        v = self._v
        c = [int(x) for x in _leer("/proc/stat").split("\n", 1)[0].split()[1:]]
        if c:
            ocioso, total = c[3] + c[4], sum(c[:8])
            if self._cpu_prev and total > self._cpu_prev[1]:
                v["cpu"] = 100 * (1 - (ocioso - self._cpu_prev[0]) / (total - self._cpu_prev[1]))
            self._cpu_prev = (ocioso, total)
        mem = dict(re.findall(r"(\w+):\s+(\d+)", _leer("/proc/meminfo")))
        if "MemTotal" in mem:
            v["ram"] = 100 * (1 - int(mem["MemAvailable"]) / int(mem["MemTotal"]))
        if self._gpu:
            v["gpu"] = float(_leer(self._gpu + "/gpu_busy_percent", "0") or 0)
            tot = int(_leer(self._gpu + "/mem_info_vram_total", "0") or 0)
            v["vram"] = 100 * int(_leer(self._gpu + "/mem_info_vram_used", "0") or 0) / tot if tot else 0
        for nombre, clave in (("k10temp", "temp"), ("coretemp", "temp"), ("amdgpu", "tempGpu")):
            if nombre in self._hw:
                v[clave] = int(_leer(self._hw[nombre] + "/temp1_input", "0") or 0) / 1000
        st = os.statvfs("/")
        v["disco"] = 100 * (1 - st.f_bavail / st.f_blocks) if st.f_blocks else 0
        rx = tx = 0
        for linea in _leer("/proc/net/dev").splitlines()[2:]:
            nombre, datos = linea.split(":", 1)
            if nombre.strip() != "lo":
                d = datos.split(); rx += int(d[0]); tx += int(d[8])
        ahora = time.monotonic()
        if self._red_prev:
            dt = max(1e-3, ahora - self._red_prev[2])
            v["bajada"], v["subida"] = _tasa((rx - self._red_prev[0]) / dt), _tasa((tx - self._red_prev[1]) / dt)
        self._red_prev = (rx, tx, ahora)
        self.cambiado.emit()

    _p = lambda clave, tipo=float, n=cambiado: Property(tipo, lambda s: s._v[clave], notify=n)
    cpu, gpu, ram, vram, disco, temp, tempGpu = _p("cpu"), _p("gpu"), _p("ram"), _p("vram"), _p("disco"), _p("temp"), _p("tempGpu")
    bajada, subida = _p("bajada", str), _p("subida", str)


class Volumen(QObject):
    """Sustituye a PreferredDevice.sink de plasma-pa: volumen 0..65536 y silencio, con wpctl."""
    cambiado = Signal()
    SALIDA = "@DEFAULT_AUDIO_SINK@"

    def __init__(self):
        super().__init__()
        self._vol, self._mudo, self._activo = 0, False, False
        self._t = QTimer(self); self._t.setInterval(1000); self._t.timeout.connect(self._leer)
        self._p = None

    @Slot()
    def activar(self):
        if not self._activo:
            self._activo = True; self._t.start(); self._leer()

    def _leer(self):
        if self._p:
            return
        self._p = QProcess(self)
        self._p.finished.connect(self._leido)
        self._p.start("wpctl", ["get-volume", self.SALIDA])

    def _leido(self):
        texto = bytes(self._p.readAllStandardOutput()).decode(); self._p.deleteLater(); self._p = None
        m = re.search(r"Volume:\s*([\d.]+)", texto)
        if m:
            vol, mudo = round(float(m[1]) * 65536), "MUTED" in texto
            if (vol, mudo) != (self._vol, self._mudo):
                self._vol, self._mudo = vol, mudo; self.cambiado.emit()

    def _poner_vol(self, v):
        v = max(0, min(65536, int(v)))
        if v != self._vol:
            self._vol = v; self.cambiado.emit()
            QProcess.startDetached("wpctl", ["set-volume", self.SALIDA, f"{v / 65536:.3f}"])

    def _poner_mudo(self, m):
        if bool(m) != self._mudo:
            self._mudo = bool(m); self.cambiado.emit()
            QProcess.startDetached("wpctl", ["set-mute", self.SALIDA, "1" if m else "0"])

    volume = Property(int, lambda s: s._vol, _poner_vol, notify=cambiado)
    muted = Property(bool, lambda s: s._mudo, _poner_mudo, notify=cambiado)


class Reproductor(QObject):
    """Sustituye a Mpris2Model.currentPlayer de Plasma, con `playerctl --follow`.
    (PySide6 no desempaqueta bien los a{sv} de MPRIS con QtDBus; en Rust irá con zbus.)"""
    cambiado = Signal()
    ESTADOS = {"Stopped": 1, "Playing": 2, "Paused": 3}  # mismo orden que TesselShim/PlaybackStatus.qml
    FORMATO = "{{playerName}}\t{{status}}\t{{xesam:title}}\t{{xesam:artist}}\t{{mpris:artUrl}}"

    def __init__(self):
        super().__init__()
        self._d = dict(identity="", track="", artist="", artUrl="", playbackStatus=0)
        self._p, self._activo, self._resto = None, False, b""
        self._reinicio = QTimer(self, singleShot=True, interval=5000, timeout=self._seguir)

    @Slot()
    def activar(self):
        if not self._activo:
            self._activo = True; self._seguir()

    def _seguir(self):
        self._p = QProcess(self)
        self._p.readyReadStandardOutput.connect(self._leer)
        self._p.finished.connect(lambda *_: self._reinicio.start())
        self._p.start("playerctl", ["metadata", "--follow", "--format", self.FORMATO])

    def _leer(self):
        self._resto += bytes(self._p.readAllStandardOutput())
        *lineas, self._resto = self._resto.split(b"\n")
        for l in lineas:
            c = (l.decode("utf-8", "replace").split("\t") + [""] * 5)[:5]
            self._d = dict(identity=c[0], playbackStatus=self.ESTADOS.get(c[1], 0), track=c[2], artist=c[3], artUrl=c[4])
        if lineas:
            self.cambiado.emit()

    def _orden(self, accion):
        args = (["-p", self._d["identity"]] if self._d["identity"] else []) + [accion]
        QProcess.startDetached("playerctl", args)

    @Slot()
    def Previous(self): self._orden("previous")
    @Slot()
    def PlayPause(self): self._orden("play-pause")
    @Slot()
    def Next(self): self._orden("next")
    @Slot()
    def Play(self): self._orden("play")
    @Slot()
    def Pause(self): self._orden("pause")

    _p_ = lambda clave, tipo=str, n=cambiado: Property(tipo, lambda s: s._d[clave], notify=n)
    identity, track, artist, artUrl = _p_("identity"), _p_("track"), _p_("artist"), _p_("artUrl")
    playbackStatus = _p_("playbackStatus", int)
    hayReproductor = Property(bool, lambda s: bool(s._d["identity"]), notify=cambiado)


class Espacios(QObject):
    """Sustituye a TaskManager.VirtualDesktopInfo: espacios de trabajo de tessel-wc (ext-workspace)
    a través de `tessel-dock-workspaces`, que da el estado en JSON y acepta `activate <id>` por stdin."""
    cambiado = Signal()

    def __init__(self):
        super().__init__()
        self._ids, self._nombres, self._actual = [], [], ""
        self._p, self._activo, self._resto = None, False, b""
        self._reinicio = QTimer(self, singleShot=True, interval=5000, timeout=self._seguir)

    @Slot()
    def activar(self):
        if not self._activo:
            self._activo = True; self._seguir()

    def _seguir(self):
        self._p = QProcess(self)
        self._p.readyReadStandardOutput.connect(self._leer)
        self._p.finished.connect(lambda *_: self._reinicio.start())
        self._p.start("tessel-dock-workspaces", [])

    def _leer(self):
        import json
        self._resto += bytes(self._p.readAllStandardOutput())
        *lineas, self._resto = self._resto.split(b"\n")
        for l in lineas:
            try:
                e = json.loads(l)
            except ValueError:
                continue
            if e.get("event") == "state":
                ws = [w for w in e.get("workspaces", []) if not w.get("hidden")]
                self._ids = [w["id"] for w in ws]; self._nombres = [w.get("name", "") for w in ws]
                self._actual = next((w["id"] for w in ws if w.get("active")), "")
                self.cambiado.emit()

    @Slot(str)
    def requestActivate(self, wid):
        if self._p and self._p.state() == QProcess.Running:
            self._p.write(f"activate {wid}\n".encode())

    desktopIds = Property("QVariantList", lambda s: s._ids, notify=cambiado)
    desktopNames = Property("QVariantList", lambda s: s._nombres, notify=cambiado)
    currentDesktop = Property(str, lambda s: s._actual, notify=cambiado)
    numberOfDesktops = Property(int, lambda s: len(s._ids), notify=cambiado)
