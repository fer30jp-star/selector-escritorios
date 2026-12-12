import QtQuick
// Colores, letras y textos de Persona 5 para los widgets de `base`
QtObject {
    readonly property string id: "p5"
    readonly property color texto: "#f6f4ef"
    readonly property color fondo: "#0b0b0b"
    readonly property color acento: "#e60012"
    readonly property color cpu: "#ff2a3a"
    readonly property color gpu: "#ffcf3f"
    readonly property color ram: "#4fc3f7"
    readonly property color vram: "#c9a0ff"
    readonly property color suave: "#9a9590"
    readonly property string fuente: "Anton"
    readonly property string fuente2: "Bebas Neue"
    readonly property real k: 1
    readonly property string personaje: "gato"
    readonly property var ejes: ["CONOCIMIENTO", "DESTREZA", "VALOR", "ENCANTO", "AMABILIDAD"]
    readonly property var barras: ["CPU", "GPU", "HP · RAM", "SP · VRAM"]
    readonly property string sonido: "barras"
    readonly property var txt: ({sistema: "ESTADO", clima: "PRONÓSTICO", radar: "ATRIBUTOS", hud: "NAVEGADOR", musica: "EN EL CAFÉ", tiempo: "INFILTRACIÓN", descanso: "REFUGIO", misiones: "PETICIONES", plazo: "FECHA LÍMITE", sinPlazo: "SIN OBJETIVOS", silencio: "SIN MÚSICA", acciones: "COMANDOS", sonido: "RUIDO", notas: "CUADERNO", recientes: "PARTIDAS RECIENTES"})
    readonly property var rangos: [[0, "Novato"], [50, "Ladrón"], [200, "Comodín"], [500, "As"], [1000, "Fantasma"], [2000, "Leyenda"]]
}
