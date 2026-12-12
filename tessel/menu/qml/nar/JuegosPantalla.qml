import QtQuick
import EscritorioPy
import QtQuick.Controls as QQC
import org.kde.kirigami as Kirigami

// Todos los juegos, por tienda, a pantalla completa
DashboardWindow {
    id: win
    backgroundColor: "#00000000"
    property var datos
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
        Rectangle { anchors.fill: parent; color: "#9a080808" }
                Rectangle { anchors.fill: parent; gradient: Gradient { GradientStop { position: 0; color: "#401d3557" } GradientStop { position: 1; color: "#80e06000" } } }
                Espiral { x: -260*scr.u; y: 420*scr.u; width: 900*scr.u; height: width; color: "#30ff8a1f"; RotationAnimator on rotation { running: win.visible; from: 0; to: 360; duration: 60000; loops: Animation.Infinite } }
                Pergamino { x: 440*scr.u; y: 150*scr.u; width: parent.width-480*scr.u; height: parent.height-220*scr.u; varilla: 34*scr.u; abierto: Math.max(0.02, 1-scr.slide); MouseArea { anchors.fill: parent } }
        Ransom { x: 60*scr.u; y: 26*scr.u; size: 64*scr.u; text: "LIBRO DE MISIONES"; rotation: 0; transform: Translate { x: -scr.slide*600 } }
        Skew { x: parent.width*0.6; y: 52*scr.u; width: 640*scr.u; height: 62*scr.u; slant: 18*scr.u; rotation: 0; color: "#241a12"; border: "#f7ecd2"; borderWidth: 4*scr.u
            T { anchors.fill: parent; anchors.leftMargin: 34*scr.u; anchors.rightMargin: 30*scr.u; verticalAlignment: Text.AlignVCenter; elide: Text.ElideLeft; text: keys.text ? keys.text.toUpperCase()+"_" : "ESCRIBE PARA BUSCAR"; font.pixelSize: 0.72*(32*scr.u); color: keys.text ? "#f7ecd2" : "#a08a66" } }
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
                    rotation: 0
                    x: (cur ? 34 : (index % 3)*10)*scr.u
                    Behavior on x { NumberAnimation { duration: 110; easing.type: Easing.OutBack } }
                    Skew { visible: f.cur; width: ft.implicitWidth+110*scr.u; anchors { top: parent.top; bottom: parent.bottom; margins: 4*scr.u } slant: 24*scr.u; color: win.enRejilla ? "#e06000" : "#f7ecd2"; shadow: win.enRejilla ? "#f7ecd2" : "#e06000"; shadowOffset: 7*scr.u }
                    T { id: ft; x: 34*scr.u; anchors.verticalCenter: parent.verticalCenter; text: f.modelData.name.toUpperCase(); font.pixelSize: 0.72*((f.cur ? 48 : 40)*scr.u); color: f.cur && !win.enRejilla ? "#e06000" : "#f7ecd2" }
                    T { x: ft.x+ft.width+14*scr.u; anchors.baseline: ft.baseline; text: f.modelData.count || ""; font.family: "Reggae One"; font.pixelSize: 0.72*(26*scr.u); color: f.cur && !win.enRejilla ? "#241a12" : "#ff9a3c" }
                    MouseArea { anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { keys.text = ""; win.sel = f.index; win.enRejilla = false } }
                }
            }
        }
        // juegos
        GridView {
            id: grid
            readonly property int cols: 6
            anchors { left: parent.left; right: parent.right; top: parent.top; bottom: parent.bottom; leftMargin: 500*scr.u; rightMargin: 90*scr.u; topMargin: 200*scr.u; bottomMargin: 110*scr.u }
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
                    Rectangle { visible: g.cur; anchors.fill: parent; anchors.margins: -2*scr.u; x: 6; color: "#e06000"; antialiasing: true; transform: Translate { x: 7*scr.u; y: 7*scr.u } }
                    Rectangle { anchors.fill: parent; color: g.cur ? "#f7ecd2" : "#6b3a1e"; antialiasing: true }
                    Rectangle { anchors.fill: parent; anchors.margins: (g.cur ? 5 : 2)*scr.u; color: "#33241a"; clip: true
                        Image { anchors.fill: parent; asynchronous: true; smooth: true; fillMode: Image.PreserveAspectCrop; sourceSize.width: 300; source: datos.url(g.modelData.cover) }
                        Kirigami.Icon { visible: !g.modelData.cover; anchors.centerIn: parent; anchors.verticalCenterOffset: -20*scr.u; width: parent.width*0.5; height: width; source: datos.icono(g.modelData.icon) }
                        Rectangle { anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: 42*scr.u; color: g.cur ? "#e06000" : "#e0241a12"
                            T { anchors.fill: parent; anchors.margins: 5*scr.u; text: g.modelData.name.toUpperCase(); elide: Text.ElideRight; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter; font.family: "Reggae One"; font.pixelSize: 0.72*(22*scr.u) } }
                        Skew { visible: !!keys.text || win.sel < 2; x: -6*scr.u; y: 6*scr.u; width: st.implicitWidth+30*scr.u; height: 26*scr.u; slant: 8*scr.u; color: "#241a12"
                            T { id: st; anchors.centerIn: parent; text: datos.nombre(g.modelData.source).toUpperCase(); font.family: "Reggae One"; font.pixelSize: 0.72*(17*scr.u); color: "#ffcf3f" } }
                    }
                }
                MouseArea { id: hm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onPositionChanged: { grid.currentIndex = g.index; win.enRejilla = true } onClicked: win.jugar(g.index) }
            }
        }
        T { anchors.centerIn: grid; visible: win.lista.length === 0; horizontalAlignment: Text.AlignHCenter; text: keys.text ? "NO HAY NINGUNO CON ESE NOMBRE" : win.lanzador ? "ÁBRELO PARA VER SUS JUEGOS" : "NADA POR AQUÍ"; font.pixelSize: 0.72*(40*scr.u); color: "#241a12" }
        Item {
            visible: !!win.lanzador
            anchors { right: parent.right; bottom: parent.bottom; rightMargin: 60*scr.u; bottomMargin: 10*scr.u } width: lt.implicitWidth+80*scr.u; height: 56*scr.u
            Skew { anchors.fill: parent; slant: 18*scr.u; color: lm.containsMouse ? "#f7ecd2" : "#e06000"; border: "#f7ecd2"; borderWidth: 3*scr.u; shadow: "#241a12" }
            T { id: lt; anchors.centerIn: parent; text: win.lanzador ? "ABRIR " + win.lanzador.name.toUpperCase() : ""; font.pixelSize: 0.72*(28*scr.u); color: lm.containsMouse ? "#241a12" : "#f7ecd2" }
            MouseArea { id: lm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: win.tienda() }
        }
    }
}
