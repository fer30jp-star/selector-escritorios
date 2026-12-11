import QtQuick
import QtQuick.Controls as QQC
import QtQuick.Layouts
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore

PlasmoidItem {
    id: root
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground
    preferredRepresentation: fullRepresentation
    readonly property string archivo: "$HOME/.local/share/escritorios/misiones.json"
    property var lista: []
    property int xp: 0
    property bool cargado: false
    readonly property var puntos: ({D: 10, C: 25, B: 50, A: 100, S: 200})
    readonly property var tinte: ({D: "#5f8f3e", C: "#2f6f9f", B: "#6a2c91", A: "#e06000", S: "#c8202f"})
    readonly property var rangos: [[0, "Estudiante"], [50, "Genin"], [200, "Chūnin"], [500, "Jōnin"], [1000, "ANBU"], [2000, "Hokage"]]
    readonly property int rango: { let n = 0; rangos.forEach((r, i) => { if (xp >= r[0]) n = i }); return n }
    readonly property int tope: rango < 5 ? rangos[rango+1][0] : xp
    Shell { id: sh }
    function cargar() { sh.run("cat \"" + archivo + "\"", (o, c) => { if (c === 0 && o.trim()) try { const d = JSON.parse(o); lista = d.lista || []; xp = d.xp || 0 } catch (e) { return } cargado = true }) }
    function guardar() { if (cargado) sh.run("printf %s " + sh.q(JSON.stringify({xp: xp, lista: lista})) + " > \"" + archivo + "\"") }
    function nueva(t, r) { lista = lista.concat([{t: t, r: r}]); guardar() }
    function quitar(i, cumplida) { if (cumplida) xp += puntos[lista[i].r] || 0; lista = lista.filter((_, k) => k !== i); guardar() }
    Component.onCompleted: cargar()

    fullRepresentation: Item {
        implicitWidth: 400; implicitHeight: 440
        Layout.minimumWidth: 300; Layout.minimumHeight: 280
        Pergamino {
            anchors.fill: parent; varilla: 22
            ColumnLayout {
                anchors.fill: parent; anchors.margins: 16; anchors.topMargin: 20; spacing: 8
                T { Layout.alignment: Qt.AlignHCenter; text: "TABLÓN DE MISIONES"; font.pixelSize: 22; color: "#241a12" }
                RowLayout {
                    T { text: root.rangos[root.rango][1]; font.pixelSize: 16; color: "#b54f00" }
                    Rectangle { Layout.fillWidth: true; height: 14; radius: 7; color: "#cdb880"; border.color: "#6b3a1e"
                        Rectangle { x: 2; y: 2; height: 10; radius: 5; color: "#e06000"; readonly property real d: root.rangos[root.rango][0]; width: Math.max(10, (parent.width-4)*(root.tope > d ? (root.xp-d)/(root.tope-d) : 1)); Behavior on width { NumberAnimation { duration: 400 } } } }
                    T { text: root.xp+" XP"; font.pixelSize: 13; color: "#241a12" }
                }
                ListView {
                    id: lv
                    Layout.fillWidth: true; Layout.fillHeight: true; clip: true; spacing: 5; model: root.lista
                    QQC.ScrollBar.vertical: QQC.ScrollBar {}
                    T { visible: lv.count === 0; anchors.centerIn: parent; horizontalAlignment: Text.AlignHCenter; text: "Sin misiones.\nEscribe una abajo."; font.family: "Reggae One"; font.pixelSize: 16; color: "#8a6f48" }
                    delegate: Rectangle {
                        id: m
                        required property int index
                        required property var modelData
                        width: lv.width; height: Math.max(40, tx.implicitHeight+14); radius: 5; color: mh.hovered ? "#ffe2b8" : "#f7ecd2"; border.color: "#b89a63"
                        HoverHandler { id: mh }
                        Rectangle { id: sello; x: 7; anchors.verticalCenter: parent.verticalCenter; width: 28; height: 28; radius: 14; color: root.tinte[m.modelData.r] || "#5f8f3e"; T { anchors.centerIn: parent; text: m.modelData.r; font.pixelSize: 15 } }
                        T { id: tx; anchors { left: sello.right; leftMargin: 10; right: ok.left; rightMargin: 6; verticalCenter: parent.verticalCenter } wrapMode: Text.Wrap; text: m.modelData.t; font.family: "Reggae One"; font.pixelSize: 15; color: "#241a12" }
                        T { id: ok; anchors { right: no.left; rightMargin: 8; verticalCenter: parent.verticalCenter } text: "✔"; font.pixelSize: 19; color: ma.containsMouse ? "#3f7a2a" : "#a08a66"; MouseArea { id: ma; anchors.fill: parent; anchors.margins: -6; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.quitar(m.index, true) } }
                        T { id: no; anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter } text: "✕"; font.pixelSize: 16; color: mb.containsMouse ? "#c8202f" : "#a08a66"; MouseArea { id: mb; anchors.fill: parent; anchors.margins: -5; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.quitar(m.index, false) } }
                    }
                }
                RowLayout {
                    spacing: 8
                    Rectangle { id: rb; property int i: 0; readonly property string r: "DCBAS"[i]; width: 34; height: 34; radius: 17; color: root.tinte[r]; border.color: "#241a12"; border.width: 2; T { anchors.centerIn: parent; text: rb.r; font.pixelSize: 17 } MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: rb.i = (rb.i+1)%5 } }
                    Rectangle { Layout.fillWidth: true; height: 34; radius: 5; color: "#f7ecd2"; border.color: inp.activeFocus ? "#e06000" : "#6b3a1e"; border.width: 2
                        TextInput { id: inp; anchors.fill: parent; anchors.margins: 8; verticalAlignment: TextInput.AlignVCenter; clip: true; maximumLength: 120; color: "#241a12"; selectionColor: "#e06000"; font.family: "Reggae One"; font.pixelSize: 15
                            onAccepted: if (text.trim() && root.cargado) { root.nueva(text.trim(), rb.r); text = "" }
                            T { visible: !inp.text && !inp.activeFocus; anchors.verticalCenter: parent.verticalCenter; text: "Nueva misión…"; font: inp.font; color: "#a08a66" } } }
                }
            }
        }
    }
}
