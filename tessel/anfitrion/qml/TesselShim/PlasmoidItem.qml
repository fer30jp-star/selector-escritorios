import QtQuick
import org.kde.kirigami as Kirigami
// Lo que los widgets usan de PlasmoidItem. `plasmoid` sustituye al adjunto `Plasmoid` (widgets.py --destino tessel cambia `Plasmoid.` por `plasmoid.`).
// En un panel (formFactor Horizontal/Vertical) muestra la representación compacta, como Plasma; si no hay, un icono.
// Con la compacta, `expanded` abre la completa en el globo del panel (tesselPanel.globo).
Item {
    id: _pi
    property var tesselConfig: ({})
    property int tesselFormFactor: Types.Planar
    property int tesselLocation: Types.Floating
    property string tesselIcono: "plasma"
    property var tesselPanel: null
    readonly property PlasmoidInfo plasmoid: PlasmoidInfo { configuration: _pi.tesselConfig; formFactor: _pi.tesselFormFactor; location: _pi.tesselLocation }
    property Component fullRepresentation
    property Component compactRepresentation
    property Component preferredRepresentation: null
    property bool expanded: false
    property bool hideOnWindowDeactivate: false
    property bool activationTogglesExpanded: true
    property string toolTipMainText
    property string toolTipSubText
    readonly property bool enPanel: tesselFormFactor === Types.Horizontal || tesselFormFactor === Types.Vertical
    readonly property bool compacta: enPanel && _carga.sourceComponent !== fullRepresentation
    readonly property Item representacion: _carga.item
    Component {
        id: _defecto
        MouseArea {
            onClicked: _pi.expanded = !_pi.expanded
            Kirigami.Icon { anchors.fill: parent; anchors.margins: Math.round(Math.min(parent.width, parent.height) * 0.18); source: _pi.tesselIcono }
        }
    }
    Loader {
        id: _carga; anchors.fill: parent
        sourceComponent: !_pi.enPanel ? (_pi.preferredRepresentation || _pi.fullRepresentation)
                       : (_pi.preferredRepresentation && _pi.preferredRepresentation === _pi.fullRepresentation) ? _pi.fullRepresentation
                       : (_pi.compactRepresentation || _defecto)
    }
    onExpandedChanged: if (compacta && tesselPanel) tesselPanel.globo(_pi, expanded)
}
