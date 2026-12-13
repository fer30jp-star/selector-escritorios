import QtQuick
import QtQuick.Controls as QQC
import QtQuick.Layouts
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore

// Héroe del escritorio: en la barra, su emblema; en el escritorio, su ficha. Los dos abren la lista para elegir otro.
PlasmoidItem {
    id: root
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground
    readonly property bool enBarra: Plasmoid.formFactor === PlasmaCore.Types.Horizontal || Plasmoid.formFactor === PlasmaCore.Types.Vertical
    preferredRepresentation: enBarra ? compactRepresentation : fullRepresentation
    toolTipMainText: Pal.heroe.nombre || "Héroe"
    toolTipSubText: "Clic: elegir · Clic central: al azar"
    property var lista: []
    property string filtro: ""
    property string cambiando: ""   // id que se está poniendo
    property string nota: ""
    property bool eligiendo: false
    // sin acentos, para que «capitan» encuentre a Capitán América
    function llano(s) { return s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase() }
    readonly property var visibles: { const f = llano(filtro.trim()); return f ? lista.filter(h => llano(h.nombre + " " + h.grupo).includes(f)) : lista }
    Shell { id: sh }
    function cargar() { filtro = ""; nota = ""; Pal.cargar(); sh.run("\"$HOME/.local/bin/temas\" heroes", (o, c) => { if (c === 0) lista = JSON.parse(o); else nota = "No pude leer la lista de héroes" }) }
    function poner(id) {
        if (cambiando) return
        cambiando = id; nota = ""
        sh.run("\"$HOME/.local/bin/temas\" heroe " + sh.q(id) + " 2>&1", (o, c) => { cambiando = ""; if (c !== 0) nota = o.trim().split("\n").pop() || "No pude cambiar de héroe"; else { eligiendo = false; if (enBarra) expanded = false } Pal.cargar() })
    }
    onExpandedChanged: if (root.expanded) cargar()

    compactRepresentation: MouseArea {
        id: cr
        acceptedButtons: Qt.LeftButton | Qt.MiddleButton
        hoverEnabled: true
        onClicked: m => { if (m.button === Qt.MiddleButton) root.poner("azar"); else root.expanded = !root.expanded }
        Chapa { anchors.fill: parent; anchors.margins: 1; capas: Pal.heroe.emblema; fondo: cr.containsMouse ? Pal.negro : Pal.color; filo: Pal.segundo; scale: cr.containsMouse ? 1.1 : 1; Behavior on scale { NumberAnimation { duration: 100 } }
            SequentialAnimation on opacity { running: root.cambiando !== ""; loops: Animation.Infinite; alwaysRunToEnd: true; NumberAnimation { to: 0.3; duration: 350 } NumberAnimation { to: 1; duration: 350 } } }
    }

    component Btn: Rectangle {
        id: b
        property string texto
        signal pulsado()
        Layout.fillWidth: true; implicitWidth: bt.implicitWidth+24; implicitHeight: 38
        color: bm.containsMouse ? Pal.segundo : Pal.color; border.color: Pal.papel; border.width: 2
        T { id: bt; anchors.centerIn: parent; text: b.texto; font.pixelSize: 19; color: bm.containsMouse ? Pal.negro : Pal.papel }
        MouseArea { id: bm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: b.pulsado() }
    }

    fullRepresentation: Item {
        id: f
        readonly property bool rejilla: root.enBarra || root.eligiendo
        Layout.preferredWidth: root.enBarra ? 560 : 352; Layout.preferredHeight: root.enBarra ? 640 : 416
        Layout.minimumWidth: root.enBarra ? 420 : 200; Layout.minimumHeight: root.enBarra ? 420 : 240
        Marco { anchors.fill: parent; titulo: f.rejilla ? "ELIGE TU HÉROE" : (Pal.heroe.grupo || "").toUpperCase()
            // ficha
            ColumnLayout { anchors.fill: parent; visible: !f.rejilla; spacing: 8
                Item { Layout.fillWidth: true; Layout.fillHeight: true
                    Chapa { anchors.centerIn: parent; width: Math.min(parent.width, parent.height); height: width; capas: Pal.heroe.emblema; filo: Pal.segundo } }
                T { Layout.fillWidth: true; Layout.preferredHeight: 46; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter; text: (Pal.heroe.nombre || "").toUpperCase(); font.pixelSize: 42; fontSizeMode: Text.Fit; minimumPixelSize: 14 }
                RowLayout { Layout.fillWidth: true; spacing: 8
                    Btn { texto: "ELEGIR"; onPulsado: { root.cargar(); root.eligiendo = true } }
                    Btn { texto: root.cambiando ? "…" : "AL AZAR"; onPulsado: root.poner("azar") } }
                T { Layout.fillWidth: true; visible: root.nota; text: root.nota; font.family: "Bebas Neue"; font.pixelSize: 15; color: Pal.segundo; elide: Text.ElideRight }
            }
            // lista
            ColumnLayout { anchors.fill: parent; visible: f.rejilla; spacing: 8
                RowLayout { Layout.fillWidth: true; spacing: 8
                    Rectangle { Layout.fillWidth: true; implicitHeight: 38; color: Pal.placa; border.color: inp.activeFocus ? Pal.segundo : Pal.papel; border.width: 2
                        TextInput { id: inp; anchors.fill: parent; anchors.leftMargin: 12; anchors.rightMargin: 12; verticalAlignment: TextInput.AlignVCenter; clip: true; color: Pal.papel; selectionColor: Pal.color; font.family: "Bebas Neue"; font.pixelSize: 19; text: root.filtro; onTextEdited: root.filtro = text
                            onAccepted: if (root.visibles.length) root.poner(root.visibles[0].id)
                            Keys.onEscapePressed: { if (root.filtro) root.filtro = ""; else if (root.enBarra) root.expanded = false; else root.eligiendo = false }
                            Connections { target: root; function onFiltroChanged() { if (inp.text !== root.filtro) inp.text = root.filtro } function onExpandedChanged() { if (root.expanded) inp.forceActiveFocus() } } }
                        T { visible: !inp.text; anchors.fill: inp; verticalAlignment: Text.AlignVCenter; elide: Text.ElideRight; text: "Buscar por nombre o equipo…"; font: inp.font; color: Pal.suave } }
                    Btn { Layout.fillWidth: false; texto: "AL AZAR"; onPulsado: root.poner("azar") }
                    Btn { visible: !root.enBarra; Layout.fillWidth: false; texto: "✕"; onPulsado: root.eligiendo = false } }
                GridView { id: g; Layout.fillWidth: true; Layout.fillHeight: true; clip: true; model: root.visibles; reuseItems: true
                    cellWidth: Math.floor(width/Math.max(2, Math.floor(width/118))); cellHeight: 122
                    QQC.ScrollBar.vertical: QQC.ScrollBar {}
                    delegate: Item { id: d
                        required property var modelData
                        readonly property bool puesto: modelData.id === Pal.heroe.id
                        width: g.cellWidth; height: g.cellHeight; z: dm.containsMouse ? 2 : 0
                        Rectangle { anchors.fill: parent; anchors.margins: 4; color: d.modelData.color; border.color: dm.containsMouse || d.puesto ? Pal.segundo : Pal.papel; border.width: dm.containsMouse || d.puesto ? 4 : 2; scale: dm.containsMouse ? 1.04 : 1; clip: true
                            Behavior on scale { NumberAnimation { duration: 90 } }
                            Rectangle { x: -20; y: parent.height*0.42; width: parent.width+40; height: parent.height; rotation: -8; color: "#55000000"; antialiasing: true }
                            Emblema { anchors.horizontalCenter: parent.horizontalCenter; y: 12; width: 58; height: 58; capas: d.modelData.emblema; tinta: d.modelData.segundo
                                SequentialAnimation on opacity { running: root.cambiando === d.modelData.id; loops: Animation.Infinite; alwaysRunToEnd: true; NumberAnimation { to: 0.2; duration: 300 } NumberAnimation { to: 1; duration: 300 } } }
                            T { anchors { left: parent.left; right: parent.right; bottom: parent.bottom; margins: 6; bottomMargin: 7 } height: 30; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter; text: d.modelData.nombre; wrapMode: Text.WordWrap; font.pixelSize: 17; fontSizeMode: Text.Fit; minimumPixelSize: 10; lineHeight: 0.85; color: "#f8f6f0"; style: Text.Outline; styleColor: "#101014" } }
                        MouseArea { id: dm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.poner(d.modelData.id) } } }
                T { Layout.fillWidth: true; text: root.nota || (root.visibles.length ? root.visibles.length + " héroes" : "Ninguno con ese nombre"); font.family: "Bebas Neue"; font.pixelSize: 16; color: Pal.segundo; elide: Text.ElideRight }
            }
        }
    }
}
