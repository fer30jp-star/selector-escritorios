import QtQuick
Rectangle {
    id: root
    property int stage
    gradient: Gradient { GradientStop { position: 0; color: "@FONDO0@" } GradientStop { position: 1; color: "@FONDO2@" } }
    Item { anchors.centerIn: parent; width: root.height*0.2; height: width
        Repeater { model: 3
            Rectangle { id: c; required property int index; anchors.centerIn: parent; width: parent.width*(0.5+index*0.22); height: width; radius: width*0.3; color: "transparent"; border.width: 3; border.color: ["@LILA@", "@CIAN@", "@ROSA@"][index]; opacity: 0.85
                RotationAnimator on rotation { from: c.index%2 ? 360 : 0; to: c.index%2 ? 0 : 360; duration: 5200+c.index*1800; loops: Animation.Infinite } } } }
    Rectangle { anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: root.height*0.14 } width: root.width*0.16; height: 6; radius: 3; color: "#30808090"
        Rectangle { height: 6; radius: 3; color: "@ACENTO@"; width: parent.width*Math.min(1, root.stage/6); Behavior on width { NumberAnimation { duration: 400; easing.type: Easing.OutCubic } } } }
}
