import QtQuick
import Anfitrion
// Sensors.Sensor de ksysguard, para los ids que da el anfitrión (Sensores en proveedores.py)
QtObject {
    id: s
    property string sensorId
    property int updateRateLimit: 1500
    property bool enabled: true
    property int ficha: 0
    readonly property var mapa: ({"cpu/all/usage": "cpu", "gpu/all/usage": "gpu", "memory/physical/usedPercent": "ram",
        "cpu/all/averageTemperature": "temp", "gpu/gpu0/temperature": "tempGpu", "gpu/gpu1/temperature": "tempGpu",
        "network/all/download": "bajada", "network/all/upload": "subida", "disk/all/usedPercent": "disco"})
    readonly property string clave: mapa[sensorId] || ""
    readonly property var value: clave ? Sensores[clave] : 0
    readonly property string formattedValue: clave === "bajada" || clave === "subida" ? value : Math.round(value) + (clave.startsWith("temp") ? " °C" : " %")
    function alta() { if (ficha) Sensores.anular(ficha); ficha = enabled && clave ? Sensores.suscribir(updateRateLimit) : 0 }
    onUpdateRateLimitChanged: alta()
    onEnabledChanged: alta()
    onClaveChanged: alta()
    Component.onCompleted: alta()
    Component.onDestruction: if (ficha) Sensores.anular(ficha)
}
