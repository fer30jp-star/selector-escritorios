import QtQuick
import QtQuick.Layouts
import org.kde.plasma.plasmoid
import org.kde.kirigami as Kirigami

PlasmoidItem {
    id: root
    preferredRepresentation: compactRepresentation
    property date now: new Date()
    property int mes: now.getMonth()
    property int anio: now.getFullYear()
    property string sel: plazos.clave(now)
    Timer { interval: 1000; running: true; repeat: true; onTriggered: root.now = new Date() }
    Plazos { id: plazos }
    readonly property var dias: ["DOM","LUN","MAR","MIÉ","JUE","VIE","SÁB"]
    readonly property var meses: ["ENERO","FEBRERO","MARZO","ABRIL","MAYO","JUNIO","JULIO","AGOSTO","SEPTIEMBRE","OCTUBRE","NOVIEMBRE","DICIEMBRE"]
    readonly property string hoy: plazos.clave(now)
    function mover(n) { const d = new Date(anio, mes+n, 1); mes = d.getMonth(); anio = d.getFullYear() }
    function alHoy() { mes = now.getMonth(); anio = now.getFullYear(); sel = hoy }
    onExpandedChanged: if (root.expanded) { alHoy(); plazos.cargar() }
    toolTipMainText: Qt.formatDate(now, "dddd d 'de' MMMM")
    toolTipSubText: plazos.proximo ? "Faltan " + plazos.faltan(plazos.proximo) + " días: " + plazos.datos[plazos.proximo] : ""

    compactRepresentation: MouseArea {
        id: cr
        hoverEnabled: true
        Layout.minimumWidth: fila.width+14; Layout.preferredWidth: fila.width+14
        onClicked: root.expanded = !root.expanded
        Row {
            id: fila
            anchors.centerIn: parent; spacing: -3
            Skew { width: fd.implicitWidth+26; height: cr.height*0.8; slant: 9; color: cr.containsMouse ? "#e60012" : "#f6f4ef"
                T { id: fd; anchors.centerIn: parent; text: (root.now.getMonth()+1)+"/"+root.now.getDate(); font.pixelSize: cr.height*0.56; color: cr.containsMouse ? "#f6f4ef" : "#0b0b0b" } }
            Skew { width: dd.implicitWidth+22; height: cr.height*0.8; slant: 9; color: "#e60012"; border: "#f6f4ef"; borderWidth: 1.5
                T { id: dd; anchors.centerIn: parent; text: root.dias[root.now.getDay()]; font.pixelSize: cr.height*0.42 } }
            Item { width: hh.implicitWidth+20; height: cr.height*0.8
                T { id: hh; anchors.centerIn: parent; text: Qt.formatTime(root.now, "h:mm:ss AP"); font.pixelSize: cr.height*0.46 } }
        }
    }

    fullRepresentation: Item {
        id: pop
        Layout.preferredWidth: 600; Layout.preferredHeight: 600; Layout.minimumWidth: 600; Layout.minimumHeight: 600; Layout.maximumWidth: 600; Layout.maximumHeight: 600
        clip: true
        Rectangle { anchors.fill: parent; color: "#101010" }
        Canvas { // fondo rojo rasgado con trama
            anchors.fill: parent
            onPaint: {
                const c = getContext("2d"), w = width, h = height; c.reset()
                const P = (col, pts) => { c.fillStyle = col; c.beginPath(); pts.forEach((p, i) => i ? c.lineTo(p[0]*w, p[1]*h) : c.moveTo(p[0]*w, p[1]*h)); c.closePath(); c.fill() }
                P("#e60012", [[0,0],[1,0],[1,.2],[0,.3]]); P("#f6f4ef", [[0,.3],[1,.2],[1,.212],[0,.315]])
                P("#8f000c", [[.55,0],[1,0],[1,.2],[.72,.228]])
                c.fillStyle = "rgba(0,0,0,.35)"
                for (let j = 0; j < 14; j++) for (let i = 0; i < 46; i++) { const r = 4*(1-j/14); c.beginPath(); c.arc(i*13.5+(j%2)*6.7, j*9, r*(i/46), 0, 6.3); c.fill() }
                c.fillStyle = "rgba(230,0,18,.25)"
                for (let j = 0; j < 22; j++) for (let i = 0; i < 46; i++) { const r = 4*(j/22)*(i/46); if (r > .5) { c.beginPath(); c.arc(i*13.5+(j%2)*6.7, h-(22-j)*9, r, 0, 6.3); c.fill() } }
            }
        }
        T { id: num; x: 22; y: -30; rotation: -6; text: root.mes+1; font.pixelSize: 168; style: Text.Outline; styleColor: "#0b0b0b" }
        Skew { x: num.x+num.width+12; y: 30; rotation: -5; width: mt.implicitWidth+54; height: 56; slant: 16; color: "#0b0b0b"; border: "#f6f4ef"; borderWidth: 4
            T { id: mt; anchors.centerIn: parent; text: root.meses[root.mes]; font.pixelSize: 34 } }
        T { x: num.x+num.width+46; y: 92; rotation: -5; text: root.anio; font.pixelSize: 30; color: "#0b0b0b" }
        Row {
            x: 440; y: 24; spacing: 4; rotation: -5
            Repeater {
                model: [["◀", -1], ["HOY", 0], ["▶", 1]]
                Item { id: nb; required property var modelData; width: modelData[1] ? 38 : 60; height: 34
                    Skew { anchors.fill: parent; slant: 8; color: nm.containsMouse ? "#f6f4ef" : "#0b0b0b"; border: "#f6f4ef"; borderWidth: 2 }
                    T { anchors.centerIn: parent; text: nb.modelData[0]; font.pixelSize: 17; color: nm.containsMouse ? "#e60012" : "#f6f4ef" }
                    MouseArea { id: nm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: nb.modelData[1] ? root.mover(nb.modelData[1]) : root.alHoy() } }
            }
        }
        WheelHandler { onWheel: e => root.mover(e.angleDelta.y > 0 ? -1 : 1) }
        Item {
            id: cal
            x: 24; y: 196; width: 552; height: 322
            readonly property int inicio: new Date(root.anio, root.mes, 1).getDay()
            readonly property int total: new Date(root.anio, root.mes+1, 0).getDate()
            readonly property int filas: Math.ceil((inicio+total)/7)
            readonly property real cw: width/7
            readonly property real ch: (height-32)/filas
            Repeater {
                model: 7
                Skew { required property int index; x: index*cal.cw+4; width: cal.cw-8; height: 26; slant: 8; color: index === 0 ? "#e60012" : index === 6 ? "#1f5fd0" : "#f6f4ef"
                    T { anchors.centerIn: parent; text: root.dias[parent.index]; font.pixelSize: 16; color: parent.index === 0 || parent.index === 6 ? "#f6f4ef" : "#0b0b0b" } }
            }
            Repeater {
                model: cal.total
                Item {
                    id: d
                    required property int index
                    readonly property int pos: cal.inicio+index
                    readonly property string k: plazos.clave(new Date(root.anio, root.mes, index+1))
                    readonly property bool esHoy: k === root.hoy
                    readonly property bool pasado: k < root.hoy
                    readonly property string aviso: plazos.datos[k] || ""
                    x: (pos%7)*cal.cw; y: 32+Math.floor(pos/7)*cal.ch; width: cal.cw; height: cal.ch; z: esHoy ? 3 : dm.containsMouse ? 2 : 0
                    Skew { anchors.fill: parent; anchors.margins: 3; slant: 10; color: dm.containsMouse ? "#f6f4ef" : d.k === root.sel ? "#3a3a3a" : "#e6161616"; border: d.aviso ? "#ffcf3f" : d.k === root.sel ? "#f6f4ef" : "#3a3a3a"; borderWidth: d.aviso || d.k === root.sel ? 2.5 : 1 }
                    // estrella de «hoy»
                    Canvas { visible: d.esHoy; anchors.centerIn: parent; width: Math.max(parent.width, parent.height)*1.25; height: width; rotation: -12
                        onPaint: { const c = getContext("2d"), s = width/2; c.reset(); const st = (r, col) => { c.fillStyle = col; c.beginPath(); for (let i = 0; i < 10; i++) { const a = -Math.PI/2+i*Math.PI/5, q = i%2 ? r*.55 : r; c.lineTo(s+q*Math.cos(a), s+q*Math.sin(a)) } c.closePath(); c.fill() }; st(s, "#f6f4ef"); st(s*.86, "#e60012") }
                        SequentialAnimation on scale { running: root.expanded && d.esHoy; loops: Animation.Infinite; NumberAnimation { to: 1.08; duration: 450; easing.type: Easing.OutQuad } NumberAnimation { to: 1; duration: 450; easing.type: Easing.InQuad } } }
                    T { anchors.centerIn: parent; text: d.index+1; font.pixelSize: d.esHoy ? 26 : 24; color: dm.containsMouse && !d.esHoy ? "#e60012" : d.esHoy ? "#f6f4ef" : d.pasado ? "#77736e" : d.pos%7 === 0 ? "#ff4a58" : d.pos%7 === 6 ? "#6ea0ff" : "#f6f4ef" }
                    Rectangle { visible: d.pasado; anchors.centerIn: parent; width: parent.width*0.6; height: 3; rotation: -24; color: "#8f000c"; antialiasing: true }
                    T { visible: d.aviso !== "" && !d.esHoy; x: 8; y: 2; text: "★"; font.pixelSize: 13; color: "#ffcf3f" }
                    MouseArea { id: dm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { root.sel = d.k; nota.text = d.aviso; nota.forceActiveFocus() } }
                }
            }
        }
        // plazo, como los del juego
        Item {
            x: 14; y: 526; width: 572; height: 64; rotation: -1.2
            readonly property int f: plazos.faltan(root.sel)
            id: pie
            Skew { anchors.fill: parent; slant: 14; color: "#0b0b0b"; border: "#f6f4ef"; borderWidth: 3; shadow: "#e60012"; shadowOffset: 5 }
            T { id: sd; x: 26; anchors.verticalCenter: parent.verticalCenter; text: { const p = root.sel.split("-"); return Number(p[1])+"/"+Number(p[2]) } font.pixelSize: 34 }
            TextInput { id: nota; anchors { left: sd.right; leftMargin: 16; right: fl.left; rightMargin: 8; verticalCenter: parent.verticalCenter } clip: true; color: "#f6f4ef"; selectionColor: "#e60012"; font.family: "Bebas Neue"; font.pixelSize: 22; maximumLength: 60
                text: plazos.datos[root.sel] || ""
                onAccepted: plazos.poner(root.sel, text.trim())
                T { visible: !nota.text && !nota.activeFocus; text: "ESCRIBE UN PLAZO Y PULSA ENTER"; font: nota.font; color: "#9a9590" } }
            Skew { id: fl; anchors { right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter } width: ft.implicitWidth+32; height: 42; slant: 10; color: "#e60012"
                T { id: ft; anchors.centerIn: parent; text: pie.f === 0 ? "ES HOY" : pie.f < 0 ? "YA PASÓ" : pie.f === 1 ? "FALTA 1 DÍA" : "FALTAN " + pie.f + " DÍAS"; font.pixelSize: 19 } }
        }
    }
}
