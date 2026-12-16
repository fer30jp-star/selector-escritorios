import QtQuick
import QtQuick.Layouts
import org.kde.plasma.core as PlasmaCore
import org.kde.kirigami as Kirigami
// Pestaña pequeña para el escritorio. Dormida enseña icono, título y un dato; al pasar el ratón
// despliega el widget completo en una ventanita flotante. Un clic la deja fija (otro clic la suelta).
// El contenido solo existe mientras se ve, así que dormida casi no gasta.
Item {
    id: p
    property string titulo: ""
    property string resumen: ""
    property string icono: ""
    property color acento: tm.acento
    property Component contenido
    property real escala: 1
    property bool teclado: false    // el contenido necesita escribir (notas, misiones)
    property bool fijo: false
    property bool cargar: false
    readonly property bool abierta: dlg.visible
    Tema { id: tm }

    implicitWidth: pieza.width; implicitHeight: pieza.height
    Layout.minimumWidth: pieza.width; Layout.minimumHeight: pieza.height
    Layout.preferredWidth: pieza.width; Layout.preferredHeight: pieza.height

    // ¿Dónde está el ratón? Qt no siempre avisa al salir de una ventana (sobre todo si otra aparece
    // debajo del puntero), así que no basta con «hovered»: se apunta el último movimiento visto en el
    // escritorio y en la ventanita, y manda el más reciente.
    property var rastro: null          // HoverHandler sobre todo el escritorio
    property real tEsc: 0
    property real tDlg: 0
    property point pEsc
    function enTab(q) { const r = pieza.mapToItem(null, 0, 0); return q.x >= r.x && q.x <= r.x+pieza.width && q.y >= r.y && q.y <= r.y+pieza.height }
    function dentro() {
        if (tDlg > tEsc) return hDlg.hovered
        return hTab.hovered && (!rastro || enTab(pEsc))
    }
    function seguir() {
        if (rastro || !p.Window.contentItem) return
        rastro = Qt.createQmlObject('import QtQuick; HoverHandler {}', p.Window.contentItem, "rastro")
        const mover = () => { if (rastro.hovered) { p.tEsc = Date.now(); p.pEsc = rastro.point.scenePosition } }
        rastro.pointChanged.connect(mover)
        rastro.hoveredChanged.connect(mover)
    }
    Component.onCompleted: seguir()
    Timer { interval: 1000; running: !p.rastro; repeat: true; onTriggered: p.seguir() }
    Component.onDestruction: if (rastro) rastro.destroy()

    Timer { id: abre; interval: 220; onTriggered: if (hTab.hovered) dlg.visible = true }
    // mientras está abierta (y no fija) se mira cada poco; cerrada tras un rato con el ratón fuera
    property int fuera: 0
    Timer {
        interval: 150; repeat: true; running: dlg.visible && !p.fijo
        onTriggered: { if (p.dentro()) p.fuera = 0; else if ((p.fuera += interval) >= (p.teclado ? 900 : 450)) dlg.visible = false }
    }
    Timer { id: descarga; interval: 4000; onTriggered: if (!dlg.visible) p.cargar = false }

    Item {
        id: pieza
        width: Math.min(340, fila.implicitWidth+34); height: 40
        Skew { anchors.fill: parent; slant: 10; color: Qt.alpha(tm.fondo, 0.9); border: p.abierta || hTab.hovered ? p.acento : Qt.alpha(tm.texto, 0.5); borderWidth: 2
            shadow: p.acento; shadowOffset: p.abierta ? 5 : 2
            Behavior on shadowOffset { NumberAnimation { duration: 120 } } }
        Row {
            id: fila
            anchors.verticalCenter: parent.verticalCenter; x: 16; spacing: 8
            Kirigami.Icon { anchors.verticalCenter: parent.verticalCenter; width: 22; height: 22; source: p.icono; isMask: true; color: p.acento }
            T { id: tt; anchors.verticalCenter: parent.verticalCenter; text: p.titulo; font.pixelSize: 18*tm.k }
            T { anchors.verticalCenter: parent.verticalCenter; visible: text !== ""; text: p.resumen; width: Math.min(implicitWidth, 150); elide: Text.ElideRight
                font.family: tm.fuente2; font.pixelSize: 17*tm.k; color: p.acento }
            Kirigami.Icon { anchors.verticalCenter: parent.verticalCenter; visible: p.fijo; width: 14; height: 14; source: "window-pin"; isMask: true; color: tm.texto }
        }
        HoverHandler { id: hTab; cursorShape: Qt.PointingHandCursor
            onHoveredChanged: if (hovered) { p.tEsc = Date.now(); p.cargar = true; if (!dlg.visible) abre.restart() } else abre.stop() }
        TapHandler {
            onTapped: {
                p.fijo = !p.fijo
                if (p.fijo) { p.cargar = true; abre.stop(); dlg.visible = true }
            }
        }
    }

    PlasmaCore.Dialog {
        id: dlg
        visualParent: pieza
        location: PlasmaCore.Types.Floating
        type: p.teclado ? PlasmaCore.Dialog.Normal : PlasmaCore.Dialog.Tooltip
        backgroundHints: PlasmaCore.Dialog.NoBackground
        hideOnWindowDeactivate: p.teclado
        Component.onCompleted: flags = flags | Qt.WindowStaysOnTopHint | (p.teclado ? 0 : Qt.WindowDoesNotAcceptFocus)
        onVisibleChanged: { p.fuera = 0; if (visible) { p.tDlg = 0; if (p.teclado) requestActivate() } else { p.fijo = false; descarga.restart() } }
        mainItem: Item {
            id: caja
            readonly property var it: lo.item
            readonly property real base: !it ? 300 : Math.max(it.Layout.minimumWidth, it.Layout.preferredWidth > 0 ? it.Layout.preferredWidth : (it.implicitWidth || 300))
            readonly property real alto: !it ? 200 : Math.max(it.Layout.minimumHeight, it.Layout.preferredHeight > 0 ? it.Layout.preferredHeight : (it.implicitHeight || 200))
            width: Math.round(base*p.escala); height: Math.round(alto*p.escala)
            HoverHandler { id: hDlg; onHoveredChanged: p.tDlg = Date.now(); onPointChanged: if (hovered) p.tDlg = Date.now() }
            Loader { id: lo; width: caja.width; height: caja.height; active: p.cargar; sourceComponent: p.contenido }
        }
    }
}
