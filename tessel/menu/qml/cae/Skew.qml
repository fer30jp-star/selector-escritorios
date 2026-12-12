import QtQuick
// Versión Caelestia: pastilla redondeada con la misma interfaz que las demás
Item {
    id: s
    property color color: Pal.tarjeta
    property color border: "transparent"
    property real borderWidth: 0
    property real slant: 10
    property color shadow: "transparent"
    property real shadowOffset: 4
    Rectangle { anchors.fill: parent; radius: Math.min(16, height/2); color: s.color; border.color: s.borderWidth > 0 ? Pal.trazo : "transparent"; border.width: s.borderWidth > 0 ? 1 : 0; Behavior on color { ColorAnimation { duration: 140 } } }
}
