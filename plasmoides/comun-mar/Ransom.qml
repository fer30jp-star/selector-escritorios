import QtQuick
// Título de cómic: letra con filo y sombra de imprenta
Item {
    id: r
    property string text: ""
    property real size: 60
    implicitWidth: t.implicitWidth+size*0.3; implicitHeight: size*1.3
    width: implicitWidth; height: implicitHeight
    T { x: t.x+r.size*0.06; y: t.y+r.size*0.06; text: r.text; font.pixelSize: r.size; color: Pal.segundo; style: Text.Outline; styleColor: Pal.negro }
    T { id: t; anchors.centerIn: parent; text: r.text; font.pixelSize: r.size; style: Text.Outline; styleColor: Pal.negro }
}
