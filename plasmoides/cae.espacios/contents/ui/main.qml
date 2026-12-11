import QtQuick
import QtQuick.Layouts
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore
import org.kde.taskmanager as TaskManager

// Escritorios virtuales en una pastilla, como los «workspaces» de Caelestia
PlasmoidItem {
    id: root
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground
    preferredRepresentation: fullRepresentation
    TaskManager.VirtualDesktopInfo { id: vd }
    readonly property var ids: vd.desktopIds
    readonly property int actual: ids.indexOf(vd.currentDesktop)
    function ir(i) { const n = ids.length; vd.requestActivate(ids[(i+n)%n]) }
    toolTipMainText: "Espacio " + (actual+1) + " de " + ids.length
    toolTipSubText: "Clic o rueda para cambiar"
    fullRepresentation: MouseArea {
        id: f
        readonly property bool vert: Plasmoid.formFactor !== PlasmaCore.Types.Horizontal
        readonly property real g: (vert ? width : height)*0.62
        readonly property real paso: g
        readonly property real largo: root.ids.length*paso+8
        Layout.minimumHeight: vert ? largo : 0; Layout.preferredHeight: vert ? largo : -1; Layout.maximumHeight: vert ? largo : -1
        Layout.minimumWidth: vert ? 0 : largo; Layout.preferredWidth: vert ? -1 : largo; Layout.maximumWidth: vert ? -1 : largo
        property int acu: 0
        onWheel: w => { acu += w.angleDelta.y; if (Math.abs(acu) >= 120) { root.ir(root.actual+(acu > 0 ? -1 : 1)); acu = 0 } }
        Rectangle { id: caja; anchors.centerIn: parent; width: f.vert ? f.g+8 : f.largo; height: f.vert ? f.largo : f.g+8; radius: (f.g+8)/2; color: Pal.trazo
            Rectangle { id: ind; x: 4+(f.vert ? 0 : Math.max(0, root.actual)*f.paso); y: 4+(f.vert ? Math.max(0, root.actual)*f.paso : 0); width: f.g; height: f.g; radius: f.g/2; color: Pal.primario
                Behavior on x { NumberAnimation { duration: 280; easing.type: Easing.OutBack } } Behavior on y { NumberAnimation { duration: 280; easing.type: Easing.OutBack } } }
            Repeater { model: root.ids.length
                Item { id: e; required property int index; x: 4+(f.vert ? 0 : index*f.paso); y: 4+(f.vert ? index*f.paso : 0); width: f.g; height: f.g
                    T { anchors.centerIn: parent; text: e.index+1; font.pixelSize: f.g*0.48; font.weight: Font.DemiBold; color: root.actual === e.index ? Pal.sobre : Pal.texto }
                    MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: root.ir(e.index) } } }
        }
    }
}
