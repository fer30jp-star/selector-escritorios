import QtQuick
import QtQuick.Layouts
import QtQuick.Shapes
import QtQuick.Window
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore
import org.kde.layershell as LayerShell

// Tablero de Caelestia: en la barra abre el panel, dibuja el marco de la pantalla y baja desde el borde de arriba
PlasmoidItem {
    id: root
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground
    readonly property bool enBarra: Plasmoid.formFactor === PlasmaCore.Types.Horizontal || Plasmoid.formFactor === PlasmaCore.Types.Vertical
    preferredRepresentation: enBarra ? compactRepresentation : fullRepresentation
    readonly property var cfg: Plasmoid.configuration
    toolTipMainText: "Tablero"
    toolTipSubText: cfg.arriba ? "También baja al llevar el ratón al borde de arriba" : ""

    compactRepresentation: MouseArea {
        id: cr
        hoverEnabled: true
        onClicked: root.expanded = !root.expanded
        Boton { anchors.fill: parent; icono: Qt.resolvedUrl("icono.svg"); sobre: cr.containsMouse; relleno: root.expanded }
    }
    fullRepresentation: Item {
        Layout.preferredWidth: 860; Layout.preferredHeight: 452; Layout.minimumWidth: root.enBarra ? 860 : 430; Layout.minimumHeight: root.enBarra ? 452 : 226
        Vidrio { visible: !root.enBarra; anchors.fill: parent }
        Lienzo { anchors.fill: parent; anchors.margins: root.enBarra ? 0 : 12; w: 860; h: 452; Tablero { anchors.fill: parent; vivo: !root.enBarra || root.expanded; onCerrar: root.expanded = false } }
    }

    // ---------------- marco de la pantalla
    readonly property var pantalla: Qt.application.screens.find(s => s.name === root.Screen.name) || null
    // Al arrancar Plasma el panel aún no sabe su monitor: las ventanas se crean cuando lleva un rato quieto
    property bool listo: false
    onPantallaChanged: { listo = false; asienta.restart() }
    Timer { id: asienta; interval: 1500; running: true; onTriggered: root.listo = !!root.Window.window && root.pantalla !== null }
    readonly property rect geo: pantalla ? Qt.rect(pantalla.virtualX, pantalla.virtualY, pantalla.width, pantalla.height) : Qt.rect(0, 0, 0, 0)
    Loader {
        active: root.enBarra && cfg.marco && root.listo
        sourceComponent: Window {
            id: mw
            width: 100; height: 100; color: "transparent"; visible: false
            // layer-shell no usa el monitor de la ventana: se le da el del panel (si no, todo cae en el primer monitor)
            Component.onCompleted: { screen = root.pantalla; const q = root.Window.window ? root.Window.window.screenToFollow : null; if (q) LayerShell.Window.screen = q; visible = true }
            flags: Qt.FramelessWindowHint | Qt.WindowTransparentForInput | Qt.WindowDoesNotAcceptFocus
            LayerShell.Window.scope: "caelestia-marco"
            LayerShell.Window.screenConfiguration: LayerShell.Window.ScreenFromQWindow
            LayerShell.Window.layer: LayerShell.Window.LayerBottom
            LayerShell.Window.anchors: LayerShell.Window.AnchorTop | LayerShell.Window.AnchorBottom | LayerShell.Window.AnchorLeft | LayerShell.Window.AnchorRight
            LayerShell.Window.exclusionZone: 0 // ocupa lo que deja libre la barra
            LayerShell.Window.keyboardInteractivity: LayerShell.Window.KeyboardInteractivityNone
            readonly property real g: cfg.grosor
            // Si la barra se oculta sola no reserva espacio: entonces el marco también se cierra por su lado
            readonly property int lado: (width < root.geo.width || height < root.geo.height) ? Plasmoid.location : -1
            readonly property real x0: lado === PlasmaCore.Types.LeftEdge ? 0 : g
            readonly property real x1: width-(lado === PlasmaCore.Types.RightEdge ? 0 : g)
            readonly property real y0: lado === PlasmaCore.Types.TopEdge ? 0 : g
            readonly property real y1: height-(lado === PlasmaCore.Types.BottomEdge ? 0 : g)
            readonly property real r: cfg.radio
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
    }

    // ---------------- panel que baja desde arriba
    Loader {
        active: root.enBarra && cfg.arriba && root.listo
        sourceComponent: Window {
            id: tira
            width: 520; height: 3; color: "transparent"; visible: false
            // layer-shell no usa el monitor de la ventana: se le da el del panel (si no, todo cae en el primer monitor)
            Component.onCompleted: { screen = root.pantalla; const q = root.Window.window ? root.Window.window.screenToFollow : null; if (q) LayerShell.Window.screen = q; visible = true }
            flags: Qt.FramelessWindowHint | Qt.WindowDoesNotAcceptFocus
            LayerShell.Window.scope: "caelestia-borde"
            LayerShell.Window.screenConfiguration: LayerShell.Window.ScreenFromQWindow
            LayerShell.Window.layer: LayerShell.Window.LayerTop
            LayerShell.Window.anchors: LayerShell.Window.AnchorTop
            LayerShell.Window.exclusionZone: -1
            LayerShell.Window.keyboardInteractivity: LayerShell.Window.KeyboardInteractivityNone
            property bool encima: hb.hovered
            onEncimaChanged: if (encima) espera.restart(); else espera.stop()
            Rectangle { anchors.fill: parent; color: "#01000000"; HoverHandler { id: hb } }
            Timer { id: espera; interval: 300; onTriggered: root.abrir(true) }
        }
    }
    function abrir(si) { if (si) caja.active = true; if (caja.item) caja.item.visible = si }
    Loader {
        id: caja
        active: false
        sourceComponent: PlasmaCore.Dialog {
            id: dl
            type: PlasmaCore.Dialog.Normal
            location: PlasmaCore.Types.TopEdge
            flags: Qt.WindowStaysOnTopHint | Qt.FramelessWindowHint | Qt.WindowDoesNotAcceptFocus
            hideOnWindowDeactivate: false
            x: Math.round(root.geo.x+(root.geo.width-width)/2); y: root.geo.y+cfg.grosor
            visible: false
            onVisibleChanged: if (visible) fuera.restart()
            mainItem: Item { width: 860; height: 452
                Timer { id: fuera; interval: hd.hovered ? 400 : 700; onTriggered: if (!hd.hovered) root.abrir(false) }
                Tablero { anchors.fill: parent; vivo: dl.visible; onCerrar: root.abrir(false) }
                HoverHandler { id: hd; onHoveredChanged: if (hovered) fuera.stop(); else fuera.restart() } }
        }
    }
}
