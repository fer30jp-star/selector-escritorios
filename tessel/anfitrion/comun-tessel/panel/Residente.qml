import QtQuick
import QtQuick.Layouts
import Anfitrion
// Menú, juegos y tablero en un panel: el botón del applet (su icono.svg, o el Boton de Caelestia) abre el programa
// residente (menu-escritorio, menu-escritorio --juegos, tablero-escritorio --alternar) en la pantalla del panel, en vez del diálogo de Plasma.
MouseArea {
    id: r
    property var panel
    property var datos: ({})
    property string icono
    property string orden
    property string boton: ""   // Boton.qml del widget (Caelestia)
    property real proporcion: 1
    property real escala: 1
    readonly property bool vert: !!panel && panel.vert
    hoverEnabled: true
    Layout.preferredWidth: vert ? -1 : Math.round(height * proporcion)
    Layout.preferredHeight: vert ? width : -1
    // %pantalla → la del panel (entre comillas de sh)
    onClicked: Anfitrion.lanzar(orden.replace(/%pantalla/g, "'" + String(panel && panel.screen ? panel.screen.name : "").replace(/'/g, "") + "'"))
    Loader {
        anchors.fill: parent
        active: r.boton !== ""
        Component.onCompleted: if (r.boton) setSource(r.boton, { icono: r.icono })
        onLoaded: { item.sobre = Qt.binding(() => r.containsMouse); item.pulsado = Qt.binding(() => r.pressed) }
    }
    Image {
        visible: r.boton === ""
        anchors.fill: parent; anchors.margins: 1
        source: r.boton === "" ? r.icono : ""
        sourceSize: Qt.size(192, 96); fillMode: Image.PreserveAspectFit
        scale: r.containsMouse ? r.escala * 1.12 : r.escala; rotation: r.containsMouse ? -8 : 0
        Behavior on scale { NumberAnimation { duration: 90 } } Behavior on rotation { NumberAnimation { duration: 90 } }
    }
}
