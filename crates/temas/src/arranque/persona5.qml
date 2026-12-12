import QtQuick
Rectangle {
    id: root
    property int stage
    color: "#e60012"
    Rectangle { width: parent.width*1.6; height: parent.height*0.34; anchors.centerIn: parent; rotation: -12; color: "#0b0b0b"; border.color: "#f6f4ef"; border.width: 8 }
    Text { id: t; anchors.centerIn: parent; rotation: -12; text: "TAKE YOUR TIME"; color: "#f6f4ef"; font.family: "Anton"; font.pixelSize: root.height*0.13 }
    Rectangle { anchors.horizontalCenter: t.horizontalCenter; anchors.top: t.bottom; anchors.topMargin: root.height*0.12; rotation: -12; width: root.width*0.4; height: 18; color: "#0b0b0b"; border.color: "#f6f4ef"; border.width: 3
        Rectangle { x: 3; y: 3; height: 12; color: "#f6f4ef"; width: (parent.width-6)*Math.min(1,root.stage/6); Behavior on width { NumberAnimation { duration: 300 } } } }
}
