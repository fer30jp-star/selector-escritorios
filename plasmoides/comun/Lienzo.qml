import QtQuick
// Dibujo de tamaño fijo (w x h) que se ajusta al espacio del widget: al agrandarlo, todo crece
Item {
    id: l
    property real w: 400
    property real h: 300
    readonly property real s: Math.min(width/w, height/h)
    default property alias contenido: c.data
    implicitWidth: w; implicitHeight: h
    Item { id: c; width: l.w; height: l.h; anchors.centerIn: parent; scale: l.s }
}
