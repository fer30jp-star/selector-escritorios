import QtQuick
Item {
    id: b
    property real valor: 0
    property color colorBarra: "#e60012"
    implicitHeight: 20
    Skew { anchors.fill: parent; slant: 9; color: "#2a2a2a"; border: "#f6f4ef"; borderWidth: 2 }
    Skew { x: 3; y: 3; height: parent.height-6; slant: 7; width: Math.max(10, (b.width-6)*Math.min(100, b.valor)/100); color: b.colorBarra; Behavior on width { NumberAnimation { duration: 500; easing.type: Easing.OutCubic } } }
}
