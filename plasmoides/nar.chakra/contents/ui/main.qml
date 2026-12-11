import QtQuick
import QtQuick.Layouts
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore
import org.kde.ksysguard.sensors as Sensors

PlasmoidItem {
    id: root
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground
    preferredRepresentation: fullRepresentation
    Sensors.Sensor { id: cpuS; sensorId: "cpu/all/usage"; updateRateLimit: 1500 }
    Sensors.Sensor { id: ramS; sensorId: "memory/physical/usedPercent"; updateRateLimit: 3000 }
    readonly property real cpu: Math.max(0, Math.min(100, Number(cpuS.value) || 0))
    readonly property real ram: Math.max(0, Math.min(100, Number(ramS.value) || 0))
    // El ojo evoluciona con la carga del procesador
    readonly property int nivel: cpu > 75 ? 4 : cpu > 45 ? 3 : cpu > 20 ? 2 : 1
    fullRepresentation: Item {
        id: f
        implicitWidth: 420; implicitHeight: 200
        Item {
            width: 420; height: 200; anchors.centerIn: parent; scale: Math.min(f.width/430, f.height/206)
            Rectangle { x: 90; y: 34; width: 322; height: 132; radius: 8; color: "#e0241a12"; border.color: "#e06000"; border.width: 2 }
            Item { // Sharingan
                id: ojo
                width: 190; height: 190; y: 5
                Rectangle { anchors.fill: parent; radius: width/2; color: "#12090a"; border.color: "#f7ecd2"; border.width: 4 }
                Canvas {
                    id: iris
                    anchors.fill: parent; anchors.margins: 10
                    property int n: root.nivel
                    onNChanged: requestPaint()
                    onPaint: {
                        const g = getContext("2d"), r = width/2; g.reset(); g.translate(r, r)
                        const gr = g.createRadialGradient(0, 0, r*.1, 0, 0, r); gr.addColorStop(0, "#ff3b30"); gr.addColorStop(.75, "#c8121f"); gr.addColorStop(1, "#6d0710")
                        g.fillStyle = gr; g.beginPath(); g.arc(0, 0, r, 0, 6.3); g.fill()
                        g.fillStyle = "#12090a"
                        if (n === 4) { // Mangekyō: tres aspas
                            for (let k = 0; k < 3; k++) { g.save(); g.rotate(k*2*Math.PI/3); g.beginPath(); g.moveTo(-r*.3, -r*.08); g.bezierCurveTo(-r*.36, -r*.55, -r*.05, -r*.9, r*.5, -r*.8); g.bezierCurveTo(r*.16, -r*.62, r*.2, -r*.32, r*.3, -r*.06); g.closePath(); g.fill(); g.restore() }
                            g.beginPath(); g.arc(0, 0, r*.36, 0, 6.3); g.fill(); g.fillStyle = "#c8121f"; g.beginPath(); g.arc(0, 0, r*.15, 0, 6.3); g.fill(); return
                        }
                        g.strokeStyle = "#5a0a10"; g.lineWidth = r*.04; g.beginPath(); g.arc(0, 0, r*.6, 0, 6.3); g.stroke()
                        g.beginPath(); g.arc(0, 0, r*.2, 0, 6.3); g.fill()
                        for (let k = 0; k < n; k++) { g.save(); g.rotate(k*2*Math.PI/n); g.translate(0, -r*.6); const t = r*.17; g.beginPath(); g.arc(0, 0, t, 0, 6.3); g.fill()
                            g.beginPath(); g.moveTo(0, -t); g.bezierCurveTo(t*.9, -t*1.2, t*1.9, -t*.9, t*2.3, -t*2); g.bezierCurveTo(t*2.5, -t*.2, t*1.4, t*.9, 0, t); g.closePath(); g.fill(); g.restore() }
                    }
                }
                Timer { interval: 40; repeat: true; running: f.visible && root.cpu > 3; onTriggered: iris.rotation = (iris.rotation+0.4+root.cpu*0.11)%360 }
                Rectangle { x: 48; y: 36; width: 38; height: 22; radius: 11; rotation: -30; color: "#70ffffff" }
            }
            T { x: 204; y: 48; text: root.nivel === 4 ? "MANGEKYO" : "SHARINGAN"; font.pixelSize: 17; color: root.nivel === 4 ? "#ff5a4a" : "#ffb25e" }
            T { anchors { right: parent.right; rightMargin: 24 } y: 48; text: Math.round(root.cpu)+"%"; font.pixelSize: 17 }
            T { x: 204; y: 84; text: "CHAKRA"; font.pixelSize: 17; color: "#7fd0ff" }
            T { anchors { right: parent.right; rightMargin: 24 } y: 84; text: Math.round(100-root.ram)+"%"; font.pixelSize: 17; color: "#7fd0ff" }
            Rectangle { x: 204; y: 116; width: 192; height: 24; radius: 12; color: "#0d1420"; border.color: "#7fd0ff"; border.width: 2
                Rectangle { x: 3; y: 3; height: 18; radius: 9; width: Math.max(18, 186*(100-root.ram)/100); Behavior on width { NumberAnimation { duration: 600 } }
                    gradient: Gradient { orientation: Gradient.Horizontal; GradientStop { position: 0; color: "#1b6fc9" } GradientStop { position: 1; color: "#8fe3ff" } } } }
        }
    }
}
