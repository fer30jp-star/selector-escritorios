import QtQuick
import QtQuick.Shapes
// Paralelogramo con borde y sombra opcionales
Item {
    id: s
    property color color: "#0b0b0b"
    property color border: "transparent"
    property real borderWidth: 0
    property real slant: 10
    property color shadow: "transparent"
    property real shadowOffset: 5
    Shape {
        anchors.fill: parent
        preferredRendererType: Shape.CurveRenderer
        ShapePath { fillColor: s.shadow; strokeColor: "transparent"; startX: s.slant+s.shadowOffset; startY: s.shadowOffset
            PathLine { x: s.width+s.shadowOffset; y: s.shadowOffset } PathLine { x: s.width-s.slant+s.shadowOffset; y: s.height+s.shadowOffset } PathLine { x: s.shadowOffset; y: s.height+s.shadowOffset } PathLine { x: s.slant+s.shadowOffset; y: s.shadowOffset } }
        ShapePath { fillColor: s.color; strokeColor: s.borderWidth>0 ? s.border : "transparent"; strokeWidth: s.borderWidth; joinStyle: ShapePath.MiterJoin; startX: s.slant; startY: 0
            PathLine { x: s.width; y: 0 } PathLine { x: s.width-s.slant; y: s.height } PathLine { x: 0; y: s.height } PathLine { x: s.slant; y: 0 } }
    }
}
