import QtQuick
// Barra de segmentos luminosos
Row {
    id: b
    property real valor: 0
    property color colorBarra: "#3f8cff"
    readonly property int n: 24
    spacing: 3
    Repeater { model: b.n
        Rectangle { required property int index; width: (b.width-(b.n-1)*3)/b.n; height: b.height; radius: 2; color: index < b.valor/100*b.n ? b.colorBarra : "#26ffffff"; Behavior on color { ColorAnimation { duration: 250 } } } }
}
