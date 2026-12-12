import QtQuick
Item {
    id: b
    property real valor: 0
    property color colorBarra: "#1e9bff"
    implicitHeight: 18
    Skew { anchors.fill: parent; slant: 8; color: "#0f1f45"; border: "#5ce1ff"; borderWidth: 1.5 }
    Skew { x: 3; y: 3; height: parent.height-6; slant: 6; width: Math.max(10, (b.width-6)*Math.min(100, b.valor)/100); color: b.colorBarra; Behavior on width { NumberAnimation { duration: 500; easing.type: Easing.OutCubic } }
        Rectangle { x: 6; y: 1; width: parent.width-12; height: 2; color: "#80ffffff" } }
}
