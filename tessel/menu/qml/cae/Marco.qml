import QtQuick
// Marco de widget: placa de cristal
Item {
    id: m
    property string titulo: ""
    property bool visibleMarco: true
    property color acento: Pal.primario
    property real opacidad: 1
    default property alias contenido: caja.data
    Vidrio { visible: m.visibleMarco; opacity: m.opacidad; anchors.fill: parent; anchors.margins: 4 }
    T { visible: m.visibleMarco && m.titulo; x: 26; y: 18; text: m.titulo; font.pixelSize: 15; font.weight: Font.DemiBold; color: m.acento }
    Item { id: caja; anchors { fill: parent; leftMargin: 26; rightMargin: 26; topMargin: 46; bottomMargin: 24 } }
}
