import QtQuick
import Anfitrion
// TaskManager.VirtualDesktopInfo con los espacios de trabajo de tessel-wc
QtObject {
    readonly property var desktopIds: Espacios.desktopIds
    readonly property var desktopNames: Espacios.desktopNames
    readonly property var currentDesktop: Espacios.currentDesktop
    readonly property int numberOfDesktops: Espacios.numberOfDesktops
    function requestActivate(id) { Espacios.requestActivate(String(id)) }
    Component.onCompleted: Espacios.activar()
}
