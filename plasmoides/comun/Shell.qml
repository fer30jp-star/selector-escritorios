import QtQuick
import org.kde.plasma.plasma5support as P5S
// Ejecuta órdenes. `lanzar` las saca del grupo de plasmashell para que sobrevivan a un cambio de escritorio.
Item {
    property var cbs: ({})
    P5S.DataSource {
        id: ds
        engine: "executable"
        onNewData: (src, d) => { const cb = cbs[src]; delete cbs[src]; disconnectSource(src); if (cb) cb(d["stdout"], d["exit code"]) }
    }
    function q(s) { return "'" + String(s).replace(/'/g, "'\\''") + "'" }
    function run(cmd, cb) { if (cbs[cmd] !== undefined) return; cbs[cmd] = cb || null; ds.connectSource(cmd) }
    function lanzar(cmd) { run("systemd-run --user --collect --quiet --expand-environment=no -- sh -c " + q(cmd)) }
}
