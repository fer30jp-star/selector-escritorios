import QtQuick
Rectangle {
    id: root
    property int stage
    gradient: Gradient { GradientStop { position: 0; color: "#020818" } GradientStop { position: 0.62; color: "#0a2a6b" } GradientStop { position: 1; color: "#04102c" } }
    // luna con halo verdoso de la Hora Oscura
    Rectangle { id: luna; width: root.height*0.34; height: width; radius: width/2; x: root.width*0.62; y: root.height*0.12; color: "#fff3b8"
        Rectangle { anchors.centerIn: parent; width: parent.width*1.5; height: width; radius: width/2; color: "#2a3dffa2"; z: -1 } }
    // reflejo en el agua
    Repeater { model: 7
        Rectangle { required property int index; x: luna.x + luna.width/2 - width/2; y: root.height*0.66 + index*root.height*0.035; width: luna.width*(0.9 - index*0.1); height: root.height*0.008; radius: height/2; color: "#fff3b8"; opacity: 0.55 - index*0.07 } }
    Rectangle { y: root.height*0.64; width: root.width; height: 2; color: "#5ce1ff"; opacity: 0.6 }
    Text { x: root.width*0.08; y: root.height*0.62 - height; text: "MEMENTO MORI"; color: "#eaf6ff"; font.family: "Barlow Condensed"; font.italic: true; font.bold: true; font.pixelSize: root.height*0.11 }
    Rectangle { x: root.width*0.08; y: root.height*0.7; width: root.width*0.34; height: 6; color: "#14306e"
        Rectangle { height: parent.height; color: "#1e9bff"; width: parent.width*Math.min(1, root.stage/6); Behavior on width { NumberAnimation { duration: 300 } } } }
}
