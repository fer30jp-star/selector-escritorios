import QtQuick
// Colores, letras y textos de Marvel para los widgets de `base`
QtObject {
    readonly property string id: "mar"
    readonly property color texto: Pal.papel
    readonly property color fondo: Pal.negro
    readonly property color acento: Pal.acento
    readonly property color cpu: Pal.claro
    readonly property color gpu: Pal.segundo
    readonly property color ram: "#5fc8f0"
    readonly property color vram: "#c9a0ff"
    readonly property color suave: Pal.suave
    readonly property string fuente: "Bangers"
    readonly property string fuente2: "Bebas Neue"
    readonly property real k: 0.95
    readonly property string personaje: "robot"
    readonly property var ejes: ["FUERZA", "ENERGÍA", "MENTE", "AGILIDAD", "TEMPLE"]
    readonly property var barras: ["CPU", "GPU", "RAM", "VRAM"]
    readonly property string sonido: "barras"
    readonly property var txt: ({sistema: "ESTADO", clima: "CIELO DE HOY", radar: "PODERES", hud: "CENTRO DE MANDO", musica: "SUENA", tiempo: "ENTRENAMIENTO", descanso: "DESCANSO", misiones: "MISIONES", plazo: "PRÓXIMO NÚMERO", sinPlazo: "SIN FECHAS", silencio: "SIN MÚSICA", acciones: "ACCIÓN", sonido: "¡BOOM!", notas: "GUION", recientes: "ÚLTIMAS AVENTURAS"})
    readonly property var rangos: [[0, "Recluta"], [50, "Aliado"], [200, "Héroe"], [500, "Superhéroe"], [1000, "Vengador"], [2000, "Leyenda"]]
}
