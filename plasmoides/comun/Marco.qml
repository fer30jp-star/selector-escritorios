import QtQuick
// Marco de widget: placa inclinada negra con pestaña roja
Item {
    id: m
    property string titulo: ""
    property bool visibleMarco: true
    property color acento: "#e60012"
    property real opacidad: 1
    default property alias contenido: caja.data
    Skew { visible: m.visibleMarco; opacity: m.opacidad; anchors.fill: parent; anchors.margins: 6; anchors.topMargin: 16; slant: 16; color: "#0b0b0b"; border: "#f6f4ef"; borderWidth: 3; shadow: m.acento; shadowOffset: 7 }
    Skew { visible: m.visibleMarco && m.titulo; x: 26; y: 0; rotation: -2; z: 2; width: tt.implicitWidth+44; height: 34; slant: 10; color: m.acento; border: "#f6f4ef"; borderWidth: 2
        T { id: tt; anchors.centerIn: parent; text: m.titulo; font.pixelSize: 19 } }
    Item { id: caja; anchors { fill: parent; leftMargin: 30; rightMargin: 30; topMargin: 44; bottomMargin: 22 } }
}
