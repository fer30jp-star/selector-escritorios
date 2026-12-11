import QtQuick
import QtQuick.Layouts
import org.kde.plasma.plasmoid

PlasmoidItem {
    id: root
    preferredRepresentation: fullRepresentation
    activationTogglesExpanded: false
    toolTipMainText: "Juegos"
    Plasmoid.onActivated: toggle()
    function toggle() { datos.load(); if (dash.item) dash.item.toggle(); else dash.active = true }
    readonly property var fuente: datos
    Juegos { id: datos; Component.onCompleted: load() }

    fullRepresentation: MouseArea {
        id: btn
        hoverEnabled: true
        Layout.minimumWidth: height; Layout.preferredWidth: height
        onClicked: root.toggle()
        Image { anchors.fill: parent; anchors.margins: 1; source: "icono.svg"; sourceSize: Qt.size(96,96); fillMode: Image.PreserveAspectFit; scale: btn.containsMouse ? 1.15 : 1; rotation: btn.containsMouse ? -10 : 0; Behavior on scale { NumberAnimation { duration: 90 } } }
    }
    Loader { id: dash; active: false; sourceComponent: Component { JuegosPantalla { visualParent: root; datos: root.fuente } }
        onLoaded: item.toggle() }
}
