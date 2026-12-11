import QtQuick
// Espiral Uzumaki
Canvas {
    property color color: "#c8202f"
    property real turns: 3.4
    property real thick: 0.11
    onPaint: {
        const g = getContext("2d"), r = width/2; g.reset(); g.lineCap = "round"; g.strokeStyle = color; g.lineWidth = r*thick; g.beginPath()
        for (let i = 0; i <= 260; i++) { const a = i/260*Math.PI*2*turns, q = r*(1-thick)*i/260; g.lineTo(r+q*Math.cos(a), r+q*Math.sin(a)) }
        g.stroke()
    }
}
