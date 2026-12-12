import QtQuick
Rectangle {
    id: root
    property int stage
    color: "#ff7a00"
    Canvas {
        id: c
        anchors.centerIn: parent; width: root.height*0.6; height: width
        onPaint: {
            const g = getContext("2d"), r = width/2; g.reset(); g.lineCap = "round"
            g.fillStyle = "#f7ecd2"; g.beginPath(); g.arc(r, r, r, 0, 7); g.fill()
            g.strokeStyle = "#c8202f"; g.lineWidth = r*0.13; g.beginPath()
            for (let i = 0; i <= 300; i++) { const a = i/300*Math.PI*7, q = r*0.86*i/300; g.lineTo(r+q*Math.cos(a), r+q*Math.sin(a)) }
            g.stroke()
        }
        RotationAnimator on rotation { from: 0; to: 360; duration: 2600; loops: Animation.Infinite }
    }
    Text { anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: root.height*0.05 } text: ["忍", "忍", "忍法", "忍法", "忍法 起動", "忍法 起動", "準備完了"][Math.min(6, root.stage)]; font.family: "Yuji Boku"; font.pixelSize: root.height*0.07; color: "#241a12" }
}
