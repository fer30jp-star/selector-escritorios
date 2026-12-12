pragma Singleton
import QtQuick
// Paleta de cristal: clara u oscura según el esquema de colores del escritorio
QtObject {
    readonly property SystemPalette sistema: SystemPalette {}
    readonly property bool oscuro: sistema.window.hslLightness < 0.5
    readonly property color texto: oscuro ? "#ece9f4" : "#1d2033"
    readonly property color suave: oscuro ? "#9a97aa" : "#5d6380"
    readonly property color fondo: oscuro ? "#08080b" : "#f6f8ff"
    readonly property color vidrio: oscuro ? "#b8060609" : "#94eef2ff"   // tarjetas sueltas en el escritorio
    readonly property color marco: oscuro ? "#a8050507" : "#94eef2ff"     // barra y marco de la pantalla
    readonly property color tarjeta: oscuro ? "#12ffffff" : "#8cffffff"   // tarjetas sobre vidrio
    readonly property color tarjeta2: oscuro ? "#1a1a21" : "#dfe5f8"
    readonly property color trazo: oscuro ? "#1effffff" : "#241d2033"
    readonly property color canto: oscuro ? "#2effffff" : "#ccffffff"
    readonly property color hueco: oscuro ? "#40000000" : "#30ffffff"
    readonly property color velo: oscuro ? "#8c030305" : "#66e8edff"
    readonly property color primario: oscuro ? "#b9b4ff" : "#4b5bd6"
    readonly property color sobre: oscuro ? "#17143a" : "#ffffff"          // texto sobre primario
    readonly property color cont: oscuro ? "#3d3a72" : "#ccd3ff"           // fondo de lo elegido; encima va `texto`
    readonly property color cian: oscuro ? "#84dcec" : "#157f9c"
    readonly property color rosa: oscuro ? "#f3a6cf" : "#c2558f"
    readonly property color ambar: oscuro ? "#f5cf86" : "#a86a00"
    readonly property string letra: "Rubik"
}
