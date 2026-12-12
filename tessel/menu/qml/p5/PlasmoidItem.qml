import QtQuick
// Sustituye a PlasmoidItem: solo guarda las propiedades que los menús asignan; nada se pinta.
Item {
    property var preferredRepresentation
    property bool activationTogglesExpanded
    property bool expanded
    property string toolTipMainText
    property string toolTipSubText
    property Component fullRepresentation
    property Component compactRepresentation
    readonly property Item fullRepresentationItem: null
}
