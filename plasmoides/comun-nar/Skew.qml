import QtQuick
import QtQuick.Shapes
// Tablilla de madera o papel con las esquinas cortadas (misma interfaz que la pieza de Persona 5)
Item {
    id: s
    property color color: "#4a2c1a"
    property color border: "transparent"
    property real borderWidth: 0
    property real slant: 10
    property color shadow: "transparent"
    property real shadowOffset: 4
    readonly property real k: Math.min(slant*0.6, height*0.3, width*0.3)
    component Cut: ShapePath {
        property real o: 0
        joinStyle: ShapePath.MiterJoin
        startX: s.k+o; startY: o
        PathLine { x: s.width-s.k+o; y: o } PathLine { x: s.width+o; y: s.k+o } PathLine { x: s.width+o; y: s.height-s.k+o } PathLine { x: s.width-s.k+o; y: s.height+o }
        PathLine { x: s.k+o; y: s.height+o } PathLine { x: o; y: s.height-s.k+o } PathLine { x: o; y: s.k+o } PathLine { x: s.k+o; y: o }
    }
    Shape {
        anchors.fill: parent
        preferredRendererType: Shape.CurveRenderer
        Cut { o: s.shadowOffset; fillColor: s.shadow; strokeColor: "transparent" }
        Cut { fillColor: s.color; strokeColor: s.borderWidth > 0 ? s.border : "transparent"; strokeWidth: s.borderWidth }
    }
}
