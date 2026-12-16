import QtQuick
import QtQuick.Layouts
import org.kde.plasma.plasmoid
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
    function category(re) { for (let i = 0; i < apps.count; i++) if (re.test(apps.data(apps.index(i, 0), Qt.DisplayRole) || "")) return i; return 0 }
    readonly property int todas: { apps.count; return category(/^(todas|all app)/i) }

    fullRepresentation: MouseArea {
        id: btn
        hoverEnabled: true
        Layout.minimumWidth: height*2; Layout.preferredWidth: height*2
        onClicked: root.toggle()
        Image { anchors.fill: parent; source: "icono.svg"; sourceSize: Qt.size(192,96); fillMode: Image.PreserveAspectFit; scale: btn.containsMouse ? 1.12 : 1; Behavior on scale { NumberAnimation { duration: 90 } } }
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
            property int row: root.todas
            property string titulo: "TODAS LAS TÉCNICAS"
            onVisibleChanged: if (visible) { sel = 0; pagina = 0; listing = false; row = root.todas; titulo = "TODAS LAS TÉCNICAS"; keys.text = ""; intro.restart() }
            onActiveChanged: if (!active && visible) close()
            onKeyEscapePressed: back()
            function back() { if (listing || keys.text) { listing = false; keys.text = "" } else if (pagina) irA(0); else close() }
            function showRow(r, t) { row = r; titulo = t; keys.text = ""; listing = true; grid.currentIndex = 0; desenrollar.restart() }
            property int pagina: 0
            function irA(n) { sel = 0; pagina = n }
            function accion(k) { const a = acciones.lista.find(x => x[0] === k); exec(a[3]) }
            readonly property var cfg: Plasmoid.configuration
            readonly property Acciones acciones: Acciones {}
            readonly property var entries: (pagina ? comandos : principal).filter(e => !e[3] || cfg[e[3]] !== false)
            function exec(c) { close(); sh.lanzar(c) }
            readonly property var principal: [
                ["忍", "Aplicaciones", () => showRow(root.todas, "TODAS LAS TÉCNICAS")],
                ["遊", "Juegos", () => { close(); root.juegos() }, "juegos"],
                ["網", "Internet", () => showRow(root.category(/internet/i), "INTERNET"), "internet"],
                ["巻", "Archivos", () => exec("kioclient exec \"$HOME\""), "archivos"],
                ["術", "Jutsus", () => irA(1), "comandos"],
                ["幻", "Fondos", () => exec("if [ -x \"$HOME/.local/bin/wwrs\" ]; then \"$HOME/.local/bin/wwrs\" pick; else systemsettings kcm_wallpaper; fi"), "fondos"],
                ["印", "Ajustes", () => exec("systemsettings"), "ajustes"],
                ["里", "Cambiar de aldea", () => exec("$HOME/.local/bin/selector-escritorios")],
                ["眠", "Salir", () => exec("qdbus org.kde.LogoutPrompt /LogoutPrompt org.kde.LogoutPrompt.promptAll")]
            ]
            readonly property var comandos: [
                ["戻", "Volver", () => irA(0)],
                ["封", "Bloquear", () => accion("bloquear"), "bloquear"],
                ["写", "Captura", () => accion("captura"), "captura"],
                ["静", "Silenciar", () => accion("silencio"), "silencio"],
                ["夜", "Luz nocturna", () => accion("noche"), "noche"],
                ["眼", "Ventanas", () => accion("ventanas"), "ventanas"],
                ["影", "Terminal", () => accion("terminal"), "terminal"],
                ["身", "Monitor", () => accion("monitor"), "monitor"],
                ["変", "Personalizar", () => accion("personalizar"), "personalizar"]
            ]
            mainItem: Item {
                id: scr
                anchors.fill: parent
                readonly property real u: Math.min(height/1080, width/1920)
                property real abre: 0
                property real giro: 0
                ParallelAnimation { id: intro
                    NumberAnimation { target: scr; property: "abre"; from: 0; to: 1; duration: 420; easing.type: Easing.OutCubic }
                    NumberAnimation { target: scr; property: "giro"; from: -150; to: 0; duration: 520; easing.type: Easing.OutBack } }
                NumberAnimation { id: desenrollar; target: scr; property: "abre"; from: 0.05; to: 1; duration: 320; easing.type: Easing.OutCubic }
                TextInput {
                    id: keys
                    width: 1; height: 1; opacity: 0; focus: true
                    onTextChanged: { if (text) { win.row = root.todas; win.titulo = "TODAS LAS TÉCNICAS"; win.listing = true } grid.currentIndex = 0 }
                    Keys.onPressed: e => {
                        const n = win.entries.length
                        e.accepted = true
                        if (e.key === Qt.Key_Escape) win.back()
                        else if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter) { if (win.listing) grid.launch(grid.currentIndex); else win.entries[win.sel][2]() }
                        else if (e.key === Qt.Key_Down) { if (win.listing) grid.moveCurrentIndexDown(); else win.sel = (win.sel+1)%n }
                        else if (e.key === Qt.Key_Up) { if (win.listing) grid.moveCurrentIndexUp(); else win.sel = (win.sel+n-1)%n }
                        else if (e.key === Qt.Key_Right) { if (win.listing) grid.moveCurrentIndexRight(); else win.sel = (win.sel+1)%n }
                        else if (e.key === Qt.Key_Left) { if (win.listing && grid.currentIndex % 4 === 0 && !text) win.listing = false; else if (win.listing) grid.moveCurrentIndexLeft(); else win.sel = (win.sel+n-1)%n }
                        else if (e.key === Qt.Key_Tab) win.listing = !win.listing
                        else e.accepted = false
                    }
                }
                MouseArea { anchors.fill: parent; onClicked: win.close() }
                Rectangle { anchors.fill: parent; color: "#90140c07" }
                // sello de invocación
                Item {
                    id: sello
                    x: 110*scr.u; y: 100*scr.u; width: 880*scr.u; height: width
                    scale: 0.6+0.4*scr.abre; opacity: scr.abre
                    readonly property real r: width/2
                    MouseArea { anchors.fill: parent }
                    Item { // anillo de kanji, gira despacio
                        anchors.fill: parent
                        RotationAnimator on rotation { running: win.visible; from: 0; to: 360; duration: 90000; loops: Animation.Infinite }
                        Canvas { anchors.fill: parent
                            onPaint: { const g = getContext("2d"), R = width/2; g.reset(); g.strokeStyle = "#ff8a1f"
                                for (const [k, w] of [[.985, 5], [.86, 3], [.5, 3], [.46, 6]]) { g.lineWidth = w*scr.u; g.beginPath(); g.arc(R, R, R*k, 0, 6.3); g.stroke() }
                                g.lineWidth = 2*scr.u; for (let i = 0; i < 24; i++) { const a = i*Math.PI/12; g.beginPath(); g.moveTo(R+R*.5*Math.cos(a), R+R*.5*Math.sin(a)); g.lineTo(R+R*.86*Math.cos(a), R+R*.86*Math.sin(a)); g.stroke() } } }
                        Repeater { model: 24
                            T { required property int index; readonly property real a: index*Math.PI/12
                                x: sello.r+sello.r*0.923*Math.sin(a)-width/2; y: sello.r-sello.r*0.923*Math.cos(a)-height/2; rotation: index*15
                                text: "子丑寅卯辰巳午未申酉戌亥"[index%12]; font.family: "Yuji Boku"; font.pixelSize: 44*scr.u; color: "#ffb25e" } }
                    }
                    Rectangle { anchors.centerIn: parent; width: sello.width*0.44; height: width; radius: width/2; color: "#f7ecd2"; border.color: "#241a12"; border.width: 6*scr.u
                        Espiral { anchors.fill: parent; anchors.margins: 16*scr.u; color: "#e06000"; RotationAnimator on rotation { running: win.visible; from: 360; to: 0; duration: 14000; loops: Animation.Infinite } }
                        Rectangle { anchors.centerIn: parent; width: lab.implicitWidth+50*scr.u; height: 66*scr.u; color: "#241a12"; radius: 6
                            T { id: lab; anchors.centerIn: parent; text: (win.entries[win.sel] || ["", ""])[1].toUpperCase(); font.pixelSize: 30*scr.u; color: "#ffb25e" } } }
                    Repeater {
                        model: win.entries.length
                        Item {
                            id: en
                            required property int index
                            readonly property bool cur: win.sel === index && !win.listing
                            readonly property real a: (index*360/win.entries.length+scr.giro)*Math.PI/180
                            width: 138*scr.u; height: width
                            x: sello.r+sello.r*0.68*Math.sin(a)-width/2; y: sello.r-sello.r*0.68*Math.cos(a)-height/2
                            scale: cur ? 1.22 : 1; z: cur ? 5 : 0
                            Behavior on scale { NumberAnimation { duration: 120; easing.type: Easing.OutBack } }
                            Rectangle { anchors.fill: parent; radius: width/2; color: en.cur ? "#e06000" : "#efe0bd"; border.color: en.cur ? "#f7ecd2" : "#6b3a1e"; border.width: 5*scr.u }
                            T { anchors.centerIn: parent; text: (win.entries[en.index] || [""])[0]; font.family: "Yuji Boku"; font.pixelSize: 84*scr.u; color: en.cur ? "#f7ecd2" : "#241a12" }
                            MouseArea { anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onPositionChanged: { win.sel = en.index; win.listing = false } onClicked: win.entries[en.index][2]() }
                        }
                    }
                }
                // pergamino con las aplicaciones
                Pergamino {
                    x: 1060*scr.u; y: 80*scr.u; width: scr.width-x-70*scr.u; height: scr.height-300*scr.u; varilla: 38*scr.u; abierto: Math.max(0.03, scr.abre)
                    MouseArea { anchors.fill: parent }
                    T { id: tit; anchors { top: parent.top; topMargin: 34*scr.u; horizontalCenter: parent.horizontalCenter } text: keys.text ? keys.text.toUpperCase()+"_" : win.titulo; width: parent.width*0.9; horizontalAlignment: Text.AlignHCenter; elide: Text.ElideLeft; font.pixelSize: 34*scr.u; color: keys.text ? "#b54f00" : "#241a12" }
                    Rectangle { anchors { top: tit.bottom; topMargin: 10*scr.u; horizontalCenter: parent.horizontalCenter } width: parent.width*0.8; height: 3*scr.u; color: "#b89a63" }
                    GridView {
                        id: grid
                        anchors { left: parent.left; right: parent.right; top: tit.bottom; topMargin: 28*scr.u; leftMargin: 20*scr.u; rightMargin: 10*scr.u }
                        height: scr.height-470*scr.u
                        clip: true; cellWidth: Math.floor(width/4); cellHeight: 150*scr.u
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
                            readonly property bool cur: grid.currentIndex === index && win.listing
                            width: grid.cellWidth; height: grid.cellHeight
                            Rectangle { visible: ap.cur; anchors.fill: parent; anchors.margins: 5*scr.u; radius: 8; color: "#ffb066"; border.color: "#b54f00"; border.width: 3*scr.u }
                            Kirigami.Icon { id: ic; anchors.horizontalCenter: parent.horizontalCenter; y: 16*scr.u; width: 72*scr.u; height: width; source: ap.model.decoration; scale: ap.cur ? 1.12 : 1; Behavior on scale { NumberAnimation { duration: 90 } } }
                            T { anchors { top: ic.bottom; topMargin: 8*scr.u; left: parent.left; right: parent.right; margins: 10*scr.u } horizontalAlignment: Text.AlignHCenter; elide: Text.ElideRight; text: ap.model.display || ""; font.family: "Reggae One"; font.pixelSize: 19*scr.u; color: "#241a12" }
                            MouseArea { anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onPositionChanged: { grid.currentIndex = ap.index; win.listing = true } onClicked: grid.launch(ap.index) }
                        }
                    }
                }
                // aplicaciones en marcha: ir a ellas o silenciarlas
                Activas {
                    x: 1060*scr.u; y: scr.height-205*scr.u; width: scr.width-x-70*scr.u; height: 115*scr.u
                    opacity: scr.abre
                    u: scr.u; activo: win.visible; horizontal: true; radio: 8
                    titulo: "EN MARCHA"; letra: "Reggae One"
                    fondo: "#241a12"; texto: "#f7ecd2"; acento: "#e06000"; suave: "#c8b48a"
                    onElegida: win.close()
                    MouseArea { anchors.fill: parent; z: -1 }
                }
                T { anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 28*scr.u } text: "ESCRIBE PARA BUSCAR   ·   FLECHAS Y ENTER   ·   TAB PASA AL PERGAMINO   ·   ESC"; font.family: "Reggae One"; font.pixelSize: 20*scr.u; color: "#c9ad78" }
            }
        }
    }
}
