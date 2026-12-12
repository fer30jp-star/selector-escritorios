import QtQuick
import org.kde.ksysguard.sensors as Sensors
// Estado del equipo
Item {
    id: d
    property int intervalo: 1500
    property bool activo: true
    component S: Sensors.Sensor { updateRateLimit: d.intervalo; enabled: d.activo }
    function n(s) { const v = Number(s.value); return isFinite(v) ? v : 0 }
    function pc(s) { return Math.max(0, Math.min(100, n(s))) }
    S { id: sCpu; sensorId: "cpu/all/usage" }
    S { id: sGpu; sensorId: "gpu/all/usage" }
    S { id: sRam; sensorId: "memory/physical/usedPercent" }
    S { id: sVu; sensorId: "gpu/all/usedVram" }
    S { id: sVt; sensorId: "gpu/all/totalVram" }
    S { id: sTc; sensorId: "cpu/all/averageTemperature" }
    S { id: sT0; sensorId: "gpu/gpu0/temperature" }
    S { id: sT1; sensorId: "gpu/gpu1/temperature" }
    S { id: sBa; sensorId: "network/all/download" }
    S { id: sSu; sensorId: "network/all/upload" }
    S { id: sDi; sensorId: "disk/all/usedPercent" }
    readonly property real cpu: pc(sCpu)
    readonly property real gpu: pc(sGpu)
    readonly property real ram: pc(sRam)
    readonly property real vram: n(sVt) > 0 ? Math.min(100, 100*n(sVu)/n(sVt)) : 0
    readonly property real disco: pc(sDi)
    readonly property real temp: n(sTc)
    readonly property real tempGpu: n(sT0) || n(sT1)
    readonly property string bajada: sBa.formattedValue || "0"
    readonly property string subida: sSu.formattedValue || "0"
    function de(m) { return m === "gpu" ? gpu : m === "ram" ? ram : m === "vram" ? vram : cpu }
}
