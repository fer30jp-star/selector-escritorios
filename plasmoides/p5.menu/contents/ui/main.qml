import QtQuick
import QtQuick.Layouts
import org.kde.plasma.plasmoid
import org.kde.plasma.plasma5support as P5S
import org.kde.plasma.private.kicker as Kicker
import org.kde.kitemmodels as KItemModels
import org.kde.kirigami as Kirigami

PlasmoidItem {
    id: root
    preferredRepresentation: fullRepresentation
    activationTogglesExpanded: false
    Plasmoid.onActivated: toggle()
    function toggle() { if (dash.item) dash.item.toggle(); else dash.active = true }

    Shell { id: sh }
    Juegos { id: catalogo }
    readonly property var fuente: catalogo
    Loader { id: pantalla; active: false; sourceComponent: Component { JuegosPantalla { visualParent: root; datos: root.fuente } }
        onLoaded: item.toggle() }
    function juegos() { catalogo.load(); if (pantalla.item) pantalla.item.toggle(); else pantalla.active = true }

    Kicker.RootModel {
        id: apps
        autoPopulate: false
        appletInterface: root
        flat: true; sorted: true; showSeparators: false
        showAllApps: true; showAllAppsCategorized: false; showTopLevelItems: true
        showRecentApps: false; showRecentDocs: false; showFavoritesPlaceholder: false
        Component.onCompleted: refresh()
    }
    // Fila de la categoría cuyo nombre coincide (Juegos, Internet…); la 0 son todas las aplicaciones
    function category(re) { for (let i = 0; i < apps.count; i++) if (re.test(apps.data(apps.index(i, 0), Qt.DisplayRole) || "")) return i; return 0 }

    fullRepresentation: MouseArea {
        id: btn
        hoverEnabled: true
        Layout.minimumWidth: height*1.25; Layout.preferredWidth: height*1.25
        onClicked: root.toggle()
        Image { anchors.fill: parent; source: "icono.svg"; sourceSize: Qt.size(96,96); fillMode: Image.PreserveAspectFit; scale: btn.containsMouse ? 1.25 : 1.1; rotation: btn.containsMouse ? -10 : 0; Behavior on scale { NumberAnimation { duration: 90 } } Behavior on rotation { NumberAnimation { duration: 90 } } }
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
            property bool listing: false
            property int row: 0
            onVisibleChanged: if (visible) { sel = 0; pagina = 0; listing = false; keys.text = ""; intro.restart() }
            onActiveChanged: if (!active && visible) close()
            onKeyEscapePressed: back()
            function back() { if (listing || keys.text) { listing = false; keys.text = "" } else if (pagina) irA(0); else close() }
            function showRow(r) { row = r; keys.text = ""; listing = true; grid.currentIndex = 0 }
            property int pagina: 0
            function irA(n) { sel = 0; pagina = n }
            function accion(k) { const a = acciones.lista.find(x => x[0] === k); exec(a[3]) }
            readonly property var cfg: Plasmoid.configuration
            readonly property Acciones acciones: Acciones {}
            readonly property var entries: (pagina ? comandos : principal).filter(e => !e[2] || cfg[e[2]] !== false)
            function exec(c) { close(); sh.lanzar(c) }
            readonly property var principal: [
                ["APLICACIONES", () => showRow(root.category(/^(todas|all app)/i))],
                ["JUEGOS", () => { close(); root.juegos() }, "juegos"],
                ["INTERNET", () => showRow(root.category(/internet/i)), "internet"],
                ["ARCHIVOS", () => exec("kioclient exec \"$HOME\""), "archivos"],
                ["COMANDOS", () => irA(1), "comandos"],
                ["FONDOS", () => exec("if [ -x \"$HOME/.local/bin/wwrs\" ]; then \"$HOME/.local/bin/wwrs\" pick; else systemsettings kcm_wallpaper; fi"), "fondos"],
                ["AJUSTES", () => exec("systemsettings"), "ajustes"],
                ["CAMBIAR MUNDO", () => exec("$HOME/.local/bin/selector-escritorios")],
                ["SALIR", () => exec("qdbus org.kde.LogoutPrompt /LogoutPrompt org.kde.LogoutPrompt.promptAll")]
            ]
            readonly property var comandos: [
                ["BLOQUEAR", () => accion("bloquear"), "bloquear"],
                ["CAPTURA", () => accion("captura"), "captura"],
                ["SILENCIAR", () => accion("silencio"), "silencio"],
                ["LUZ NOCTURNA", () => accion("noche"), "noche"],
                ["VENTANAS", () => accion("ventanas"), "ventanas"],
                ["TERMINAL", () => accion("terminal"), "terminal"],
                ["MONITOR", () => accion("monitor"), "monitor"],
                ["PERSONALIZAR", () => accion("personalizar"), "personalizar"],
                ["VOLVER", () => irA(0)]
            ]
            mainItem: Item {
                id: scr
                anchors.fill: parent
                readonly property real u: Math.min(height/1080, width/1920)
                property real slide: 0
                NumberAnimation { id: intro; target: scr; property: "slide"; from: 1; to: 0; duration: 260; easing.type: Easing.OutBack }

                // recoge el teclado: escribir busca, flechas navegan
                TextInput {
                    id: keys
                    width: 1; height: 1; opacity: 0; focus: true
                    onTextChanged: { if (text) { win.row = root.category(/^(todas|all app)/i); win.listing = true } grid.currentIndex = 0 }
                    Keys.onPressed: e => {
                        const n = win.entries.length
                        e.accepted = true
                        if (e.key === Qt.Key_Escape) win.back()
                        else if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter) { if (win.listing) grid.launch(grid.currentIndex); else win.entries[win.sel][1]() }
                        else if (e.key === Qt.Key_Down) { if (win.listing) grid.moveCurrentIndexDown(); else win.sel = (win.sel+1)%n }
                        else if (e.key === Qt.Key_Up) { if (win.listing) grid.moveCurrentIndexUp(); else win.sel = (win.sel+n-1)%n }
                        else if (e.key === Qt.Key_Right) { if (win.listing) grid.moveCurrentIndexRight(); else if (win.sel < 3) win.entries[win.sel][1]() }
                        else if (e.key === Qt.Key_Left) { if (win.listing && grid.currentIndex % 4 === 0 && !text) win.listing = false; else if (win.listing) grid.moveCurrentIndexLeft() }
                        else e.accepted = false
                    }
                }
                MouseArea { anchors.fill: parent; onClicked: win.close() }
                Rectangle { anchors.fill: parent; color: "#70000000" }
                Canvas {
                    id: bg
                    opacity: 0.82
                    anchors.fill: parent
                    transform: Translate { x: -scr.slide*scr.width*0.5 }
                    onPaint: {
                        const c = getContext("2d"), w = width, h = height; c.reset()
                        const P = (col, pts) => { c.fillStyle = col; c.beginPath(); pts.forEach((p, i) => i ? c.lineTo(p[0]*w, p[1]*h) : c.moveTo(p[0]*w, p[1]*h)); c.closePath(); c.fill() }
                        P("#0b0b0b", [[0,0],[.66,0],[.43,1],[0,1]])
                        P("#f6f4ef", [[0,0],[.605,0],[.375,1],[0,1]])
                        P("#e60012", [[0,0],[.59,0],[.36,1],[0,1]])
                        P("#8f000c", [[0,.55],[.2,1],[0,1]])
                        P("#8f000c", [[.32,0],[.59,0],[.5,.39]])
                        c.fillStyle = "rgba(0,0,0,0.35)"
                        for (let j = 0; j < 44; j++) for (let i = 0; i < 40; i++) { const x = i*w*.0155+(j%2)*w*.0078, y = j*h/44, r = 9*(1-y/h)*(1-x/(w*.62)); if (r > .7 && x/w < .585-.23*y/h) { c.beginPath(); c.arc(x, y, r*scr.u, 0, 6.3); c.fill() } }
                        const star = (x, y, r, k) => { c.beginPath(); for (let i = 0; i < 10; i++) { const a = k-Math.PI/2+i*Math.PI/5, q = i%2 ? r*.42 : r; c.lineTo(x+q*Math.cos(a), y+q*Math.sin(a)) } c.closePath(); c.fill() }
                        for (const [x, y, r, k] of [[.47,.1,90,.3],[.07,.9,120,-.2],[.4,.86,60,.6]]) { c.fillStyle = "#f6f4ef"; star(x*w, y*h, r*1.28*scr.u, k); c.fillStyle = "#0b0b0b"; star(x*w, y*h, r*scr.u, k) }
                    }
                }
                Ransom { x: 70*scr.u; y: 44*scr.u; size: 74*scr.u; text: "PHANTOM"; rotation: -5; transform: Translate { x: -scr.slide*500 } }
                Repeater {
                    model: win.entries.length
                    Item {
                        id: en
                        required property int index
                        readonly property bool cur: win.sel === index
                        readonly property real sz: [74,66,62,66,62,70,60,56,64][index]*scr.u
                        x: ([90,150,110,170,120,180,130,100,160][index] + (cur ? 45 : 0))*scr.u - scr.slide*(300+index*130)
                        y: (190+index*92)*scr.u
                        width: lab.implicitWidth+80*scr.u; height: 92*scr.u
                        rotation: [-5,-2,-6,-3,-5,-2,-6,-3,-5][index]
                        scale: cur ? 1.14 : 1; transformOrigin: Item.Left; z: cur ? 5 : 0
                        Behavior on x { enabled: scr.slide === 0; NumberAnimation { duration: 110; easing.type: Easing.OutBack } }
                        Behavior on scale { NumberAnimation { duration: 110; easing.type: Easing.OutBack } }
                        Skew { visible: en.cur; anchors.fill: parent; anchors.topMargin: 8*scr.u; anchors.bottomMargin: 2*scr.u; color: "#f6f4ef"; slant: 30*scr.u; shadow: "#0b0b0b"; shadowOffset: 9*scr.u }
                        Text { renderType: Text.CurveRendering; id: lab; anchors.verticalCenter: parent.verticalCenter; x: 40*scr.u; text: (win.entries[en.index] || [""])[0]; font.family: "Anton"; font.pixelSize: en.sz; color: en.cur ? "#e60012" : "#f6f4ef"; style: Text.Outline; styleColor: "#0b0b0b" }
                        MouseArea { anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onPositionChanged: win.sel = en.index; onClicked: win.entries[en.index][1]() }
                    }
                }

                // aplicaciones en marcha: ir a ellas o silenciarlas
                Activas {
                    x: parent.width*0.665 + (win.listing ? parent.width*0.5 : 0)
                    y: parent.height*0.1; width: parent.width*0.3; height: parent.height*0.76
                    opacity: 1-scr.slide
                    u: scr.u; activo: win.visible
                    titulo: "EN MARCHA"; letra: "Bebas Neue"
                    fondo: "#0b0b0b"; texto: "#f6f4ef"; acento: "#e60012"; suave: "#9a9590"
                    onElegida: win.close()
                    Behavior on x { NumberAnimation { duration: 190; easing.type: Easing.OutCubic } }
                    MouseArea { anchors.fill: parent; z: -1 }
                }

                // lista de aplicaciones
                Item {
                    id: pane
                    x: parent.width*0.47 + (win.listing ? 0 : parent.width*0.6); y: parent.height*0.07
                    width: parent.width*0.5; height: parent.height*0.84; rotation: 1.2
                    Behavior on x { NumberAnimation { duration: 190; easing.type: Easing.OutCubic } }
                    MouseArea { anchors.fill: parent }
                    Skew { anchors.fill: parent; slant: 46*scr.u; color: "#0b0b0b"; border: "#f6f4ef"; borderWidth: 6*scr.u; shadow: "#e60012"; shadowOffset: 16*scr.u }
                    Skew { x: 90*scr.u; y: -26*scr.u; width: parent.width*0.62; height: 70*scr.u; slant: 18*scr.u; rotation: -2; color: "#e60012"; border: "#f6f4ef"; borderWidth: 4*scr.u
                        Text { renderType: Text.CurveRendering; anchors.fill: parent; anchors.leftMargin: 34*scr.u; anchors.rightMargin: 30*scr.u; verticalAlignment: Text.AlignVCenter; elide: Text.ElideLeft; textFormat: Text.PlainText; text: keys.text ? keys.text.toUpperCase()+"_" : "ESCRIBE PARA BUSCAR"; font.family: "Anton"; font.pixelSize: 36*scr.u; color: "#f6f4ef" } }
                    GridView {
                        id: grid
                        anchors { fill: parent; leftMargin: 60*scr.u; rightMargin: 50*scr.u; topMargin: 70*scr.u; bottomMargin: 26*scr.u }
                        clip: true; cellWidth: Math.floor(width/4); cellHeight: 168*scr.u
                        onCountChanged: if (currentIndex < 0 && count > 0) currentIndex = 0
                        keyNavigationEnabled: false; highlightMoveDuration: 80
                        function launch(i) { const s = filtered.mapToSource(filtered.index(i, 0)); if (s.valid && filtered.sourceModel.trigger(s.row, "", null)) win.close() }
                        model: KItemModels.KSortFilterProxyModel {
                            id: filtered
                            sourceModel: { const r = win.row, n = apps.count; return n > r ? apps.modelForRow(r) : null }
                            filterRoleName: "display"
                            filterCaseSensitivity: Qt.CaseInsensitive
                            filterString: keys.text
                        }
                        delegate: Item {
                            id: ap
                            required property int index
                            required property var model
                            readonly property bool cur: grid.currentIndex === index
                            width: grid.cellWidth; height: grid.cellHeight
                            Skew { visible: ap.cur; anchors.fill: parent; anchors.margins: 6*scr.u; slant: 14*scr.u; color: "#e60012"; border: "#f6f4ef"; borderWidth: 3*scr.u }
                            Kirigami.Icon { id: ic; anchors.horizontalCenter: parent.horizontalCenter; y: 18*scr.u; width: 80*scr.u; height: width; source: ap.model.decoration; scale: ap.cur ? 1.12 : 1; rotation: ap.cur ? -6 : 0; Behavior on scale { NumberAnimation { duration: 90 } } }
                            Text { renderType: Text.CurveRendering; anchors { top: ic.bottom; topMargin: 8*scr.u; left: parent.left; right: parent.right; margins: 14*scr.u } horizontalAlignment: Text.AlignHCenter; elide: Text.ElideRight; textFormat: Text.PlainText; text: ap.model.display || ""; font.family: "Bebas Neue"; font.pixelSize: 24*scr.u; color: "#f6f4ef" }
                            MouseArea { anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onPositionChanged: grid.currentIndex = ap.index; onClicked: grid.launch(ap.index) }
                        }
                    }
                }
                Skew { anchors { right: parent.right; bottom: parent.bottom; rightMargin: 40*scr.u; bottomMargin: 20*scr.u } width: 620*scr.u; height: 44*scr.u; slant: 14*scr.u; color: "#0b0b0b"; border: "#f6f4ef"; borderWidth: 2
                    Text { renderType: Text.CurveRendering; anchors.centerIn: parent; text: "↑↓ ELEGIR   ·   ENTER CONFIRMAR   ·   ESC VOLVER"; font.family: "Bebas Neue"; font.pixelSize: 22*scr.u; color: "#f6f4ef" } }
            }
        }
    }
}
