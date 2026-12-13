pragma Singleton
import QtQuick
// Héroe del escritorio y sus colores. Los dos principales salen del esquema del sistema, que cambia solo al elegir
// otro héroe; ese cambio avisa de que hay que volver a leer los demás datos.
Item {
    id: p
    SystemPalette { id: sistema }
    readonly property color color: sistema.highlight
    readonly property color negro: sistema.base
    readonly property color papel: "#f8f6f0"
    property color segundo: "#ffcf3f"
    property color acento: color
    property color claro: Qt.lighter(color, 1.5)
    property var heroe: ({nombre: "", grupo: "", id: "", emblema: []})
    readonly property color hondo: Qt.tint(color, "#66000000")
    readonly property color placa: gris(0.08)
    readonly property color suave: gris(0.62)
    function gris(t) { return Qt.tint(negro, Qt.alpha(papel, t)) }
    // pasa a texto «rgba(…)» para los lienzos
    function a(c, t) { return "rgba(" + Math.round(c.r*255) + "," + Math.round(c.g*255) + "," + Math.round(c.b*255) + "," + t + ")" }
    Shell { id: sh }
    function cargar() { sh.run("\"$HOME/.local/bin/temas\" heroe", (o, c) => { if (c !== 0) return; const h = JSON.parse(o); segundo = h.paleta.segundo; claro = h.paleta.claro; acento = h.paleta.acento; heroe = h }) }
    Component.onCompleted: cargar()
    onColorChanged: t.restart()
    onNegroChanged: t.restart()
    Timer { id: t; interval: 300; onTriggered: p.cargar() }
}
