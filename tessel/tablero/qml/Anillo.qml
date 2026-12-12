import QtQuick
// Arco de progreso con el valor en medio
Item {
    id: a
    property real valor: 0
    property color color: Pal.primario
    property string nombre
    property string pie
    Behavior on valor { NumberAnimation { duration: 600; easing.type: Easing.OutCubic } }
    onValorChanged: cv.requestPaint()
    onColorChanged: cv.requestPaint()
    Canvas { id: cv; anchors.fill: parent
        onPaint: { const g = getContext("2d"), r = Math.min(width, height)/2-9, i = Math.PI*.75, t = Math.PI*1.5, v = Math.max(.02, Math.min(1, a.valor/100)), sep = .13; g.reset(); g.translate(width/2, height/2); g.lineCap = "round"; g.lineWidth = 11
            g.strokeStyle = a.color; g.beginPath(); g.arc(0, 0, r, i, i+t*v); g.stroke()
            if (t*v+2*sep < t) { g.strokeStyle = Pal.trazo; g.beginPath(); g.arc(0, 0, r, i+t*v+2*sep, i+t); g.stroke() } } }
    Column { anchors.centerIn: parent; spacing: 0
        T { anchors.horizontalCenter: parent.horizontalCenter; text: Math.round(a.valor)+"%"; font.pixelSize: a.width*0.19; font.weight: Font.DemiBold }
        T { anchors.horizontalCenter: parent.horizontalCenter; text: a.nombre; font.pixelSize: a.width*0.095; color: a.color }
        T { visible: text !== ""; anchors.horizontalCenter: parent.horizontalCenter; text: a.pie; font.pixelSize: a.width*0.085; color: Pal.suave } }
}
