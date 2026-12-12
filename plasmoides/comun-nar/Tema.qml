import QtQuick
// Colores, letras y textos de Naruto para los widgets de `base`
QtObject {
    readonly property string id: "nar"
    readonly property color texto: "#f7ecd2"
    readonly property color fondo: "#241a12"
    readonly property color acento: "#ff7a00"
    readonly property color cpu: "#ff5a36"
    readonly property color gpu: "#ffcf3f"
    readonly property color ram: "#4fc3f7"
    readonly property color vram: "#c9a0ff"
    readonly property color suave: "#b59b72"
    readonly property string fuente: "Shojumaru"
    readonly property string fuente2: "Reggae One"
    readonly property real k: 0.74
    readonly property string personaje: "ninja"
    readonly property var ejes: ["NINJUTSU", "GENJUTSU", "TAIJUTSU", "CHAKRA", "RESISTENCIA"]
    readonly property var barras: ["NINJUTSU · CPU", "GENJUTSU · GPU", "CHAKRA · RAM", "SELLOS · VRAM"]
    readonly property string sonido: "circulo"
    readonly property var txt: ({sistema: "FICHA NINJA", clima: "CLIMA DE LA ALDEA", radar: "HABILIDADES", hud: "BYAKUGAN", musica: "ICHIRAKU RADIO", tiempo: "MODO SABIO", descanso: "DESCANSO", misiones: "MISIONES", plazo: "EXAMEN NINJA", sinPlazo: "SIN EXÁMENES", silencio: "SIN MÚSICA", acciones: "JUTSUS", sonido: "CHAKRA SONORO", notas: "ROLLO SECRETO", recientes: "ÚLTIMAS MISIONES"})
    readonly property var rangos: [[0, "Novato"], [50, "Ladrón"], [200, "Comodín"], [500, "As"], [1000, "Fantasma"], [2000, "Leyenda"]]
}
