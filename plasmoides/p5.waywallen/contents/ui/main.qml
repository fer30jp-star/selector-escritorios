import QtQuick
import QtQuick.Controls as QQC
import QtQuick.Layouts
import org.kde.plasma.plasmoid
import org.kde.plasma.plasma5support as P5S
import org.kde.kirigami as Kirigami

PlasmoidItem {
    id: root
    readonly property string wwrs: "$HOME/.local/bin/wwrs"
    readonly property string daemon: "qdbus org.waywallen.waywallen.Daemon /org/waywallen/waywallen/Daemon org.waywallen.waywallen.Daemon1."
    property var walls: []
    property var screens: []
    property int target: 0          // 0 = todos los monitores
    property string filter: ""
    readonly property string temaNombre: "Persona 5"
    readonly property string temaClave: "@persona5"
    property bool soloTema: false
    onSoloTemaChanged: load()
    property string note: ""
    property bool paused: false
    property bool muted: false
    Component.onCompleted: sh.run(wwrs+" mute status", o => muted = o.trim() === "true")
    property bool config: false
    toolTipMainText: "Waywallen"
    toolTipSubText: "Clic: fondos · Rueda: cambiar · Clic central: abrir Waywallen"

    Shell { id: sh }
    // Entre comillas simples para la shell
    function q(s) { return "'" + String(s).replace(/'/g, "'\\''") + "'" }
    function disp() { return target > 0 ? " -d " + target : "" }
    function load() {
        sh.run(wwrs+" mute status", o => muted = o.trim() === "true")
        sh.run(wwrs+" list --json --limit 400"+((soloTema || filter) ? " --search "+q(((soloTema ? temaClave+" " : "")+filter).trim()) : ""), (o, c) => { if (c === 0) { walls = JSON.parse(o); note = "" } else note = "Waywallen no responde: ábrelo con el botón APP" })
        sh.run(wwrs+" displays --json", (o, c) => { if (c === 0) { screens = JSON.parse(o); if (!screens.some(s => s.id === target)) target = 0 } })
    }
    function step(dir) { sh.run(wwrs+" step "+dir+disp(), (o, c) => { note = c === 0 ? o.trim() : "No se pudo cambiar el fondo" }) }
    function apply(id, name) { sh.run(wwrs+" apply "+q(id)+disp(), (o, c) => { note = c === 0 ? name : "No se pudo aplicar" }) }
    function open(cmd) { root.expanded = false; sh.lanzar(cmd) }
    function app() { open(daemon+"OpenUi || \"$HOME/.local/opt/waywallen/AppRun\"") }
    onExpandedChanged: if (root.expanded) load()

    compactRepresentation: MouseArea {
        acceptedButtons: Qt.LeftButton | Qt.MiddleButton
        hoverEnabled: true
        property int wheelAcc: 0
        onClicked: m => { if (m.button === Qt.MiddleButton) root.app(); else root.expanded = !root.expanded }
        onWheel: w => { wheelAcc += w.angleDelta.y; if (Math.abs(wheelAcc) >= 120) { root.step(wheelAcc > 0 ? "prev" : "next"); wheelAcc = 0 } }
        Image { anchors.fill: parent; anchors.margins: 1; source: "icono.svg"; sourceSize: Qt.size(96,96); fillMode: Image.PreserveAspectFit; rotation: parent.containsMouse ? -8 : 0; scale: parent.containsMouse ? 1.12 : 1; Behavior on rotation { NumberAnimation { duration: 100 } } }
    }

    component Btn: Item {
        id: b
        property string label
        property bool on: false
        property bool big: false
        signal clicked()
        implicitWidth: tx.implicitWidth+34; implicitHeight: big ? 42 : 32
        Layout.fillWidth: true
        Skew { anchors.fill: parent; slant: 9; color: ma.containsMouse ? "#f6f4ef" : b.on ? "#e60012" : "#1d1d1d"; border: ma.containsMouse ? "#e60012" : "#f6f4ef"; borderWidth: 2 }
        Text { renderType: Text.CurveRendering; id: tx; anchors.centerIn: parent; text: b.label.toUpperCase(); font.family: b.big ? "Anton" : "Bebas Neue"; font.pixelSize: b.big ? 19 : 18; color: ma.containsMouse ? "#0b0b0b" : "#f6f4ef" }
        MouseArea { id: ma; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: b.clicked() }
    }

    fullRepresentation: Item {
        Layout.preferredWidth: 480; Layout.preferredHeight: 600
        Layout.minimumWidth: 420; Layout.minimumHeight: 420
        ColumnLayout {
            anchors.fill: parent; anchors.margins: 4; spacing: 8
            Ransom { text: "FONDOS"; size: 34; Layout.alignment: Qt.AlignHCenter; rotation: -2 }
            RowLayout { spacing: 4
                Btn { label: "◀"; big: true; onClicked: root.step("prev") }
                Btn { label: "AL AZAR"; big: true; onClicked: root.step("random") }
                Btn { label: "▶"; big: true; onClicked: root.step("next") }
                Btn { label: root.muted ? "🔇" : "🔊"; big: true; on: root.muted; onClicked: { root.muted = !root.muted; sh.run(root.wwrs+" mute "+(root.muted ? "on" : "off")) } }
                Btn { label: "★ "+root.temaNombre; big: true; on: root.soloTema; onClicked: root.soloTema = !root.soloTema }
                Btn { label: "⚙"; big: true; on: root.config; onClicked: root.config = !root.config }
            }
            RowLayout { spacing: 4; visible: root.screens.length > 1
                Btn { label: "Todos"; on: root.target === 0; onClicked: root.target = 0 }
                Repeater { model: root.screens
                    Btn { required property var modelData; label: modelData.name; on: root.target === modelData.id; onClicked: root.target = modelData.id } }
            }
            ColumnLayout { visible: root.config; spacing: 4
                RowLayout { spacing: 4
                    Btn { label: root.paused ? "Reanudar" : "Pausar"; on: root.paused; onClicked: { root.paused = !root.paused; sh.run(root.daemon+(root.paused ? "Pause" : "Resume")) } }
                    Btn { label: "Reescanear"; onClicked: { sh.run(root.wwrs+" scan", () => scanT.start()); root.note = "Buscando fondos nuevos…" } }
                    Timer { id: scanT; interval: 4000; onTriggered: root.load() }
                }
                RowLayout { spacing: 4
                    Btn { label: "Configurar Waywallen"; onClicked: root.app() }
                    Btn { label: "Cambiar escritorio"; onClicked: root.open("$HOME/.local/bin/selector-escritorios") }
                }
            }
            Item { Layout.fillWidth: true; implicitHeight: 34
                Skew { anchors.fill: parent; slant: 8; color: "#0b0b0b"; border: inp.activeFocus ? "#e60012" : "#777"; borderWidth: 2 }
                TextInput { id: inp; anchors.fill: parent; anchors.leftMargin: 18; anchors.rightMargin: 18; verticalAlignment: TextInput.AlignVCenter; clip: true; color: "#f6f4ef"; selectionColor: "#e60012"; font.family: "Bebas Neue"; font.pixelSize: 18; onTextChanged: deb.restart() }
                Text { renderType: Text.CurveRendering; visible: !inp.text; anchors.fill: inp; verticalAlignment: Text.AlignVCenter; text: "Buscar fondo…"; color: "#9a9590"; font: inp.font }
                Timer { id: deb; interval: 300; onTriggered: { root.filter = inp.text; root.load() } }
            }
            GridView {
                id: g
                Layout.fillWidth: true; Layout.fillHeight: true; clip: true
                model: root.walls; cellWidth: Math.floor(width/3); cellHeight: cellWidth*0.64
                QQC.ScrollBar.vertical: QQC.ScrollBar {}
                delegate: Item {
                    id: del
                    required property var modelData
                    width: g.cellWidth; height: g.cellHeight; z: hm.containsMouse ? 2 : 0
                    scale: hm.containsMouse ? 1.05 : 1; Behavior on scale { NumberAnimation { duration: 90 } }
                    Rectangle { anchors.fill: parent; anchors.margins: 4; color: hm.containsMouse ? "#e60012" : "#f6f4ef"; rotation: hm.containsMouse ? -2 : 0; antialiasing: true
                        Rectangle { anchors.fill: parent; anchors.margins: 3; color: "#0b0b0b" }
                        Image { anchors.fill: parent; anchors.margins: 3; asynchronous: true; fillMode: Image.PreserveAspectCrop; sourceSize.width: 260; source: { const p = del.modelData.preview || (del.modelData.type === "image" ? del.modelData.resource : ""); return p ? (p.startsWith("/") ? "file://"+p.split("/").map(encodeURIComponent).join("/") : p) : "" } }
                        Rectangle { anchors { left: parent.left; right: parent.right; bottom: parent.bottom; margins: 3 } height: 20; color: hm.containsMouse ? "#f6f4ef" : "#cc0b0b0b"
                            Text { renderType: Text.CurveRendering; anchors.fill: parent; anchors.margins: 3; text: del.modelData.name; textFormat: Text.PlainText; elide: Text.ElideRight; verticalAlignment: Text.AlignVCenter; font.family: "Bebas Neue"; font.pixelSize: 14; color: hm.containsMouse ? "#0b0b0b" : "#f6f4ef" } }
                    }
                    MouseArea { id: hm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.apply(del.modelData.id, del.modelData.name) }
                }
            }
            Text { renderType: Text.CurveRendering; Layout.fillWidth: true; visible: root.note; text: root.note; textFormat: Text.PlainText; elide: Text.ElideRight; color: "#ffcf3f"; font.family: "Bebas Neue"; font.pixelSize: 16 }
            RowLayout { spacing: 4
                Btn { label: "App"; big: true; on: true; onClicked: root.app() }
                Btn { label: "Selector"; big: true; onClicked: root.open(root.wwrs+" pick") }
                Btn { label: "Workshop P5"; big: true; onClicked: root.open(root.wwrs+" pick --tab wallpaper_engine --search 'persona 5'") }
            }
        }
    }
}
