import QtQuick
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore

PlasmoidItem {
    id: root
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground
    preferredRepresentation: fullRepresentation
    property date now: new Date()
    Timer { interval: 1000; running: true; repeat: true; onTriggered: root.now = new Date() }
    readonly property var dias: ["DOMINGO","LUNES","MARTES","MIÉRCOLES","JUEVES","VIERNES","SÁBADO"]
    readonly property var meses: ["ENERO","FEBRERO","MARZO","ABRIL","MAYO","JUNIO","JULIO","AGOSTO","SEPTIEMBRE","OCTUBRE","NOVIEMBRE","DICIEMBRE"]
    fullRepresentation: Item {
        id: f
        implicitWidth: 200; implicitHeight: 440
        Item {
            width: 200; height: 440; anchors.centerIn: parent; scale: Math.min(f.width/210, f.height/450)
            Canvas { width: 200; height: 34; onPaint: { const g = getContext("2d"); g.reset(); g.strokeStyle = "#c8202f"; g.lineWidth = 3; g.beginPath(); g.moveTo(40, 34); g.lineTo(100, 4); g.lineTo(160, 34); g.stroke() } }
            Pergamino {
                y: 26; width: 200; height: 410; varilla: 20
                Rectangle { anchors.fill: parent; anchors.margins: 10; color: "transparent"; border.color: "#b89a63"; border.width: 1 }
                T { anchors.horizontalCenter: parent.horizontalCenter; y: 10; text: "日月火水木金土"[root.now.getDay()]; font.family: "Yuji Boku"; font.pixelSize: 132; color: root.now.getDay() === 0 ? "#c8202f" : "#241a12" }
                T { anchors.horizontalCenter: parent.horizontalCenter; y: 196; text: root.dias[root.now.getDay()]; font.pixelSize: 19; color: "#8a3a00" }
                T { anchors.horizontalCenter: parent.horizontalCenter; y: 222; text: root.now.getDate(); font.pixelSize: 58; color: "#241a12" }
                T { anchors.horizontalCenter: parent.horizontalCenter; y: 298; text: root.meses[root.now.getMonth()]; font.pixelSize: 17; color: "#8a3a00" }
                T { anchors.horizontalCenter: parent.horizontalCenter; y: 330; text: Qt.formatTime(root.now, "h:mm AP"); font.pixelSize: 25; color: "#241a12" }
                Rectangle { x: 122; y: 160; width: 30; height: 30; radius: 3; rotation: -5; color: "#c8202f"; T { anchors.centerIn: parent; text: "忍"; font.family: "Yuji Boku"; font.pixelSize: 23 } }
            }
        }
    }
}
