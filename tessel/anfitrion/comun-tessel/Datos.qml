import QtQuick
import Anfitrion
// Igual que comun/Datos.qml, pero leyendo /proc y /sys desde el anfitrión en vez de ksysguard.
Item {
    id: d
    property int intervalo: 1500
    property bool activo: true
    property int ficha: 0
    function alta() { if (ficha) Sensores.anular(ficha); ficha = activo ? Sensores.suscribir(intervalo) : 0 }
    onIntervaloChanged: alta()
    onActivoChanged: alta()
    Component.onCompleted: alta()
    Component.onDestruction: if (ficha) Sensores.anular(ficha)
    readonly property real cpu: Sensores.cpu
    readonly property real gpu: Sensores.gpu
    readonly property real ram: Sensores.ram
    readonly property real vram: Sensores.vram
    readonly property real disco: Sensores.disco
    readonly property real temp: Sensores.temp
    readonly property real tempGpu: Sensores.tempGpu
    readonly property string bajada: Sensores.bajada
    readonly property string subida: Sensores.subida
    function de(m) { return m === "gpu" ? gpu : m === "ram" ? ram : m === "vram" ? vram : cpu }
}
