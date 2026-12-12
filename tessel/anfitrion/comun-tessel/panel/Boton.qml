import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Anfitrion
// Botón de icono para los applets de KDE que no tienen versión propia (sesión, notificaciones, red…).
// `orden` admite %borde y %desp (borde del panel y centro del botón a lo largo del borde, para los globos de Tessel).
MouseArea {
    id: b
    property var panel
    property var datos: ({})
    property string icono: "plasma"
    property bool simbolico: true
    property string orden: ""
    property bool oculto: false
    property string ayuda: ""
    readonly property real lado: Math.min(width, height)
    readonly property bool vert: !!panel && panel.vert
    hoverEnabled: true
    Layout.preferredWidth: vert ? -1 : height
    Layout.preferredHeight: vert ? width : -1
    function desp() {
        const c = mapToItem(null, width / 2, height / 2)
        return Math.round((panel ? panel.inicio : 0) + (vert ? c.y : c.x))
    }
    function ejecutar(o) { if (o) Anfitrion.lanzar(o.replace(/%borde/g, panel ? panel.borde : "bottom").replace(/%desp/g, desp())) }
    onClicked: ejecutar(orden)
    Rectangle {
        anchors.centerIn: parent; width: b.lado * 0.86; height: width; radius: width / 4
        color: panel ? panel.texto : "white"; opacity: b.pressed ? 0.22 : b.containsMouse ? 0.13 : 0
        Behavior on opacity { NumberAnimation { duration: 110 } }
    }
    Kirigami.Icon {
        anchors.centerIn: parent
        width: Math.round(b.lado * 0.62); height: width
        source: b.icono; isMask: b.simbolico; color: panel ? panel.texto : "white"
        scale: b.containsMouse ? 1.08 : 1; Behavior on scale { NumberAnimation { duration: 90 } }
    }
}
