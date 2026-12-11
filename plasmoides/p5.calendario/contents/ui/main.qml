import QtQuick
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore

PlasmoidItem {
    id: root
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground
    preferredRepresentation: fullRepresentation
    property date now: new Date()
    Timer { interval: 1000; running: true; repeat: true; onTriggered: root.now = new Date() }
    readonly property int hour: now.getHours()
    readonly property string part: hour<6 ? "MADRUGADA" : hour<12 ? "MAÑANA" : hour<15 ? "MEDIODÍA" : hour<19 ? "TARDE" : "NOCHE"
    readonly property bool dark: hour<6 || hour>=19
    readonly property var days: ["DOM","LUN","MAR","MIÉ","JUE","VIE","SÁB"]
    function p(n) { return (n<10?"0":"")+n }
    fullRepresentation: Item {
        id: f
        implicitWidth: 520; implicitHeight: 250
        // Unidad de diseño: el dibujo mide 520x250
        Item {
            width: 520; height: 250; anchors.centerIn: parent; rotation: -6
            scale: Math.min(f.width/540, f.height/290)
            Skew { x: 0; y: 92; width: 505; height: 62; color: "#e60012"; slant: 44; shadow: "#0b0b0b"; shadowOffset: 8 }
            // fecha enorme con contorno
            Text { renderType: Text.CurveRendering; id: d; x: 18; y: -14; text: (root.now.getMonth()+1)+"/"+root.now.getDate(); font.family: "Anton"; font.pixelSize: 150; color: "#f6f4ef"; style: Text.Outline; styleColor: "#0b0b0b" }
            Skew { x: d.x+d.width+16; y: 40; width: 128; height: 72; color: "#0b0b0b"; border: "#f6f4ef"; borderWidth: 4; slant: 18; rotation: 4
                Text { renderType: Text.CurveRendering; anchors.centerIn: parent; text: root.days[root.now.getDay()]; font.family: "Anton"; font.pixelSize: 46; color: root.now.getDay()===0 ? "#ff1f3d" : "#f6f4ef" } }
            // luna o sol
            Item { x: 440; y: -4; width: 64; height: 64
                Rectangle { anchors.fill: parent; radius: 32; color: root.dark ? "#ffcf3f" : "#f6f4ef"; border.color: "#0b0b0b"; border.width: 4 }
                Rectangle { visible: root.dark; x: 20; y: -4; width: 52; height: 52; radius: 26; color: "#0b0b0b" } }
            Skew { x: 30; y: 168; width: 250; height: 50; color: "#f6f4ef"; border: "#0b0b0b"; borderWidth: 4; slant: 16
                Text { renderType: Text.CurveRendering; anchors.centerIn: parent; text: root.part; font.family: "Anton"; font.pixelSize: 32; color: "#0b0b0b" } }
            Skew { x: 272; y: 160; width: 190; height: 62; color: "#0b0b0b"; border: "#f6f4ef"; borderWidth: 3; slant: 18; rotation: 2
                Text { renderType: Text.CurveRendering; anchors.centerIn: parent; text: Qt.formatTime(root.now, "h:mm AP"); font.family: "Anton"; font.pixelSize: 38; color: "#f6f4ef" } }
        }
    }
}
