import QtQuick
// Marco de widget: placa de cristal azul de medianoche, filo cian y pestaña blanca inclinada
Item {
    id: m
    property string titulo: ""
    property bool visibleMarco: true
    property color acento: "#1e9bff"
    property real opacidad: 1
    default property alias contenido: caja.data
    Item { visible: m.visibleMarco; opacity: m.opacidad; anchors.fill: parent; anchors.margins: 6; anchors.topMargin: 16
        Skew { anchors.fill: parent; slant: 12; color: "#d906102a"; border: m.acento; borderWidth: 2; shadow: "#5005204f"; shadowOffset: 6 }
        // reflejo de agua arriba
        Rectangle { x: 14; y: 2; width: parent.width-34; height: parent.height*0.35; opacity: 0.18; gradient: Gradient { GradientStop { position: 0; color: "#9fdcff" } GradientStop { position: 1; color: "transparent" } } } }
    Skew { visible: m.visibleMarco && m.titulo; x: 22; y: 0; z: 2; width: tt.implicitWidth+40; height: 32; slant: 10; color: "#eaf6ff"; shadow: m.acento; shadowOffset: 4
        T { id: tt; anchors.centerIn: parent; text: m.titulo; font.pixelSize: 19; color: "#06102a" } }
    Item { id: caja; anchors { fill: parent; leftMargin: 30; rightMargin: 30; topMargin: 44; bottomMargin: 22 } }
}
