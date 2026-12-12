import QtQuick
// Colores, letras y textos de Caelestia para los widgets de `base`
QtObject {
    readonly property string id: "cae"
    readonly property color texto: Pal.texto
    readonly property color fondo: Pal.fondo
    readonly property color acento: Pal.primario
    readonly property color cpu: Pal.primario
    readonly property color gpu: Pal.cian
    readonly property color ram: Pal.rosa
    readonly property color vram: Pal.ambar
    readonly property color suave: Pal.suave
    readonly property string fuente: "Rubik"
    readonly property string fuente2: "Rubik"
    readonly property real k: 0.72
    readonly property string personaje: "gato"
    readonly property var ejes: ["CPU", "GPU", "RAM", "VRAM", "Temp."]
    readonly property var barras: ["CPU", "GPU", "RAM", "VRAM"]
    readonly property string sonido: "barras"
    readonly property var txt: ({sistema: "Sistema", clima: "Tiempo", radar: "Rendimiento", hud: "Sistema", musica: "Reproduciendo", tiempo: "Concentración", descanso: "Descanso", misiones: "Pendientes", plazo: "Próxima fecha", sinPlazo: "Sin fechas", silencio: "Nada sonando", acciones: "Acciones", sonido: "Sonido", notas: "Notas", recientes: "Jugados recientemente"})
    readonly property var rangos: [[0, "Cuarzo"], [50, "Amatista"], [200, "Zafiro"], [500, "Ópalo"], [1000, "Diamante"], [2000, "Constelación"]]
}
