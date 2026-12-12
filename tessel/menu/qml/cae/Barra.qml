import QtQuick
// Barra partida en dos, como los deslizadores de Material
Item {
    id: b
    property real valor: 0
    property color colorBarra: Pal.primario
    implicitHeight: 14
    readonly property real x1: Math.max(height, (width-6)*Math.min(100, valor)/100)
    Behavior on valor { NumberAnimation { duration: 500; easing.type: Easing.OutCubic } }
    Rectangle { height: parent.height; width: b.x1; radius: height/2; color: b.colorBarra }
    Rectangle { x: b.x1+5; height: parent.height; width: Math.max(0, parent.width-x); radius: height/2; color: Pal.trazo }
}
