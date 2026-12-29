"""Carga cada widget de tessel/widgets fuera de pantalla y dice cuáles fallan y por qué (primer error)."""
import glob, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")
from PySide6.QtCore import QUrl
from PySide6.QtGui import QGuiApplication
from PySide6.QtQml import QQmlComponent, QQmlEngine, QQmlPropertyMap, qmlRegisterSingletonInstance
import anfitrion, proveedores
app = QGuiApplication(sys.argv)
anf = anfitrion.Anfitrion("/dev/null/x", set(), None, None)
objs = dict(Anfitrion=anf, Ejecutor=proveedores.Ejecutor(), Sensores=proveedores.Sensores(), Volumen=proveedores.Volumen(), Reproductor=proveedores.Reproductor(), Espacios=proveedores.Espacios())
for n, o in objs.items(): qmlRegisterSingletonInstance(type(o), "Anfitrion", 1, 0, n, o)
e = QQmlEngine(); e.addImportPath(os.path.join(anfitrion.AQUI, "qml")); e.addImportPath(anfitrion.LSQ + "/qt6/qml")
bien, mal = [], {}
for d in sorted(glob.glob(os.path.join(anfitrion.WIDGETS, "*"))):
    p = os.path.basename(d); m = QQmlPropertyMap()
    for k, v in anfitrion.por_defecto(p).items(): m.insert(k, v)
    c = QQmlComponent(e, QUrl.fromLocalFile(d + "/contents/ui/main.qml"))
    o = c.createWithInitialProperties({"tesselConfig": m}) if c.isReady() else None
    if o is None:
        err = (c.errors()[0].description() if c.errors() else "?").split("\n")[0]; mal.setdefault(err, []).append(p)
    else: bien.append(p); o.deleteLater()
print(f"cargan {len(bien)}/{len(bien)+sum(map(len, mal.values()))}")
for err, ps in mal.items(): print(f"- {err}: {' '.join(ps)}")
