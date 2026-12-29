import QtQuick
import org.kde.layershell as LayerShell
import Anfitrion
// Una ventana layer-shell (capa Bottom) por widget. Alt + arrastrar la mueve y guarda x/y.
Window {
    id: v
    property string wid
    property int px: 0
    property int py: 0
    readonly property var ls: LayerShell.Window
    readonly property alias widget: carga.item
    color: "transparent"
    LayerShell.Window.scope: "escritorios-tessel"
    LayerShell.Window.layer: LayerShell.Window.LayerBottom
    LayerShell.Window.anchors: LayerShell.Window.AnchorTop | LayerShell.Window.AnchorLeft
    LayerShell.Window.exclusionZone: -1
    LayerShell.Window.keyboardInteractivity: LayerShell.Window.KeyboardInteractivityOnDemand
    LayerShell.Window.wantsToBeOnActiveScreen: false
    onPxChanged: Anfitrion.margenes(ls, px, py)
    onPyChanged: Anfitrion.margenes(ls, px, py)
    Component.onCompleted: Anfitrion.margenes(ls, px, py)

    Loader { id: carga; anchors.fill: parent }
    function cargar(url) { carga.setSource(url, { tesselConfig: Anfitrion.config(wid), tesselFormFactor: Anfitrion.formFactor(wid) }) }

    // Encima de todo, pero solo se queda el clic si va con Alt
    MouseArea {
        id: mover
        anchors.fill: parent; z: 1000
        property point p0; property point m0; property bool moviendo: false
        cursorShape: moviendo ? Qt.ClosedHandCursor : Qt.ArrowCursor
        onPressed: m => {
            if (!(m.modifiers & Qt.AltModifier)) { m.accepted = false; return }
            // la ventana se desplaza bajo el puntero: se trabaja en coordenadas de pantalla (local + margen)
            moviendo = true; p0 = Qt.point(m.x + v.px, m.y + v.py); m0 = Qt.point(v.px, v.py)
        }
        onPositionChanged: m => { if (moviendo) { v.px = Math.max(0, Math.round(m0.x + m.x + v.px - p0.x)); v.py = Math.max(0, Math.round(m0.y + m.y + v.py - p0.y)) } }
        onReleased: { if (moviendo) { moviendo = false; Anfitrion.guardarPosicion(v.wid, v.px, v.py) } }
        onWheel: w => w.accepted = false
    }
}
