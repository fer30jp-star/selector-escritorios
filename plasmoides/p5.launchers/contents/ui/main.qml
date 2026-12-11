import QtQuick
import QtQuick.Controls as QQC
import QtQuick.Layouts
import org.kde.plasma.plasmoid
import org.kde.kirigami as Kirigami

PlasmoidItem {
    id: root
    toolTipMainText: "Lanzadores"
    Juegos { id: datos }
    onExpandedChanged: if (root.expanded) datos.load()
    readonly property var grupos: ["Tiendas", "Emulación", "Herramientas"]
    function abrir(id) { root.expanded = false; datos.launch(id) }

    compactRepresentation: MouseArea {
        hoverEnabled: true
        onClicked: root.expanded = !root.expanded
        Image { anchors.fill: parent; anchors.margins: 1; source: "icono.svg"; sourceSize: Qt.size(96,96); fillMode: Image.PreserveAspectFit; rotation: parent.containsMouse ? -8 : 0; scale: parent.containsMouse ? 1.12 : 1; Behavior on rotation { NumberAnimation { duration: 100 } } }
    }
    fullRepresentation: Item {
        Layout.preferredWidth: 470; Layout.preferredHeight: Math.min(680, col.implicitHeight + 16)
        Layout.minimumWidth: 420; Layout.minimumHeight: 320
        Flickable {
            anchors.fill: parent; contentHeight: col.implicitHeight; clip: true
            QQC.ScrollBar.vertical: QQC.ScrollBar {}
            ColumnLayout {
                id: col
                width: parent.width; spacing: 8
                Ransom { text: "EQUIPO"; size: 34; Layout.alignment: Qt.AlignHCenter; rotation: -2 }
                Repeater {
                    model: root.grupos
                    ColumnLayout {
                        id: gr
                        required property string modelData
                        readonly property var items: datos.launchers.filter(l => l.group === modelData)
                        visible: items.length > 0; spacing: 4; Layout.fillWidth: true
                        Skew { Layout.preferredWidth: tt.implicitWidth + 40; Layout.preferredHeight: 28; slant: 10; color: "#e60012"
                            T { id: tt; anchors.centerIn: parent; text: gr.modelData.toUpperCase(); font.pixelSize: 17 } }
                        GridLayout {
                            columns: 3; columnSpacing: 2; rowSpacing: 4; Layout.fillWidth: true
                            Repeater {
                                model: gr.items
                                Item {
                                    id: it
                                    required property var modelData
                                    Layout.fillWidth: true; Layout.preferredWidth: 100; implicitHeight: 92
                                    rotation: ma.containsMouse ? -3 : 0; scale: ma.containsMouse ? 1.06 : 1; z: ma.containsMouse ? 2 : 0
                                    Behavior on scale { NumberAnimation { duration: 90; easing.type: Easing.OutBack } }
                                    Skew { anchors.fill: parent; anchors.margins: 2; slant: 14; color: ma.containsMouse ? "#f6f4ef" : "#1d1d1d"; border: ma.containsMouse ? "#e60012" : "#f6f4ef"; borderWidth: 2; shadow: ma.containsMouse ? "#e60012" : "transparent"; shadowOffset: 4 }
                                    Kirigami.Icon { anchors.horizontalCenter: parent.horizontalCenter; y: 12; width: 42; height: 42; source: datos.icono(it.modelData.icon) }
                                    T { anchors { left: parent.left; right: parent.right; bottom: parent.bottom; bottomMargin: 9; leftMargin: 12; rightMargin: 16 } horizontalAlignment: Text.AlignHCenter; elide: Text.ElideRight; text: it.modelData.name; font.family: "Bebas Neue"; font.pixelSize: 18; color: ma.containsMouse ? "#0b0b0b" : "#f6f4ef" }
                                    MouseArea { id: ma; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.abrir(it.modelData.id) }
                                }
                            }
                            // rellena la última fila para que las tarjetas no se estiren
                            Repeater { model: (3 - gr.items.length % 3) % 3; Item { Layout.fillWidth: true; Layout.preferredWidth: 100 } }
                        }
                    }
                }
            }
        }
    }
}
