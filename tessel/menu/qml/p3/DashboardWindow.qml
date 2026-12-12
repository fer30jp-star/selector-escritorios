import QtQuick
import QtQuick.Window
import org.kde.layershell as LS
import EscritorioPy
// Sustituye a Kicker.DashboardWindow: ventana layer-shell en la capa Overlay, a pantalla completa y con teclado exclusivo.
Window {
    id: w
    property color backgroundColor: "transparent"
    property var visualParent
    property Item keyEventProxy
    property Item mainItem
    signal keyEscapePressed()
    visible: false
    transientParent: null
    color: backgroundColor
    flags: Qt.FramelessWindowHint
    LS.Window.scope: "menu-escritorio"
    LS.Window.layer: LS.Window.LayerOverlay
    LS.Window.keyboardInteractivity: LS.Window.KeyboardInteractivityExclusive
    LS.Window.anchors: LS.Window.AnchorTop | LS.Window.AnchorBottom | LS.Window.AnchorLeft | LS.Window.AnchorRight
    LS.Window.exclusionZone: -1
    // la pantalla del panel donde se pulsó (menu-escritorio --pantalla); sin ella, la que elija el compositor
    LS.Window.screen: Destino.pantalla
    onMainItemChanged: if (mainItem) mainItem.parent = contentItem
    function toggle() { visible = !visible }
    onVisibleChanged: if (visible) { requestActivate(); if (keyEventProxy) keyEventProxy.forceActiveFocus() }
}
