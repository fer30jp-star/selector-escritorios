import QtQuick
// Marco de widget: pergamino de tinta con varillas de madera
Item {
    id: m
    property string titulo: ""
    property bool visibleMarco: true
    property color acento: "#ff7a00"
    property real opacidad: 1
    default property alias contenido: caja.data
    Item {
        anchors.fill: parent; visible: m.visibleMarco
        Rectangle { opacity: m.opacidad; anchors.fill: parent; anchors.margins: 10; color: "#f0241a12"; border.color: m.acento; border.width: 2 }
        Repeater { model: 2
            Item { id: v; required property int index; y: index ? parent.height-height : 0; width: parent.width; height: 20
                Rectangle { anchors.fill: parent; anchors.leftMargin: 6; anchors.rightMargin: 6; border.color: "#3a1d0e"; gradient: Gradient { GradientStop { position: 0; color: "#6b3a1e" } GradientStop { position: 0.3; color: "#b0703f" } GradientStop { position: 1; color: "#3a1d0e" } } }
                Repeater { model: 2; Rectangle { required property int index; x: index ? v.width-width : 0; width: 10; height: 20; radius: 3; color: "#d9a441" } } } }
        T { visible: m.titulo; anchors.horizontalCenter: parent.horizontalCenter; y: 25; text: m.titulo; font.pixelSize: 16; color: m.acento }
    }
    Item { id: caja; anchors { fill: parent; leftMargin: 28; rightMargin: 28; topMargin: 50; bottomMargin: 30 } }
}
