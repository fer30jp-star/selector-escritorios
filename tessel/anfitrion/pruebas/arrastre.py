"""Simula Alt + arrastrar sobre el primer widget y comprueba que x/y se mueven y se guardan.
Se lanza dentro de la sesión anidada (vista-anidada.sh con PRUEBA=arrastre)."""
import json, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import anfitrion
from PySide6.QtCore import QEvent, QPointF, QTimer, Qt
from PySide6.QtGui import QGuiApplication, QMouseEvent

abrir = anfitrion.Anfitrion.abrir
def abrir_y_probar(self):
    abrir(self)
    wid, v = next(iter(self.ventanas.items()))
    x0, y0 = v.property("px"), v.property("py")
    def ev(tipo, sx, sy, mod, botones=Qt.LeftButton):
        loc = QPointF(sx - v.property("px"), sy - v.property("py"))
        QGuiApplication.sendEvent(v, QMouseEvent(tipo, loc, loc, QPointF(sx, sy), Qt.LeftButton, botones, mod))
    def paso():
        # sin Alt: no se mueve
        ev(QEvent.MouseButtonPress, x0 + 50, y0 + 50, Qt.NoModifier); ev(QEvent.MouseMove, x0 + 90, y0 + 50, Qt.NoModifier); ev(QEvent.MouseButtonRelease, x0 + 90, y0 + 50, Qt.NoModifier, Qt.NoButton)
        assert (v.property("px"), v.property("py")) == (x0, y0), "se movió sin Alt"
        ev(QEvent.MouseButtonPress, x0 + 50, y0 + 50, Qt.AltModifier)
        for i in range(1, 11):
            ev(QEvent.MouseMove, x0 + 50 + 10 * i, y0 + 50 + 4 * i, Qt.AltModifier)
        ev(QEvent.MouseButtonRelease, x0 + 150, y0 + 90, Qt.AltModifier, Qt.NoButton)
        print(f"ARRASTRE {wid}: {x0},{y0} -> {v.property('px')},{v.property('py')} (esperado {x0+100},{y0+40})", file=sys.stderr, flush=True)
        QTimer.singleShot(1500, lambda: print("GUARDADO", json.dumps([(w['id'], w['x'], w['y']) for w in json.load(open(self.ruta))]), file=sys.stderr, flush=True))
    QTimer.singleShot(1500, paso)
anfitrion.Anfitrion.abrir = abrir_y_probar
anfitrion.main()
