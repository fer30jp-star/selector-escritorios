import QtQuick
import QtQuick.Layouts
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore

PlasmoidItem {
    id: root
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground
    preferredRepresentation: compactRepresentation
    property date now: new Date()
    property string sel: ""
    Timer { interval: 1000; running: true; repeat: true; onTriggered: root.now = new Date() }
    Plazos { id: plazos }
    readonly property var fuente: plazos
    onExpandedChanged: if (root.expanded) { sel = plazos.clave(now); plazos.cargar() }
    toolTipMainText: ["Domingo","Lunes","Martes","Miércoles","Jueves","Viernes","Sábado"][now.getDay()]+" "+now.getDate()+" de "+["enero","febrero","marzo","abril","mayo","junio","julio","agosto","septiembre","octubre","noviembre","diciembre"][now.getMonth()]
    toolTipSubText: plazos.proximo ? "Faltan " + plazos.faltan(plazos.proximo) + " días: " + plazos.datos[plazos.proximo] : ""
    compactRepresentation: MouseArea {
        id: cr
        readonly property bool vert: Plasmoid.formFactor === PlasmaCore.Types.Vertical
        hoverEnabled: true
        Layout.minimumHeight: vert ? col.height+22 : 0; Layout.preferredHeight: vert ? col.height+22 : -1; Layout.maximumHeight: vert ? col.height+22 : -1
        Layout.minimumWidth: vert ? 0 : fila.width+26; Layout.preferredWidth: vert ? -1 : fila.width+26
        onClicked: root.expanded = !root.expanded
        Rectangle { anchors.centerIn: parent; width: cr.vert ? Math.min(parent.width-12, 40) : parent.width; height: cr.vert ? parent.height-4 : parent.height*0.8; radius: Math.min(width, height)/2; color: cr.containsMouse ? Pal.cont : Pal.trazo; Behavior on color { ColorAnimation { duration: 160 } } }
        Column { id: col; visible: cr.vert; anchors.centerIn: parent; spacing: -1
            T { anchors.horizontalCenter: parent.horizontalCenter; text: Qt.formatTime(root.now, "hh AP").split(" ")[0]; font.pixelSize: 18; font.weight: Font.DemiBold; color: Pal.primario }
            T { anchors.horizontalCenter: parent.horizontalCenter; text: Qt.formatTime(root.now, "mm"); font.pixelSize: 18; font.weight: Font.DemiBold }
            T { anchors.horizontalCenter: parent.horizontalCenter; text: Qt.formatTime(root.now, "AP"); font.pixelSize: 10; color: Pal.suave }
            Item { width: 22; height: 7; Rectangle { anchors.centerIn: parent; width: 18; height: 2; radius: 1; color: Pal.suave; opacity: 0.6 } }
            T { anchors.horizontalCenter: parent.horizontalCenter; text: ["dom","lun","mar","mié","jue","vie","sáb"][root.now.getDay()]; font.pixelSize: 11; color: Pal.suave }
            T { anchors.horizontalCenter: parent.horizontalCenter; text: root.now.getDate(); font.pixelSize: 15 } }
        Row { id: fila; visible: !cr.vert; anchors.centerIn: parent; spacing: 10
            T { anchors.verticalCenter: parent.verticalCenter; text: Qt.formatTime(root.now, "h:mm AP"); font.pixelSize: cr.height*0.4; font.weight: Font.DemiBold; color: Pal.primario }
            T { anchors.verticalCenter: parent.verticalCenter; text: ["Domingo","Lunes","Martes","Miércoles","Jueves","Viernes","Sábado"][root.now.getDay()]+" "+root.now.getDate()+" de "+["enero","febrero","marzo","abril","mayo","junio","julio","agosto","septiembre","octubre","noviembre","diciembre"][root.now.getMonth()]; font.pixelSize: cr.height*0.32; color: Pal.suave } }
    }
    fullRepresentation: Item {
        Layout.preferredWidth: 420; Layout.preferredHeight: 500; Layout.minimumWidth: 360; Layout.minimumHeight: 440
        Mes { id: cal; anchors { fill: parent; margins: 8; bottomMargin: 92 } now: new Date(root.now.getFullYear(), root.now.getMonth(), root.now.getDate()); plazos: root.fuente; sel: root.sel; onElegido: k => { root.sel = k; nota.text = root.fuente.datos[k] || ""; nota.forceActiveFocus() }
            Connections { target: root; function onExpandedChanged() { if (root.expanded) cal.alHoy() } } }
        Rectangle { id: pie; anchors { left: parent.left; right: parent.right; bottom: parent.bottom; margins: 8 } height: 72; radius: 22; color: Pal.tarjeta; border.width: nota.activeFocus ? 1.5 : 0; border.color: Pal.primario
            readonly property int f: root.sel ? root.fuente.faltan(root.sel) : 0
            T { id: sd; x: 20; y: 12; text: root.sel ? Number(root.sel.split("-")[2])+" de "+cal.meses[Number(root.sel.split("-")[1])-1].toLowerCase() : ""; font.pixelSize: 14; color: Pal.primario; font.weight: Font.DemiBold }
            T { anchors { right: parent.right; rightMargin: 20; top: sd.top } font.pixelSize: 13; color: Pal.suave; text: pie.f === 0 ? "hoy" : pie.f < 0 ? "ya pasó" : pie.f === 1 ? "falta 1 día" : "faltan "+pie.f+" días" }
            TextInput { id: nota; anchors { left: parent.left; right: parent.right; bottom: parent.bottom; leftMargin: 20; rightMargin: 20; bottomMargin: 13 } clip: true; color: Pal.texto; selectionColor: Pal.cont; font.family: Pal.letra; font.pixelSize: 16; maximumLength: 60; text: root.fuente.datos[root.sel] || ""; onAccepted: root.fuente.poner(root.sel, text.trim())
                T { visible: !nota.text && !nota.activeFocus; text: "Escribe un plazo y pulsa Enter"; font: nota.font; color: Pal.suave } } }
    }
}
