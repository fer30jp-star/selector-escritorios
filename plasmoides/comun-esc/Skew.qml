import QtQuick
// Versión sobria: rectángulo redondeado con la misma interfaz que las demás
Item {
    id: s
    property color color: "#262b36"
    property color border: "transparent"
    property real borderWidth: 0
    property real slant: 10
    property color shadow: "transparent"
    property real shadowOffset: 4
    Rectangle { anchors.fill: parent; radius: Math.min(10, height/3); color: s.color; border.color: s.border; border.width: s.borderWidth > 0 ? 1 : 0 }
}
