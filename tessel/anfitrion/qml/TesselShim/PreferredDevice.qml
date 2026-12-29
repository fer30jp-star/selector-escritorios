pragma Singleton
import QtQuick
import Anfitrion
// PV.PreferredDevice.sink de plasma-pa: volume (0..65536) y muted, servidos por wpctl desde Python
QtObject {
    readonly property QtObject sink: Volumen
    Component.onCompleted: Volumen.activar()
}
