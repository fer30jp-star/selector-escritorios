import QtQuick
// Puntos de imprenta que crecen hacia la esquina de abajo
Canvas {
    id: t
    property color tinta: Pal.color
    property real paso: 12
    onTintaChanged: requestPaint()
    onWidthChanged: requestPaint()
    onHeightChanged: requestPaint()
    onPaint: {
        const c = getContext("2d"); c.reset(); c.fillStyle = Pal.a(tinta, 0.3)
        for (let j = 0; j*paso < height; j++) for (let i = 0; i*paso < width+paso; i++) {
            const x = i*paso+(j%2)*paso/2, y = j*paso, r = paso*0.5*(x/width+y/height-1.05)
            if (r > 0.5) { c.beginPath(); c.arc(x, y, Math.min(r, paso*0.5), 0, 6.3); c.fill() }
        }
    }
}
