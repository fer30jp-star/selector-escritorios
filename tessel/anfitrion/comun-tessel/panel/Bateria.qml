import QtQuick
import Anfitrion
// org.kde.plasma.battery: /sys/class/power_supply; sin batería no se muestra.
Boton {
    id: b
    property int nivel: Anfitrion.bateria()
    oculto: nivel < 0
    Timer { interval: 60000; repeat: true; running: b.nivel >= 0; onTriggered: b.nivel = Anfitrion.bateria() }
    icono: "battery-level-" + Math.min(100, Math.round(Math.max(0, nivel) / 10) * 10) + "-symbolic"
    orden: "/usr/lib/tessel/tessel-battery --popup --popup-edge %borde --popup-offset %desp"
}
