import QtQuick
// Calendario de un mes con los plazos marcados
Item {
    id: m
    property date now: new Date()
    property int mes: now.getMonth()
    property int anio: now.getFullYear()
    property var plazos
    property string sel: ""
    property bool cabecera: true
    signal elegido(string clave)
    readonly property string hoy: plazos ? plazos.clave(now) : ""
    readonly property var meses: ["Enero","Febrero","Marzo","Abril","Mayo","Junio","Julio","Agosto","Septiembre","Octubre","Noviembre","Diciembre"]
    readonly property int inicio: (new Date(anio, mes, 1).getDay()+6)%7
    readonly property int total: new Date(anio, mes+1, 0).getDate()
    readonly property int filas: Math.ceil((inicio+total)/7)
    readonly property real alto: cabecera ? 34 : 0
    readonly property real cw: width/7
    readonly property real ch: (height-alto-24)/filas
    readonly property real fs: Math.min(cw, ch)*0.42
    function mover(n) { const d = new Date(anio, mes+n, 1); mes = d.getMonth(); anio = d.getFullYear() }
    function alHoy() { mes = now.getMonth(); anio = now.getFullYear() }
    WheelHandler { onWheel: e => m.mover(e.angleDelta.y > 0 ? -1 : 1) }
    Item { visible: m.cabecera; width: parent.width; height: 30
        T { x: 8; anchors.verticalCenter: parent.verticalCenter; text: m.meses[m.mes]+" "+m.anio; font.pixelSize: 17; font.weight: Font.DemiBold; color: Pal.primario; MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: m.alHoy() } }
        Row { anchors.right: parent.right; spacing: 2
            Repeater { model: [["‹", -1], ["›", 1]]
                Rectangle { id: fl; required property var modelData; width: 30; height: 30; radius: 15; color: fm.containsMouse ? Pal.cont : "transparent"; T { anchors.centerIn: parent; text: fl.modelData[0]; font.pixelSize: 20 } MouseArea { id: fm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: m.mover(fl.modelData[1]) } } } } }
    Repeater { model: ["L","M","X","J","V","S","D"]
        T { required property int index; required property string modelData; x: index*m.cw; y: m.alto; width: m.cw; horizontalAlignment: Text.AlignHCenter; text: modelData; font.pixelSize: 13; color: index > 4 ? Pal.rosa : Pal.suave } }
    Repeater { model: m.total
        Item { id: d; required property int index
            readonly property int pos: m.inicio+index
            readonly property string k: m.plazos ? m.plazos.clave(new Date(m.anio, m.mes, index+1)) : ""
            readonly property string aviso: m.plazos ? m.plazos.datos[k] || "" : ""
            readonly property bool esHoy: k === m.hoy
            x: (pos%7)*m.cw; y: m.alto+24+Math.floor(pos/7)*m.ch; width: m.cw; height: m.ch
            Rectangle { anchors.centerIn: parent; width: Math.min(parent.width, parent.height)*0.9; height: width; radius: d.k === m.sel && !d.esHoy ? width*0.34 : width/2; color: d.esHoy ? Pal.primario : d.k === m.sel ? Pal.cont : dm.containsMouse ? Pal.trazo : "transparent"; border.width: d.aviso && !d.esHoy ? 1.5 : 0; border.color: Pal.ambar }
            T { anchors.centerIn: parent; text: d.index+1; font.pixelSize: Math.max(11, m.fs); color: d.esHoy ? Pal.sobre : d.k < m.hoy ? Pal.suave : d.pos%7 > 4 ? Pal.rosa : Pal.texto }
            MouseArea { id: dm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: m.elegido(d.k) } } }
}
