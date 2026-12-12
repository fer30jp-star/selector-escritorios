import QtQuick
import Anfitrion
// Mpris2Model de plasma-private-mpris: solo currentPlayer, servido por playerctl desde Python
QtObject {
    readonly property QtObject currentPlayer: Reproductor.hayReproductor ? Reproductor : null
    Component.onCompleted: Reproductor.activar()
}
