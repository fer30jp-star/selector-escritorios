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
        Rectangle { anchors.fill: parent; color: Qt.alpha(Pal.fondo, 0.55) }
        Ransom { x: 60*scr.u; y: 26*scr.u; size: 72*scr.u; text: "Juegos"; rotation: 0; transform: Translate { x: -scr.slide*600 } }
        Skew { x: parent.width*0.6; y: 52*scr.u; width: 640*scr.u; height: 62*scr.u; slant: 18*scr.u; rotation: 0; color: Pal.tarjeta2; border: Pal.texto; borderWidth: 4*scr.u
            T { anchors.fill: parent; anchors.leftMargin: 34*scr.u; anchors.rightMargin: 30*scr.u; verticalAlignment: Text.AlignVCenter; elide: Text.ElideLeft; text: keys.text ? keys.text+"_" : "Escribe para buscar"; font.pixelSize: 0.64*(32*scr.u); color: keys.text ? Pal.texto : Pal.suave } }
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
                    x: (cur ? 20 : 0)*scr.u
                    Behavior on x { NumberAnimation { duration: 110; easing.type: Easing.OutBack } }
                    Skew { visible: f.cur; width: ft.implicitWidth+110*scr.u; anchors { top: parent.top; bottom: parent.bottom; margins: 4*scr.u } slant: 24*scr.u; color: win.enRejilla ? Pal.cont : Pal.texto; shadow: win.enRejilla ? Pal.texto : Pal.cont; shadowOffset: 7*scr.u }
                    T { id: ft; x: 34*scr.u; anchors.verticalCenter: parent.verticalCenter; text: f.modelData.name; font.pixelSize: 0.64*((f.cur ? 46 : 40)*scr.u); color: f.cur && !win.enRejilla ? Pal.cont : Pal.texto }
                    T { x: ft.x+ft.width+14*scr.u; anchors.baseline: ft.baseline; text: f.modelData.count || ""; font.family: Pal.letra; font.pixelSize: 0.64*(26*scr.u); color: f.cur && !win.enRejilla ? Pal.tarjeta2 : Pal.primario }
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
                    rotation: 0; scale: g.cur ? 1.03 : 1
                    Behavior on rotation { NumberAnimation { duration: 90 } } Behavior on scale { NumberAnimation { duration: 90 } }
                    Rectangle { anchors.fill: parent; radius: 20*scr.u; color: g.cur ? Pal.primario : Pal.trazo; antialiasing: true }
                    Rectangle { anchors.fill: parent; anchors.margins: (g.cur ? 5 : 2)*scr.u; radius: 18*scr.u; color: Pal.tarjeta2
                        Kirigami.ShadowedImage { anchors.fill: parent; radius: 18*scr.u; color: "transparent"; asynchronous: true; fillMode: Image.PreserveAspectCrop; sourceSize.width: 300; source: datos.url(g.modelData.cover) }
                        Kirigami.Icon { visible: !g.modelData.cover; anchors.centerIn: parent; anchors.verticalCenterOffset: -20*scr.u; width: parent.width*0.5; height: width; source: datos.icono(g.modelData.icon) }
                        Rectangle { anchors { left: parent.left; right: parent.right; bottom: parent.bottom } height: 42*scr.u; bottomLeftRadius: 18*scr.u; bottomRightRadius: 18*scr.u; color: g.cur ? Pal.cont : Qt.alpha(Pal.fondo, 0.88)
                            T { anchors.fill: parent; anchors.margins: 5*scr.u; text: g.modelData.name; elide: Text.ElideRight; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter; font.family: Pal.letra; font.pixelSize: 0.64*(22*scr.u) } }
                        Skew { visible: !!keys.text || win.sel < 2; x: 8*scr.u; y: 8*scr.u; width: st.implicitWidth+30*scr.u; height: 26*scr.u; slant: 8*scr.u; color: Pal.tarjeta2
                            T { id: st; anchors.centerIn: parent; text: datos.nombre(g.modelData.source); font.family: Pal.letra; font.pixelSize: 0.64*(17*scr.u); color: Pal.ambar } }
                    }
                }
                MouseArea { id: hm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onPositionChanged: { grid.currentIndex = g.index; win.enRejilla = true } onClicked: win.jugar(g.index) }
            }
        }
        T { anchors.centerIn: grid; visible: win.lista.length === 0; horizontalAlignment: Text.AlignHCenter; text: keys.text ? "Nada con ese nombre" : win.lanzador ? "Ábrelo para ver sus juegos" : "Nada por aquí"; font.pixelSize: 0.64*(40*scr.u) }
        Item {
            visible: !!win.lanzador
            anchors { right: parent.right; bottom: parent.bottom; rightMargin: 60*scr.u; bottomMargin: 18*scr.u } width: lt.implicitWidth+80*scr.u; height: 56*scr.u
            Skew { anchors.fill: parent; slant: 18*scr.u; color: lm.containsMouse ? Pal.texto : Pal.cont; border: Pal.texto; borderWidth: 3*scr.u; shadow: Pal.tarjeta2 }
            T { id: lt; anchors.centerIn: parent; text: win.lanzador ? "Abrir " + win.lanzador.name : ""; font.pixelSize: 0.64*(28*scr.u); color: lm.containsMouse ? Pal.tarjeta2 : Pal.texto }
            MouseArea { id: lm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: win.tienda() }
        }
    }
}
