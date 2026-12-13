import QtQuick
// Chapa redonda con el emblema, para la barra y las tarjetas
Item {
    id: h
    property var capas: []
    property color fondo: Pal.color
    property color filo: Pal.papel
    property color tinta: Pal.papel
    readonly property real l: Math.min(width, height)
    Rectangle { anchors.centerIn: parent; width: h.l; height: h.l; radius: h.l/2; color: Pal.negro
        Rectangle { anchors.fill: parent; anchors.margins: h.l*0.03; radius: width/2; color: h.filo }
        Rectangle { anchors.fill: parent; anchors.margins: h.l*0.09; radius: width/2; color: h.fondo }
        Emblema { anchors.centerIn: parent; width: h.l*0.58; height: width; capas: h.capas; tinta: h.tinta } }
}
