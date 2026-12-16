import QtQuick
import QtQuick.Controls as QQC
import QtQuick.Layouts
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.private.kicker as Kicker
import org.kde.kitemmodels as KItemModels
import org.kde.kirigami as Kirigami

// Lanzador que sube desde abajo: aplicaciones, categorías y, escribiendo «>», comandos
PlasmoidItem {
    id: root
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground
    preferredRepresentation: fullRepresentation
    activationTogglesExpanded: false
    toolTipMainText: "Menú"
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

    fullRepresentation: MouseArea {
        id: btn
        readonly property bool vert: Plasmoid.formFactor === PlasmaCore.Types.Vertical
        hoverEnabled: true
        Layout.minimumWidth: vert ? 0 : height; Layout.preferredWidth: vert ? -1 : height
        Layout.minimumHeight: vert ? width : 0; Layout.preferredHeight: vert ? width : -1
        onClicked: root.toggle()
        Boton { anchors.fill: parent; icono: Qt.resolvedUrl("icono.svg"); sobre: btn.containsMouse; pulsado: btn.pressed; relleno: !!dash.item && dash.item.visible }
    }

    Loader { id: dash; active: false; sourceComponent: dashC; onLoaded: item.toggle() }
    Component {
        id: dashC
        Kicker.DashboardWindow {
            id: win
            backgroundColor: "#00000000"
            visualParent: root
            keyEventProxy: keys
            property int row: 0
            readonly property var cfg: Plasmoid.configuration
            readonly property Acciones acciones: Acciones {}
            readonly property bool orden: keys.text.startsWith(">")
            readonly property string busca: orden ? keys.text.slice(1).trim().toLowerCase() : keys.text.trim()
            onVisibleChanged: if (visible) { row = root.category(/^(todas|all app)/i); keys.text = ""; grid.currentIndex = 0; grid.positionViewAtBeginning(); intro.restart(); keys.forceActiveFocus() }
            onActiveChanged: if (!active && visible) close()
            onKeyEscapePressed: back()
            function back() { if (keys.text) keys.text = ""; else close() }
            function exec(c) { close(); sh.lanzar(c) }
            readonly property var botones: [
                ["Juegos", "input-gaming-symbolic", () => { close(); root.juegos() }, "juegos"],
                ["Internet", "globe-symbolic", () => { keys.text = ""; win.row = root.category(/internet/i) }, "internet"],
                ["Archivos", "folder-symbolic", () => exec("kioclient exec \"$HOME\""), "archivos"],
                ["Comandos", "system-run-symbolic", () => { keys.text = ">"; keys.cursorPosition = 1 }, "comandos"],
                ["Fondos", "preferences-desktop-wallpaper-symbolic", () => exec("if [ -x \"$HOME/.local/bin/wwrs\" ]; then \"$HOME/.local/bin/wwrs\" pick; else systemsettings kcm_wallpaper; fi"), "fondos"],
                ["Ajustes", "configure-symbolic", () => exec("systemsettings"), "ajustes"],
                ["Escritorios", "view-grid-symbolic", () => exec("$HOME/.local/bin/selector-escritorios")],
                ["Salir", "system-shutdown-symbolic", () => exec("qdbus org.kde.LogoutPrompt /LogoutPrompt org.kde.LogoutPrompt.promptAll")]
            ].filter(b => !b[3] || cfg[b[3]] !== false)
            readonly property var ordenes: acciones.lista.filter(a => cfg[a[0]] !== false && a[1].toLowerCase().includes(busca))
            mainItem: Item {
                id: scr
                anchors.fill: parent
                readonly property real u: Math.min(height/1080, width/1920)
                property real slide: 0
                NumberAnimation { id: intro; target: scr; property: "slide"; from: 1; to: 0; duration: 340; easing.type: Easing.OutCubic }
                MouseArea { anchors.fill: parent; onClicked: win.close() }
                Rectangle { anchors.fill: parent; color: Pal.velo; opacity: (1-scr.slide)*0.6 }
                // aplicaciones en marcha: ir a ellas o silenciarlas
                Item {
                    x: parent.width/2+(460+24)*scr.u
                    anchors.bottom: parent.bottom; anchors.bottomMargin: 40-scr.slide*760*scr.u
                    width: 360*scr.u; height: 720*scr.u
                    MouseArea { anchors.fill: parent }
                    Rectangle { anchors.fill: parent; radius: 34*scr.u; color: Pal.fondo; opacity: 0.68 }
                    Vidrio { anchors.fill: parent; radius: 34*scr.u; color: "transparent" }
                    Activas {
                        anchors { fill: parent; margins: 22*scr.u }
                        u: scr.u; activo: win.visible; radio: 20
                        titulo: "En marcha"; letra: Pal.letra
                        fondo: Pal.tarjeta2; texto: Pal.texto; acento: Pal.primario; suave: Pal.suave; resalte: Pal.cont
                        onElegida: win.close()
                    }
                }
                Item {
                    anchors.horizontalCenter: parent.horizontalCenter
                    anchors.bottom: parent.bottom; anchors.bottomMargin: 40-scr.slide*760*scr.u
                    width: 920; height: 720
                    scale: scr.u; transformOrigin: Item.Bottom
                    MouseArea { anchors.fill: parent }
                    Rectangle { anchors.fill: parent; radius: 34; color: Pal.fondo; opacity: 0.68 }
                    Vidrio { anchors.fill: parent; radius: 34; color: "transparent" }
                    // accesos
                    Row {
                        id: fila
                        anchors { top: parent.top; topMargin: 22; horizontalCenter: parent.horizontalCenter } spacing: 10
                        Repeater { model: win.botones
                            Rectangle { id: bt; required property var modelData; width: 100; height: 78; radius: bm.containsMouse ? 28 : 20; color: bm.containsMouse ? Pal.cont : Pal.tarjeta
                                Behavior on radius { NumberAnimation { duration: 150 } } Behavior on color { ColorAnimation { duration: 140 } }
                                Kirigami.Icon { anchors.horizontalCenter: parent.horizontalCenter; y: 15; width: 26; height: 26; isMask: true; color: Pal.primario; source: bt.modelData[1] }
                                T { anchors.horizontalCenter: parent.horizontalCenter; y: 50; text: bt.modelData[0]; font.pixelSize: 14 }
                                MouseArea { id: bm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: bt.modelData[2]() } } }
                    }
                    // aplicaciones
                    GridView {
                        id: grid
                        visible: !win.orden
                        anchors { left: parent.left; right: parent.right; top: fila.bottom; bottom: caja.top; margins: 20; topMargin: 14; bottomMargin: 14 }
                        clip: true; cellWidth: Math.floor(width/6); cellHeight: 124
                        keyNavigationEnabled: false; highlightMoveDuration: 80
                        onCountChanged: if (currentIndex < 0 && count > 0) currentIndex = 0
                        QQC.ScrollBar.vertical: QQC.ScrollBar {}
                        function launch(i) { const s = filtered.mapToSource(filtered.index(i, 0)); if (s.valid && filtered.sourceModel.trigger(s.row, "", null)) win.close() }
                        model: KItemModels.KSortFilterProxyModel {
                            id: filtered
                            sourceModel: { const r = win.row, n = apps.count; return n > r ? apps.modelForRow(r) : null }
                            filterRoleName: "display"
                            filterCaseSensitivity: Qt.CaseInsensitive
                            filterString: win.orden ? "" : win.busca
                        }
                        delegate: Item {
                            id: ap
                            required property int index
                            required property var model
                            readonly property bool cur: grid.currentIndex === index
                            width: grid.cellWidth; height: grid.cellHeight
                            Rectangle { anchors.fill: parent; anchors.margins: 5; radius: 22; color: ap.cur ? Pal.cont : "transparent"; Behavior on color { ColorAnimation { duration: 110 } } }
                            Kirigami.Icon { id: ic; anchors.horizontalCenter: parent.horizontalCenter; y: 20; width: 54; height: 54; source: ap.model.decoration; scale: ap.cur ? 1.1 : 1; Behavior on scale { NumberAnimation { duration: 140; easing.type: Easing.OutBack } } }
                            T { anchors { top: ic.bottom; topMargin: 9; left: parent.left; right: parent.right; margins: 14 } horizontalAlignment: Text.AlignHCenter; elide: Text.ElideRight; text: ap.model.display || ""; font.pixelSize: 14 }
                            MouseArea { anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onPositionChanged: grid.currentIndex = ap.index; onClicked: grid.launch(ap.index) }
                        }
                    }
                    // comandos
                    ListView {
                        id: lista
                        visible: win.orden
                        anchors.fill: grid; clip: true; spacing: 4; model: win.ordenes; keyNavigationEnabled: false
                        delegate: Rectangle { id: od; required property int index; required property var modelData; width: ListView.view.width; height: 54; radius: 20; color: ListView.isCurrentItem ? Pal.cont : "transparent"
                            Kirigami.Icon { x: 20; anchors.verticalCenter: parent.verticalCenter; width: 24; height: 24; isMask: true; color: Pal.primario; source: od.modelData[2] }
                            T { x: 64; anchors.verticalCenter: parent.verticalCenter; text: od.modelData[1]; font.pixelSize: 17 }
                            MouseArea { anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onPositionChanged: lista.currentIndex = od.index; onClicked: win.exec(od.modelData[3]) } }
                    }
                    T { anchors.centerIn: grid; visible: win.orden ? lista.count === 0 : grid.count === 0; text: "Nada con ese nombre"; font.pixelSize: 18; color: Pal.suave }
                    // búsqueda
                    Rectangle {
                        id: caja
                        anchors { left: parent.left; right: parent.right; bottom: parent.bottom; margins: 22 } height: 56; radius: 28; color: Pal.tarjeta2
                        Kirigami.Icon { x: 20; anchors.verticalCenter: parent.verticalCenter; width: 22; height: 22; isMask: true; color: Pal.suave; source: win.orden ? "system-run-symbolic" : "search-symbolic" }
                        TextInput {
                            id: keys
                            anchors { left: parent.left; right: parent.right; leftMargin: 56; rightMargin: 24; verticalCenter: parent.verticalCenter } clip: true; focus: true
                            color: Pal.texto; selectionColor: Pal.cont; font.family: Pal.letra; font.pixelSize: 19
                            onTextChanged: { if (text && !win.orden) win.row = root.category(/^(todas|all app)/i); grid.currentIndex = 0; lista.currentIndex = 0 }
                            Keys.onPressed: e => {
                                e.accepted = true
                                if (e.key === Qt.Key_Escape) win.back()
                                else if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter) { if (!win.orden) grid.launch(grid.currentIndex); else if (win.ordenes[lista.currentIndex]) win.exec(win.ordenes[lista.currentIndex][3]) }
                                else if (e.key === Qt.Key_Down) { if (win.orden) lista.incrementCurrentIndex(); else grid.moveCurrentIndexDown() }
                                else if (e.key === Qt.Key_Up) { if (win.orden) lista.decrementCurrentIndex(); else grid.moveCurrentIndexUp() }
                                else if (e.key === Qt.Key_Right && !win.orden) grid.moveCurrentIndexRight()
                                else if (e.key === Qt.Key_Left && !win.orden) grid.moveCurrentIndexLeft()
                                else e.accepted = false
                            }
                            T { visible: !keys.text; text: "Escribe para buscar, o «>» para comandos"; font: keys.font; color: Pal.suave }
                        }
                    }
                }
            }
        }
    }
}
