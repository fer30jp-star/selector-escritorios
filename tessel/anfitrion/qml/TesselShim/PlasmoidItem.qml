import QtQuick
// Lo que los widgets usan de PlasmoidItem. `plasmoid` sustituye al adjunto `Plasmoid` (widgets.py --destino tessel cambia `Plasmoid.` por `plasmoid.`).
Item {
    id: _pi
    property var tesselConfig: ({})
    property int tesselFormFactor: Types.Planar
    readonly property PlasmoidInfo plasmoid: PlasmoidInfo { configuration: _pi.tesselConfig; formFactor: _pi.tesselFormFactor }
    property Component fullRepresentation
    property Component compactRepresentation
    property Component preferredRepresentation: null
    property bool expanded: false
    property bool hideOnWindowDeactivate: false
    property string toolTipMainText
    property string toolTipSubText
    readonly property Item representacion: _carga.item
    Loader { id: _carga; anchors.fill: parent; sourceComponent: _pi.preferredRepresentation || _pi.fullRepresentation }
}
