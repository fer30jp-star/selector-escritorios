import QtQuick
Rectangle {
    id: b
    property real valor: 0
    color: "#120c08"
    property color colorBarra: "#ff7a00"
    implicitHeight: 18; radius: height/2; border.color: "#b08a4a"; border.width: 2
    Rectangle { x: 3; y: 3; height: parent.height-6; radius: height/2; width: Math.max(height, (b.width-6)*Math.min(100, b.valor)/100); color: b.colorBarra; Behavior on width { NumberAnimation { duration: 500; easing.type: Easing.OutCubic } }
        Rectangle { x: parent.radius; y: 2; width: parent.width-2*parent.radius; height: 2; color: "#66ffffff" } }
}
