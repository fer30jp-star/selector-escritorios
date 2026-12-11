import QtQuick
import QtQuick.Controls as QQC
import QtQuick.Layouts
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.private.kicker as Kicker
import org.kde.kitemmodels as KItemModels
import org.kde.kirigami as Kirigami

// Apps de Caelestia: en la barra, las más usadas y un botón de búsqueda; el globo, todas las apps con buscador
PlasmoidItem {
    id: root
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground
    readonly property var cfg: Plasmoid.configuration
    readonly property bool vert: Plasmoid.formFactor !== PlasmaCore.Types.Horizontal
    readonly property bool enBarra: Plasmoid.formFactor === PlasmaCore.Types.Horizontal || Plasmoid.formFactor === PlasmaCore.Types.Vertical
    preferredRepresentation: enBarra ? compactRepresentation : fullRepresentation
    toolTipMainText: "Apps"
    toolTipSubText: "Las que más usas y un buscador con todas"
    onExpandedChanged: () => { if (expanded) todas.refresh() }

    // Más usadas, según lo que KDE apunta al abrirlas desde el menú, KRunner o la barra de tareas
    Shell { id: sh }
    property var lista: []
    readonly property string script: decodeURIComponent(Qt.resolvedUrl("../code/usadas.py").toString().replace("file://", ""))
    function cargar() { sh.run("python3 " + sh.q(script) + " " + cfg.cuantas, (o, c) => { if (c === 0) try { lista = JSON.parse(o) } catch (e) {} }) }
    function abrir(a) { sh.lanzar("kioclient exec " + sh.q(a.archivo)) }
    Component.onCompleted: cargar()
    Kicker.RootModel {
        id: todas
        autoPopulate: false
        appletInterface: root
        flat: true; sorted: true; showSeparators: false
        showAllApps: true; showAllAppsCategorized: false; showTopLevelItems: false
        showRecentApps: false; showRecentDocs: false; showFavoritesPlaceholder: false
        Component.onCompleted: refresh()
    }
    Timer { id: recarga; interval: 4000; onTriggered: root.cargar() }
    function filaTodas() { for (let i = 0; i < todas.count; i++) if (/^(todas|all app)/i.test(todas.data(todas.index(i, 0), Qt.DisplayRole) || "")) return i; return 0 }
    Timer { interval: 120000; repeat: true; running: true; onTriggered: root.cargar() }

    // ---------------- en la barra
    compactRepresentation: Item {
        id: barra
        readonly property real lado: root.vert ? width : height
        readonly property int caben: Math.max(0, Math.floor(((root.vert ? height : width) - lado - 10) / lado))
        Layout.minimumWidth: root.vert ? 0 : lado*(1+Math.min(root.cfg.cuantas, rep.count))+10
        Layout.preferredWidth: root.vert ? -1 : Layout.minimumWidth
        Layout.minimumHeight: root.vert ? lado*(1+Math.min(root.cfg.cuantas, rep.count))+10 : 0
        Layout.preferredHeight: root.vert ? Layout.minimumHeight : -1
        Grid {
            anchors.centerIn: parent
            columns: root.vert ? 1 : 0; rows: root.vert ? 0 : 1
            spacing: 0
            MouseArea {
                id: busca
                width: barra.lado; height: barra.lado
                hoverEnabled: true
                onClicked: root.expanded = !root.expanded
                Boton { anchors.fill: parent; icono: Qt.resolvedUrl("icono.svg"); sobre: busca.containsMouse; pulsado: busca.pressed; relleno: root.expanded }
            }
            Item { width: root.vert ? barra.lado : 10; height: root.vert ? 10 : barra.lado; visible: rep.count > 0
                Rectangle { anchors.centerIn: parent; width: root.vert ? barra.lado*0.5 : 1; height: root.vert ? 1 : barra.lado*0.5; color: Pal.trazo } }
            Repeater {
                id: rep
                model: root.lista
                MouseArea {
                    id: ap
                    required property int index
                    required property var modelData
                    visible: index < Math.min(root.cfg.cuantas, barra.caben)
                    width: barra.lado; height: barra.lado
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: root.abrir(ap.modelData)
                    Rectangle { anchors.centerIn: parent; width: parent.width*0.86; height: width; radius: ap.containsMouse ? width*0.36 : width/2; color: ap.containsMouse ? Pal.cont : "transparent"
                        Behavior on radius { NumberAnimation { duration: 180 } } Behavior on color { ColorAnimation { duration: 160 } } }
                    Kirigami.Icon { anchors.centerIn: parent; width: Math.round(parent.width*0.6); height: width; source: ap.modelData.icono.startsWith("/") ? "file://" + ap.modelData.icono : ap.modelData.icono; scale: ap.containsMouse ? 1.12 : 1; Behavior on scale { NumberAnimation { duration: 140; easing.type: Easing.OutBack } } }
                    QQC.ToolTip { visible: ap.containsMouse; delay: 400; text: ap.modelData.nombre }
                }
            }
        }
    }

    // ---------------- globo con todas las apps
    fullRepresentation: Item {
        id: globo
        Layout.preferredWidth: 640; Layout.preferredHeight: 620
        Layout.minimumWidth: 420; Layout.minimumHeight: 380
        Vidrio { visible: !root.enBarra; anchors.fill: parent }
        Connections { target: root; function onExpandedChanged() { if (root.expanded) { keys.text = ""; grid.currentIndex = 0; grid.positionViewAtBeginning(); keys.forceActiveFocus() } } }
        Rectangle {
            id: caja
            anchors { left: parent.left; right: parent.right; top: parent.top; margins: 14 } height: 50; radius: 25; color: Pal.tarjeta2
            Kirigami.Icon { x: 18; anchors.verticalCenter: parent.verticalCenter; width: 20; height: 20; isMask: true; color: Pal.suave; source: "search-symbolic" }
            TextInput {
                id: keys
                anchors { left: parent.left; right: parent.right; leftMargin: 50; rightMargin: 20; verticalCenter: parent.verticalCenter } clip: true; focus: true
                color: Pal.texto; selectionColor: Pal.cont; font.family: Pal.letra; font.pixelSize: 17
                onTextChanged: grid.currentIndex = 0
                Keys.onPressed: e => {
                    e.accepted = true
                    if (e.key === Qt.Key_Escape) { if (text) text = ""; else root.expanded = false }
                    else if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter) grid.launch(grid.currentIndex)
                    else if (e.key === Qt.Key_Down) grid.moveCurrentIndexDown()
                    else if (e.key === Qt.Key_Up) grid.moveCurrentIndexUp()
                    else if (e.key === Qt.Key_Right) grid.moveCurrentIndexRight()
                    else if (e.key === Qt.Key_Left) grid.moveCurrentIndexLeft()
                    else e.accepted = false
                }
                T { visible: !keys.text; text: "Busca una app"; font: keys.font; color: Pal.suave }
            }
        }
        GridView {
            id: grid
            anchors { left: parent.left; right: parent.right; top: caja.bottom; bottom: parent.bottom; margins: 10; topMargin: 12 }
            clip: true; cellWidth: Math.floor(width/5); cellHeight: 112
            keyNavigationEnabled: false; highlightMoveDuration: 80
            QQC.ScrollBar.vertical: QQC.ScrollBar {}
            function launch(i) { const s = filtrado.mapToSource(filtrado.index(i, 0)); if (s.valid && filtrado.sourceModel.trigger(s.row, "", null)) { root.expanded = false; recarga.restart() } }
            model: KItemModels.KSortFilterProxyModel {
                id: filtrado
                sourceModel: todas.count > 0 ? todas.modelForRow(root.filaTodas()) : null
                filterRoleName: "display"
                filterCaseSensitivity: Qt.CaseInsensitive
                filterString: keys.text.trim()
            }
            delegate: Item {
                id: it
                required property int index
                required property var model
                readonly property bool cur: grid.currentIndex === index
                width: grid.cellWidth; height: grid.cellHeight
                Rectangle { anchors.fill: parent; anchors.margins: 4; radius: 20; color: it.cur ? Pal.cont : "transparent"; Behavior on color { ColorAnimation { duration: 110 } } }
                Kirigami.Icon { id: ic; anchors.horizontalCenter: parent.horizontalCenter; y: 16; width: 48; height: 48; source: it.model.decoration; scale: it.cur ? 1.1 : 1; Behavior on scale { NumberAnimation { duration: 140; easing.type: Easing.OutBack } } }
                T { anchors { top: ic.bottom; topMargin: 8; left: parent.left; right: parent.right; margins: 10 } horizontalAlignment: Text.AlignHCenter; elide: Text.ElideRight; text: it.model.display || ""; font.pixelSize: 13 }
                MouseArea { anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onPositionChanged: grid.currentIndex = it.index; onClicked: grid.launch(it.index) }
            }
        }
        T { anchors.centerIn: grid; visible: grid.count === 0; text: "Nada con ese nombre"; font.pixelSize: 16; color: Pal.suave }
    }
}
