import QtQuick
QtObject {
    property var configuration: ({})
    property int formFactor: Types.Planar
    property int location: Types.Floating
    property int backgroundHints: Types.NoBackground
    signal activated()
}
