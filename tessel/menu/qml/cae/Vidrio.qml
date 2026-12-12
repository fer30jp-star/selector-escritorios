import QtQuick
// Placa de cristal: relleno translúcido, reflejo arriba y canto luminoso
Rectangle {
    id: v
    property bool reflejo: true
    radius: 26; color: Pal.vidrio; border.width: 1; border.color: Pal.canto
    Rectangle { visible: v.reflejo; anchors.fill: parent; anchors.margins: 1; radius: v.radius-1
        gradient: Gradient { GradientStop { position: 0; color: Pal.oscuro ? "#16ffffff" : "#70ffffff" } GradientStop { position: 0.45; color: "#00ffffff" } GradientStop { position: 1; color: Pal.oscuro ? "#08ffffff" : "#28ffffff" } } }
}
