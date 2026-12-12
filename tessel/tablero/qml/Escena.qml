import QtQuick
import QtQuick.Shapes
import QtQuick.Window
import org.kde.layershell as LayerShell
import TableroPy

// Tablero de Caelestia sin Plasma: marco de cristal en cada pantalla, franja arriba que lo despliega y el panel
Item {
    id: root
    readonly property real grosor: 10
    readonly property real radio: 26
    property int abierta: -1        // pantalla con el tablero abierto (-1: ninguna)
    property bool porTeclado: false // abierto con el atajo: no se cierra hasta que el ratón entre y salga
    property int ultima: 0
    function abrir(i, teclado) { porTeclado = !!teclado; ultima = i; abierta = i }
    function cerrar() { abierta = -1 }
    function alternar() { if (abierta >= 0) cerrar(); else abrir(Math.min(ultima, Qt.application.screens.length-1), true) }
    // desde el botón de un panel: en su pantalla (n.º i de Qt.application.screens); si ya estaba abierto en otra, se pasa a esta
    function alternarEn(i) { if (i < 0 || i >= Qt.application.screens.length) alternar(); else if (abierta === i) cerrar(); else abrir(i, true) }

    Instantiator {
        model: Qt.application.screens
        delegate: QtObject {
            id: pa
            required property var modelData
            required property int index

            // ---------------- marco de la pantalla
            property Window marco: Window {
                id: mw
                width: 100; height: 100; color: "transparent"; visible: false
                Component.onCompleted: { screen = pa.modelData; visible = true }
                flags: Qt.FramelessWindowHint | Qt.WindowTransparentForInput | Qt.WindowDoesNotAcceptFocus
                LayerShell.Window.scope: "caelestia-marco"
                LayerShell.Window.screen: Estado.pantalla(pa.index) // sin esto layer-shell-qt usa la salida que elija el compositor
                LayerShell.Window.layer: LayerShell.Window.LayerBottom
                LayerShell.Window.anchors: LayerShell.Window.AnchorTop | LayerShell.Window.AnchorBottom | LayerShell.Window.AnchorLeft | LayerShell.Window.AnchorRight
                LayerShell.Window.exclusionZone: 0 // deja libre lo que reserva el dock
                LayerShell.Window.keyboardInteractivity: LayerShell.Window.KeyboardInteractivityNone
                readonly property real g: root.grosor
                // pegado al dock no hace falta marco: ese lado ya lo cierra el dock
                readonly property string lado: (width < pa.modelData.width || height < pa.modelData.height) ? Estado.bordeDock : ""
                readonly property real x0: lado === "left" ? 0 : g
                readonly property real x1: width-(lado === "right" ? 0 : g)
                readonly property real y0: lado === "top" ? 0 : g
                readonly property real y1: height-(lado === "bottom" ? 0 : g)
                readonly property real r: root.radio
                Shape {
                    anchors.fill: parent
                    preferredRendererType: Shape.CurveRenderer
                    ShapePath {
                        fillColor: Pal.marco; strokeColor: "transparent"; fillRule: ShapePath.OddEvenFill
                        PathPolyline { path: [Qt.point(0, 0), Qt.point(mw.width, 0), Qt.point(mw.width, mw.height), Qt.point(0, mw.height), Qt.point(0, 0)] }
                        PathMove { x: mw.x0+mw.r; y: mw.y0 }
                        PathLine { x: mw.x1-mw.r; y: mw.y0 } PathArc { x: mw.x1; y: mw.y0+mw.r; radiusX: mw.r; radiusY: mw.r }
                        PathLine { x: mw.x1; y: mw.y1-mw.r } PathArc { x: mw.x1-mw.r; y: mw.y1; radiusX: mw.r; radiusY: mw.r }
                        PathLine { x: mw.x0+mw.r; y: mw.y1 } PathArc { x: mw.x0; y: mw.y1-mw.r; radiusX: mw.r; radiusY: mw.r }
                        PathLine { x: mw.x0; y: mw.y0+mw.r } PathArc { x: mw.x0+mw.r; y: mw.y0; radiusX: mw.r; radiusY: mw.r }
                    }
                }
                Rectangle { x: mw.x0; y: mw.y0; width: mw.x1-mw.x0; height: mw.y1-mw.y0; radius: mw.r; color: "transparent"; border.width: 1; border.color: Pal.canto }
            }

            // ---------------- franja invisible arriba: 300 ms encima y baja el tablero
            property Window tira: Window {
                width: 520; height: 3; color: "transparent"; visible: false
                Component.onCompleted: { screen = pa.modelData; visible = true }
                flags: Qt.FramelessWindowHint | Qt.WindowDoesNotAcceptFocus
                LayerShell.Window.scope: "caelestia-borde"
                LayerShell.Window.screen: Estado.pantalla(pa.index) // sin esto layer-shell-qt usa la salida que elija el compositor
                LayerShell.Window.layer: LayerShell.Window.LayerTop
                LayerShell.Window.anchors: LayerShell.Window.AnchorTop
                LayerShell.Window.exclusionZone: -1
                LayerShell.Window.keyboardInteractivity: LayerShell.Window.KeyboardInteractivityNone
                Rectangle { anchors.fill: parent; color: "#01000000"; HoverHandler { id: hb; onHoveredChanged: if (hovered) espera.restart(); else espera.stop() } }
                Timer { id: espera; interval: 300; onTriggered: root.abrir(pa.index, false) }
            }

            // ---------------- el tablero
            property Window caja: Window {
                id: cw
                readonly property bool abierta: root.abierta === pa.index
                width: 860+24; height: 452+24+root.grosor+8; color: "transparent"; visible: false
                Component.onCompleted: screen = pa.modelData
                onAbiertaChanged: { if (abierta) { visible = true; baja.restart(); if (!root.porTeclado) fuera.restart() } else { fuera.stop(); visible = false } }
                flags: Qt.FramelessWindowHint
                LayerShell.Window.scope: "caelestia-tablero"
                LayerShell.Window.screen: Estado.pantalla(pa.index) // sin esto layer-shell-qt usa la salida que elija el compositor
                LayerShell.Window.layer: LayerShell.Window.LayerTop
                LayerShell.Window.anchors: LayerShell.Window.AnchorTop
                LayerShell.Window.exclusionZone: -1
                // con el atajo se queda el teclado (Esc cierra); con el ratón, solo si se hace clic
                LayerShell.Window.keyboardInteractivity: root.porTeclado ? LayerShell.Window.KeyboardInteractivityExclusive : LayerShell.Window.KeyboardInteractivityOnDemand
                property real caida: 0
                NumberAnimation { id: baja; target: cw; property: "caida"; from: -cw.height; to: 0; duration: 320; easing.type: Easing.OutCubic }
                Item {
                    id: hoja
                    focus: true
                    x: 0; y: root.grosor+cw.caida; width: parent.width; height: parent.height-root.grosor-8
                    Keys.onEscapePressed: root.cerrar()
                    Vidrio { anchors.fill: parent; color: Pal.marco }
                    Lienzo { anchors.fill: parent; anchors.margins: 12; w: 860; h: 452
                        Tablero { anchors.fill: parent; vivo: cw.visible; onCerrar: root.cerrar() } }
                    // se cierra al salir el ratón (abierto con el atajo: solo después de haber entrado)
                    HoverHandler { id: hd; onHoveredChanged: if (hovered) { fuera.stop(); root.porTeclado = false } else if (!root.porTeclado) fuera.restart() }
                }
                Timer { id: fuera; interval: hd.hovered ? 400 : 700; onTriggered: if (!hd.hovered) root.cerrar() }
            }
        }
    }
}
