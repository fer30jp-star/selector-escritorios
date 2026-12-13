import QtQuick
Rectangle {
    id: root
    property int stage
    color: "@color"
    Repeater { model: 14
        Rectangle { required property int index; anchors.centerIn: parent; width: root.width*2; height: root.height*0.035; rotation: index*180/14; color: "@hondo"; opacity: 0.55 } }
    Rectangle { width: parent.width*1.2; height: parent.height*0.3; anchors.centerIn: parent; rotation: -4; color: "@negro"; border.color: "@papel"; border.width: 8 }
    Text { id: t; anchors.centerIn: parent; rotation: -4; text: "@nombre"; color: "@papel"; font.family: "Bangers"; font.pixelSize: root.height*0.15; width: root.width*0.9; fontSizeMode: Text.HorizontalFit; horizontalAlignment: Text.AlignHCenter }
    Rectangle { anchors.horizontalCenter: t.horizontalCenter; anchors.top: t.bottom; anchors.topMargin: root.height*0.1; rotation: -4; width: root.width*0.36; height: 20; color: "@negro"; border.color: "@papel"; border.width: 3
        Rectangle { x: 3; y: 3; height: 14; color: "@segundo"; width: (parent.width-6)*Math.min(1, root.stage/6); Behavior on width { NumberAnimation { duration: 300 } } } }
}
