import QtQuick
// Icono de la barra con los colores del héroe
Image {
    id: i
    property string nombre
    property bool sobre: false
    readonly property var dibujos: ({
        waywallen: "<polygon points='4,9 46,4 43,41 1,44' fill='#f6f4ef'/><polygon points='7,12 43,8 40,38 4.500,40.500' fill='#0b0b0b'/><polygon points='6,36 17,20 25,30 31,23 40,34 39.800,37 5,39.500' fill='#e60012'/><polygon points='33,11 34.800,15 39,15 35.800,17.800 37,22 33.200,19.600 29.600,22.200 30.600,17.800 27.200,15.300 31.500,15' fill='#f6f4ef'/>",
        launchers: "<polygon points='3,6 46,3 44,43 1,45' fill='#f6f4ef'/><polygon points='6,9 43,6.500 41,40 4,42' fill='#0b0b0b'/><polygon points='10,13 22,12 21,23 9,24' fill='#e60012'/><polygon points='26,12 38,11 37,22 25,23' fill='#f6f4ef'/><polygon points='9,27 21,26 20,37 8,38' fill='#f6f4ef'/><polygon points='25,26 37,25 36,36 24,37' fill='#e60012'/>",
        juegos: "<polygon points='3,8 46,4 44,42 1,44' fill='#f6f4ef'/><polygon points='6,11 43,7.500 41,39 4,41' fill='#e60012'/><path d='M14 17 L34 16 Q41 17 41 27 Q41 36 36 35 Q33 34 30 29 L18 30 Q15 36 11 36 Q6 35 8 26 Q9 18 14 17Z' fill='#0b0b0b'/><path d='M13 21h3v3h3v3h-3v3h-3v-3h-3v-3h3z' fill='#f6f4ef'/><polygon points='33,18.500 34.300,21.500 37.500,21.700 35,23.800 35.800,27 33,25.200 30.200,27 31,23.800 28.500,21.700 31.700,21.500' fill='#f6f4ef'/>",
    })
    readonly property string claro: Pal.papel
    readonly property string oscuro: Pal.negro
    readonly property string tono: Pal.color
    source: "data:image/svg+xml;utf8," + encodeURIComponent("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 48 48' width='96' height='96'>" + (dibujos[nombre] || "").replace(/#f6f4ef/g, claro).replace(/#0b0b0b/g, oscuro).replace(/#e60012/g, tono) + "</svg>")
    sourceSize: Qt.size(96, 96); fillMode: Image.PreserveAspectFit
    rotation: sobre ? -8 : 0; scale: sobre ? 1.12 : 1
    Behavior on rotation { NumberAnimation { duration: 100 } }
}
