import QtQuick
// Título con contorno de tinta
Text {
    property real size: 60
    renderType: Text.CurveRendering; textFormat: Text.PlainText
    font.family: "Shojumaru"; font.pixelSize: size*0.8; color: "#ff8a1f"; style: Text.Outline; styleColor: "#241a12"
}
