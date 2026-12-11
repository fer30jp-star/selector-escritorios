import QtQuick
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore

// Reloj grande para el escritorio, sin marco
PlasmoidItem {
    id: root
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground
    preferredRepresentation: fullRepresentation
    property date now: new Date()
    Timer { interval: 1000; running: true; repeat: true; onTriggered: root.now = new Date() }
    Plazos { id: pl }
    Timer { interval: 60000; running: true; repeat: true; triggeredOnStart: true; onTriggered: pl.cargar() }
    fullRepresentation: Lienzo {
        w: 500; h: 250
        Row { id: hm; anchors.horizontalCenter: parent.horizontalCenter; y: -14; spacing: 14
            T { id: h; text: Qt.formatTime(root.now, "hh AP").split(" ")[0]; font.pixelSize: 150; font.weight: Font.Bold; style: Text.Raised; styleColor: "#40000000" }
            Column { anchors.verticalCenter: parent.verticalCenter; spacing: 16; Repeater { model: 2; Rectangle { width: 18; height: 18; radius: 9; color: Pal.primario } } }
            T { text: Qt.formatTime(root.now, "mm"); font.pixelSize: 150; font.weight: Font.Bold; color: Pal.primario; style: Text.Raised; styleColor: "#40000000" }
            T { anchors.bottom: parent.bottom; anchors.bottomMargin: 40; text: Qt.formatTime(root.now, "AP"); font.pixelSize: 26; color: Pal.suave }
        }
        Vidrio { anchors.horizontalCenter: parent.horizontalCenter; y: 168; width: fe.implicitWidth+56; height: 46; radius: 23
            T { id: fe; anchors.centerIn: parent; text: ["Domingo","Lunes","Martes","Miércoles","Jueves","Viernes","Sábado"][root.now.getDay()]+" "+root.now.getDate()+" de "+["enero","febrero","marzo","abril","mayo","junio","julio","agosto","septiembre","octubre","noviembre","diciembre"][root.now.getMonth()]; font.pixelSize: 21 } }
        T { visible: pl.proximo !== ""; anchors.horizontalCenter: parent.horizontalCenter; y: 222; width: 480; horizontalAlignment: Text.AlignHCenter; elide: Text.ElideRight; font.pixelSize: 16; color: Pal.suave
            text: pl.proximo ? pl.datos[pl.proximo]+" · "+(pl.faltan(pl.proximo) === 0 ? "hoy" : "en "+pl.faltan(pl.proximo)+" días") : "" }
    }
}
