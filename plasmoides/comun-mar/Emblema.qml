import QtQuick
// Dibuja el emblema de un héroe: capas que suman («+») o recortan («-»), en un lienzo de 100x100
Canvas {
    id: e
    property var capas: []
    property color tinta: Pal.papel
    onCapasChanged: requestPaint()
    onTintaChanged: requestPaint()
    onWidthChanged: requestPaint()
    onHeightChanged: requestPaint()
    onPaint: {
        const c = getContext("2d"), k = Math.min(width, height)/100; c.reset()
        c.translate((width-100*k)/2, (height-100*k)/2); c.scale(k, k)
        c.fillRule = Qt.OddEvenFill; c.fillStyle = tinta
        for (const [que, trazo] of capas || []) { c.globalCompositeOperation = que === "-" ? "destination-out" : "source-over"; c.beginPath(); c.path = trazo; c.fill() }
    }
}
