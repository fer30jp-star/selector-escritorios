import QtQuick
// Marco de widget: tarjeta oscura translúcida
Item {
    id: m
    property string titulo: ""
    property bool visibleMarco: true
    property color acento: "#3f8cff"
    property real opacidad: 1
    default property alias contenido: caja.data
    Rectangle { visible: m.visibleMarco; opacity: m.opacidad*0.86; anchors.fill: parent; anchors.margins: 4; radius: 18; color: "#12141a"; border.color: "#33ffffff"; border.width: 1 }
    T { visible: m.visibleMarco && m.titulo; x: 26; y: 18; text: m.titulo; font.pixelSize: 15; color: m.acento }
    Item { id: caja; anchors { fill: parent; leftMargin: 26; rightMargin: 26; topMargin: 46; bottomMargin: 24 } }
}
