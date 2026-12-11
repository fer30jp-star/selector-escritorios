import QtQuick
// Título de Persona 3: cursiva blanca con sombra cian desplazada (misma interfaz que las letras recortadas de P5)
Item {
    id: r
    property string text: ""
    property real size: 60
    implicitWidth: t.implicitWidth+size*0.2; implicitHeight: size*1.3
    width: implicitWidth; height: implicitHeight
    Text { renderType: Text.CurveRendering; x: r.size*0.07; y: r.size*0.07; text: r.text; color: "#1e9bff"; font: t.font }
    Text { id: t; renderType: Text.CurveRendering; text: r.text; color: "#eaf6ff"; font.family: "Barlow Condensed"; font.italic: true; font.bold: true; font.pixelSize: r.size*1.05; font.letterSpacing: r.size*0.02 }
}
