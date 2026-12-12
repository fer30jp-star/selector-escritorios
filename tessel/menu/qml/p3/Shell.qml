import QtQuick
import Anfitrion
// Igual que comun/Shell.qml (más ExitType=cgroup, para que lo que lance siga vivo cuando sh termine), pero con QProcess desde el anfitrión en vez del motor executable de plasma5support.
Item {
    property var cbs: ({})
    Connections {
        target: Ejecutor
        function onTerminado(cmd, salida, codigo) { if (!(cmd in cbs)) return; const cb = cbs[cmd]; delete cbs[cmd]; if (cb) cb(salida, codigo) }
    }
    function q(s) { return "'" + String(s).replace(/'/g, "'\\''") + "'" }
    function run(cmd, cb) { if (cbs[cmd] !== undefined) return; cbs[cmd] = cb || null; Ejecutor.ejecutar(cmd) }
    function lanzar(cmd) { run("systemd-run --user --collect --quiet -p ExitType=cgroup --expand-environment=no -- sh -c " + q(cmd)) }
}
