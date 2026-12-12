import QtQuick
// Colores, letras y textos de Persona 3 para los widgets de `base`
QtObject {
    readonly property string id: "p3"
    readonly property color texto: "#eaf6ff"
    readonly property color fondo: "#06102a"
    readonly property color acento: "#1e9bff"
    readonly property color cpu: "#3db8ff"
    readonly property color gpu: "#fff0a0"
    readonly property color ram: "#5ce1ff"
    readonly property color vram: "#9a7cff"
    readonly property color suave: "#8aa0c4"
    readonly property string fuente: "Barlow Condensed"
    readonly property string fuente2: "Barlow Semi Condensed"
    readonly property real k: 0.95
    readonly property string personaje: "robot"
    readonly property var ejes: ["ACADÉMICO", "ENCANTO", "VALOR", "CPU", "GPU"]
    readonly property var barras: ["CPU", "GPU", "HP · RAM", "SP · VRAM"]
    readonly property string sonido: "espejo"
    readonly property var txt: ({sistema: "ESTADO", clima: "PREVISIÓN", radar: "PARÁMETROS", hud: "ANÁLISIS", musica: "REPRODUCIENDO", tiempo: "HORA OSCURA", descanso: "DORMITORIO", misiones: "SOLICITUDES", plazo: "LUNA LLENA", sinPlazo: "SIN FECHAS", silencio: "SIN MÚSICA", acciones: "COMANDOS", sonido: "ONDA", notas: "DIARIO", recientes: "PARTIDAS RECIENTES"})
    readonly property var rangos: [[0, "Novato"], [50, "Miembro"], [200, "Líder"], [500, "As"], [1000, "Wild Card"], [2000, "Leyenda"]]
}
