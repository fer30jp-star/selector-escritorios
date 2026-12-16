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
    readonly property bool encima: hTab.hovered || hDlg.hovered
    Tema { id: tm }

    implicitWidth: pieza.width; implicitHeight: pieza.height
    Layout.minimumWidth: pieza.width; Layout.minimumHeight: pieza.height
    Layout.preferredWidth: pieza.width; Layout.preferredHeight: pieza.height

    onEncimaChanged: {
        if (encima) { cierra.stop(); cargar = true; if (!dlg.visible) abre.restart() }
        else { abre.stop(); if (!fijo) cierra.restart() }
    }
    Timer { id: abre; interval: 220; onTriggered: dlg.visible = true }
    Timer { id: cierra; interval: p.teclado ? 900 : 450; onTriggered: if (!p.fijo) dlg.visible = false }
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
        HoverHandler { id: hTab; cursorShape: Qt.PointingHandCursor }
        TapHandler {
            onTapped: {
                p.fijo = !p.fijo
                if (p.fijo) { p.cargar = true; abre.stop(); dlg.visible = true } else if (!p.encima) cierra.restart()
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
        onVisibleChanged: { if (visible) { if (p.teclado) requestActivate() } else { p.fijo = false; descarga.restart() } }
        mainItem: Item {
            id: caja
            readonly property var it: lo.item
            readonly property real base: !it ? 300 : Math.max(it.Layout.minimumWidth, it.Layout.preferredWidth > 0 ? it.Layout.preferredWidth : (it.implicitWidth || 300))
            readonly property real alto: !it ? 200 : Math.max(it.Layout.minimumHeight, it.Layout.preferredHeight > 0 ? it.Layout.preferredHeight : (it.implicitHeight || 200))
            width: Math.round(base*p.escala); height: Math.round(alto*p.escala)
            HoverHandler { id: hDlg }
            Loader { id: lo; width: caja.width; height: caja.height; active: p.cargar; sourceComponent: p.contenido }
        }
    }
}
