import QtQuick
import QtQuick.Controls as QQC
import QtQuick.Layouts
import org.kde.plasma.plasmoid
import org.kde.plasma.private.kicker as Kicker
import org.kde.kirigami as Kirigami

PlasmoidItem {
    id: root
    preferredRepresentation: fullRepresentation
    activationTogglesExpanded: false
    toolTipMainText: "Juegos"
    Plasmoid.onActivated: toggle()
    function toggle() { datos.load(); if (dash.item) dash.item.toggle(); else dash.active = true }
    Juegos { id: datos; Component.onCompleted: load() }

    fullRepresentation: MouseArea {
        id: btn
        hoverEnabled: true
        Layout.minimumWidth: height; Layout.preferredWidth: height
        onClicked: root.toggle()
        Image { anchors.fill: parent; anchors.margins: 1; source: "icono.svg"; sourceSize: Qt.size(96,96); fillMode: Image.PreserveAspectFit; scale: btn.containsMouse ? 1.15 : 1; rotation: btn.containsMouse ? -10 : 0; Behavior on scale { NumberAnimation { duration: 90 } } }
    }
    Loader { id: dash; active: false; sourceComponent: dashC; onLoaded: item.toggle() }
    Component {
        id: dashC
        Kicker.DashboardWindow {
            id: win
            backgroundColor: "#00000000"
            visualParent: root
            keyEventProxy: keys
            property int sel: 0
            property bool enRejilla: false
            readonly property var fuentes: [{id: "recientes", name: "Recientes"}, {id: "todos", name: "Todos"}].concat(datos.sources)
            readonly property string fuente: (fuentes[sel] || fuentes[0]).id
            readonly property var lista: datos.query(fuente, keys.text)
            readonly property var lanzador: keys.text ? null : datos.launcherDe(fuente)
            onVisibleChanged: if (visible) { sel = 0; enRejilla = false; keys.text = ""; intro.restart() }
            onActiveChanged: if (!active && visible) close()
            onKeyEscapePressed: back()
            onListaChanged: grid.currentIndex = 0
            function back() { if (keys.text) keys.text = ""; else if (enRejilla) enRejilla = false; else close() }
            function jugar(i) { if (lista[i]) { datos.launch(lista[i].id); close() } }
            function tienda() { if (lanzador) { datos.launch(lanzador.id); close() } }
            mainItem: Item {
                id: scr
                anchors.fill: parent
                readonly property real u: Math.min(height/1080, width/1920)
                property real slide: 0
                NumberAnimation { id: intro; target: scr; property: "slide"; from: 1; to: 0; duration: 260; easing.type: Easing.OutBack }
                TextInput {
                    id: keys
                    width: 1; height: 1; opacity: 0; focus: true
                    onTextChanged: if (text) win.enRejilla = true
                    Keys.onPressed: e => {
                        const n = win.fuentes.length
                        e.accepted = true
                        if (e.key === Qt.Key_Escape) win.back()
                        else if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter) { if (win.enRejilla || !win.lista.length) { if (win.lista.length) win.jugar(grid.currentIndex); else win.tienda() } else win.enRejilla = true }
                        else if (e.key === Qt.Key_Down) { if (win.enRejilla) grid.moveCurrentIndexDown(); else win.sel = (win.sel+1)%n }
                        else if (e.key === Qt.Key_Up) { if (win.enRejilla) grid.moveCurrentIndexUp(); else win.sel = (win.sel+n-1)%n }
                        else if (e.key === Qt.Key_Right) { if (win.enRejilla) grid.moveCurrentIndexRight(); else if (win.lista.length) win.enRejilla = true }
                        else if (e.key === Qt.Key_Left) { if (win.enRejilla && grid.currentIndex % grid.cols === 0 && !text) win.enRejilla = false; else if (win.enRejilla) grid.moveCurrentIndexLeft() }
                        else if (e.key === Qt.Key_Tab) { win.sel = (win.sel+1)%n }
                        else e.accepted = false
                    }
                }
                MouseArea { anchors.fill: parent; onClicked: win.close() }
                Rectangle { anchors.fill: parent; color: "#e0080808" }
                Canvas {
                    anchors.fill: parent
                    transform: Translate { x: scr.slide*scr.width*0.4 }
                    onPaint: {
                        const c = getContext("2d"), w = width, h = height; c.reset()
                        const P = (col, pts) => { c.fillStyle = col; c.beginPath(); pts.forEach((p, i) => i ? c.lineTo(p[0]*w, p[1]*h) : c.moveTo(p[0]*w, p[1]*h)); c.closePath(); c.fill() }
                        P("#e60012", [[0,0],[1,0],[1,.17],[0,.1]]); P("#f6f4ef", [[0,.1],[1,.17],[1,.182],[0,.107]])
                        P("#8f000c", [[.62,0],[1,0],[1,.17],[.7,.149]])
                        P("#e60012", [[0,1],[0,.955],[.16,1]]); P("#f6f4ef", [[0,.947],[0,.955],[.16,1],[.185,1]])
                        c.fillStyle = "rgba(230,0,18,.35)"
                        for (let j = 0; j < 30; j++) for (let i = 0; i < 30; i++) { const r = 8*scr.u*(j/30)*(1-i/30); if (r > .8) { c.beginPath(); c.arc(w-i*w*.013-(j%2)*w*.0065, h*.45+j*h*.0185, r, 0, 6.3); c.fill() } }
                    }
                }
                Ransom { x: 60*scr.u; y: 26*scr.u; size: 72*scr.u; text: "ELIGE TU JUEGO"; rotation: 3; transform: Translate { x: -scr.slide*600 } }
                Skew { x: parent.width*0.6; y: 52*scr.u; width: 640*scr.u; height: 62*scr.u; slant: 18*scr.u; rotation: 2; color: "#0b0b0b"; border: "#f6f4ef"; borderWidth: 4*scr.u
                    T { anchors.fill: parent; anchors.leftMargin: 34*scr.u; anchors.rightMargin: 30*scr.u; verticalAlignment: Text.AlignVCenter; elide: Text.ElideLeft; text: keys.text ? keys.text.toUpperCase()+"_" : "ESCRIBE PARA BUSCAR"; font.pixelSize: 32*scr.u; color: keys.text ? "#f6f4ef" : "#9a9590" } }
                // fuentes
                Column {
                    x: 40*scr.u - scr.slide*500; y: 205*scr.u; spacing: 2*scr.u
                    Repeater {
                        model: win.fuentes
                        Item {
                            id: f
                            required property int index
                            required property var modelData
                            readonly property bool cur: win.sel === index && !keys.text
                            width: 430*scr.u; height: Math.min(80, 760/win.fuentes.length)*scr.u
                            rotation: index % 2 ? -2 : -4
                            x: (cur ? 34 : (index % 3)*10)*scr.u
                            Behavior on x { NumberAnimation { duration: 110; easing.type: Easing.OutBack } }
                            Skew { visible: f.cur; width: ft.implicitWidth+110*scr.u; anchors { top: parent.top; bottom: parent.bottom; margins: 4*scr.u } slant: 24*scr.u; color: win.enRejilla ? "#e60012" : "#f6f4ef"; shadow: win.enRejilla ? "#f6f4ef" : "#e60012"; shadowOffset: 7*scr.u }
                            T { id: ft; x: 34*scr.u; anchors.verticalCenter: parent.verticalCenter; text: f.modelData.name.toUpperCase(); font.pixelSize: (f.cur ? 46 : 40)*scr.u; color: f.cur && !win.enRejilla ? "#e60012" : "#f6f4ef" }
                            T { x: ft.x+ft.width+14*scr.u; anchors.baseline: ft.baseline; text: f.modelData.count || ""; font.family: "Bebas Neue"; font.pixelSize: 26*scr.u; color: f.cur && !win.enRejilla ? "#0b0b0b" : "#ff4a58" }
                            MouseArea { anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { keys.text = ""; win.sel = f.index; win.enRejilla = false } }
                        }
                    }
                }
                // juegos
                GridView {
                    id: grid
                    readonly property int cols: 6
                    anchors { left: parent.left; right: parent.right; top: parent.top; bottom: parent.bottom; leftMargin: 500*scr.u; rightMargin: 60*scr.u; topMargin: 220*scr.u; bottomMargin: 84*scr.u }
                    clip: true; cellWidth: Math.floor(width/cols); cellHeight: cellWidth*1.5
                    model: win.lista; keyNavigationEnabled: false; highlightMoveDuration: 90
                    QQC.ScrollBar.vertical: QQC.ScrollBar {}
                    MouseArea { anchors.fill: parent; z: -1 }
                    delegate: Item {
                        id: g
                        required property int index
                        required property var modelData
                        readonly property bool cur: grid.currentIndex === index && (win.enRejilla || hm.containsMouse)
                        width: grid.cellWidth; height: grid.cellHeight; z: cur ? 5 : 0
                        Item {
                            anchors.fill: parent; anchors.margins: 10*scr.u
                            rotation: g.cur ? -2.5 : 0; scale: g.cur ? 1.03 : 1
                            Behavior on rotation { NumberAnimation { duration: 90 } } Behavior on scale { NumberAnimation { duration: 90 } }
                            Rectangle { visible: g.cur; anchors.fill: parent; anchors.margins: -2*scr.u; x: 6; color: "#e60012"; antialiasing: true; transform: Translate { x: 7*scr.u; y: 7*scr.u } }
                            Rectangle { anchors.fill: parent; color: g.cur ? "#f6f4ef" : "#4a4744"; antialiasing: true }
                            Rectangle { anchors.fill: parent; anchors.margins: (g.cur ? 5 : 2)*scr.u; color: "#151515"; clip: true
                                Image { anchors.fill: parent; asynchronous: true; smooth: true; fillMode: Image.PreserveAspectCrop; sourceSize.width: 300; source: datos.url(g.modelData.cover) }
                                Kirigami.Icon { visible: !g.modelData.cover; anchors.centerIn: parent; anchors.verticalCenterOffset: -20*scr.u; width: parent.width*0.5; height: width; source: datos.icono(g.modelData.icon) }
                                Rectangle { anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: 42*scr.u; color: g.cur ? "#e60012" : "#d80b0b0b"
                                    T { anchors.fill: parent; anchors.margins: 5*scr.u; text: g.modelData.name.toUpperCase(); elide: Text.ElideRight; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter; font.family: "Bebas Neue"; font.pixelSize: 22*scr.u } }
                                Skew { visible: !!keys.text || win.sel < 2; x: -6*scr.u; y: 6*scr.u; width: st.implicitWidth+30*scr.u; height: 26*scr.u; slant: 8*scr.u; color: "#0b0b0b"
                                    T { id: st; anchors.centerIn: parent; text: datos.nombre(g.modelData.source).toUpperCase(); font.family: "Bebas Neue"; font.pixelSize: 17*scr.u; color: "#ffcf3f" } }
                            }
                        }
                        MouseArea { id: hm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onPositionChanged: { grid.currentIndex = g.index; win.enRejilla = true } onClicked: win.jugar(g.index) }
                    }
                }
                T { anchors.centerIn: grid; visible: win.lista.length === 0; horizontalAlignment: Text.AlignHCenter; text: keys.text ? "NO HAY NINGUNO CON ESE NOMBRE" : win.lanzador ? "ÁBRELO PARA VER SUS JUEGOS" : "NADA POR AQUÍ"; font.pixelSize: 40*scr.u }
                Item {
                    visible: !!win.lanzador
                    anchors { right: parent.right; bottom: parent.bottom; rightMargin: 60*scr.u; bottomMargin: 18*scr.u } width: lt.implicitWidth+80*scr.u; height: 56*scr.u
                    Skew { anchors.fill: parent; slant: 18*scr.u; color: lm.containsMouse ? "#f6f4ef" : "#e60012"; border: "#f6f4ef"; borderWidth: 3*scr.u; shadow: "#0b0b0b" }
                    T { id: lt; anchors.centerIn: parent; text: win.lanzador ? "ABRIR " + win.lanzador.name.toUpperCase() : ""; font.pixelSize: 28*scr.u; color: lm.containsMouse ? "#0b0b0b" : "#f6f4ef" }
                    MouseArea { id: lm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: win.tienda() }
                }
            }
        }
    }
}
