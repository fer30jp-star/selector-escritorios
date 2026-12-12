import QtQuick
// Colores, letras y textos de sobrios para los widgets de `base`
QtObject {
    readonly property string id: "esc"
    readonly property color texto: "#f2f4f8"
    readonly property color fondo: "#12141a"
    readonly property color acento: "#3f8cff"
    readonly property color cpu: "#3f8cff"
    readonly property color gpu: "#4fe0c0"
    readonly property color ram: "#b48cff"
    readonly property color vram: "#ff9f5a"
    readonly property color suave: "#8b93a3"
    readonly property string fuente: "Noto Sans"
    readonly property string fuente2: "Noto Sans"
    readonly property real k: 0.66
    readonly property string personaje: "robot"
    readonly property var ejes: ["CPU", "GPU", "RAM", "VRAM", "TEMP."]
    readonly property var barras: ["CPU", "GPU", "RAM", "VRAM"]
    readonly property string sonido: "onda"
    readonly property var txt: ({sistema: "Sistema", clima: "Tiempo", radar: "Rendimiento", hud: "Sistema", musica: "Reproduciendo", tiempo: "Concentración", descanso: "Descanso", misiones: "Pendientes", plazo: "Próxima fecha", sinPlazo: "Sin fechas", silencio: "Sin música", acciones: "Acciones", sonido: "Sonido", notas: "Notas", recientes: "Jugados recientemente"})
    readonly property var rangos: [[0, "Nivel 1"], [50, "Nivel 2"], [200, "Nivel 3"], [500, "Nivel 4"], [1000, "Nivel 5"], [2000, "Nivel 6"]]
}
