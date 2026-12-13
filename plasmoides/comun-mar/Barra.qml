import QtQuick
// Medidor de cómic: caja de filo claro con relleno a rayas
Item {
    id: b
    property real valor: 0
    property color colorBarra: Pal.color
    implicitHeight: 20
    Rectangle { anchors.fill: parent; color: Pal.placa; border.color: Pal.papel; border.width: 2
        Rectangle { x: 4; y: 4; height: parent.height-8; width: Math.max(4, (b.width-8)*Math.min(100, b.valor)/100); color: b.colorBarra; clip: true; Behavior on width { NumberAnimation { duration: 500; easing.type: Easing.OutCubic } }
            Row { spacing: 10; Repeater { model: Math.ceil(b.width/18); Rectangle { width: 8; height: b.height*2; y: -b.height/2; rotation: 25; color: "#28000000"; antialiasing: true } } } } }
}
