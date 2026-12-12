import QtQuick
import Anfitrion
// org.kde.plasma.volume: icono según el volumen de wpctl; clic = globo de audio de Tessel, rueda = ±5 %.
Boton {
    id: v
    Component.onCompleted: Volumen.activar()
    icono: Volumen.muted || Volumen.volume <= 0 ? "audio-volume-muted-symbolic"
         : Volumen.volume < 34 ? "audio-volume-low-symbolic" : Volumen.volume < 67 ? "audio-volume-medium-symbolic" : "audio-volume-high-symbolic"
    orden: "/usr/lib/tessel/tessel-audio --popup --popup-edge %borde --popup-offset %desp"
    onWheel: w => { Volumen.volume = Math.max(0, Math.min(100, Volumen.volume + (w.angleDelta.y > 0 ? 5 : -5))) }
}
