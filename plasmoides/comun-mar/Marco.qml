import QtQuick
// Marco de widget: viñeta de cómic, con trama de puntos y cartela
Item {
    id: m
    property string titulo: ""
    property bool visibleMarco: true
    property color acento: Pal.color
    property real opacidad: 1
    default property alias contenido: caja.data
    Item { visible: m.visibleMarco; opacity: m.opacidad; anchors { fill: parent; margins: 6; topMargin: 16 }
        Rectangle { x: 7; y: 7; width: parent.width; height: parent.height; color: m.acento }
        Rectangle { anchors.fill: parent; color: Pal.negro; border.color: Pal.papel; border.width: 3 }
        Trama { anchors.fill: parent; anchors.margins: 4; tinta: m.acento } }
    Rectangle { visible: m.visibleMarco && m.titulo; x: 18; y: 2; z: 2; width: tt.implicitWidth+28; height: 32; color: Pal.segundo; border.color: Pal.negro; border.width: 3
        T { id: tt; anchors.centerIn: parent; text: m.titulo; font.pixelSize: 20; color: Pal.negro } }
    Item { id: caja; anchors { fill: parent; leftMargin: 26; rightMargin: 26; topMargin: 44; bottomMargin: 22 } }
}
