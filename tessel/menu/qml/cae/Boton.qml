import QtQuick
import org.kde.kirigami as Kirigami
// Botón redondo para la barra
Item {
    id: b
    property string icono
    property bool sobre: false
    property bool pulsado: false
    property bool relleno: false
    readonly property real lado: Math.min(width, height)
    Rectangle { anchors.centerIn: parent; width: b.lado*0.86; height: width; radius: b.sobre ? width*0.36 : width/2; color: b.relleno || b.sobre ? Pal.cont : "transparent"; opacity: b.pulsado ? 0.7 : 1
        Behavior on radius { NumberAnimation { duration: 180 } } Behavior on color { ColorAnimation { duration: 160 } } }
    Kirigami.Icon { anchors.centerIn: parent; width: Math.round(b.lado*0.56); height: width; isMask: true; color: Pal.texto; source: b.icono; scale: b.sobre ? 1.1 : 1; Behavior on scale { NumberAnimation { duration: 140; easing.type: Easing.OutBack } } }
}
