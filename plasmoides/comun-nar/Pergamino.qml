import QtQuick
// Pergamino vertical: varillas de madera y papel; `abierto` (0-1) lo desenrolla
Item {
    id: p
    property real abierto: 1
    property real varilla: 26
    default property alias contenido: papel.data
    Rectangle {
        id: papel
        clip: true
        x: p.varilla*0.8; y: p.varilla*0.6; width: p.width-p.varilla*1.6; height: (p.height-p.varilla*1.2)*p.abierto
        color: "#e0efe0bd"; border.color: "#b89a63"; border.width: 2
    }
    component Varilla: Item {
        width: p.width; height: p.varilla
        Rectangle { anchors.fill: parent; anchors.leftMargin: p.varilla*0.4; anchors.rightMargin: p.varilla*0.4; border.color: "#3a1d0e"; border.width: 1
            gradient: Gradient { GradientStop { position: 0; color: "#6b3a1e" } GradientStop { position: 0.3; color: "#b0703f" } GradientStop { position: 1; color: "#3a1d0e" } } }
        Repeater { model: 2; Rectangle { required property int index; x: index ? parent.width-width : 0; width: p.varilla*0.5; height: parent.height; radius: 4; color: "#d9a441"; border.color: "#7a5216" } }
    }
    Varilla { y: 0 }
    Varilla { y: p.height*p.abierto-(p.abierto > 0.05 ? p.varilla : 0) }
}
