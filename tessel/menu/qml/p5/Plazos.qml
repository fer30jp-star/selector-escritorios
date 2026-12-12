import QtQuick
// Fechas marcadas, compartidas por todos los calendarios: {"2026-12-25": "texto"}
Item {
    id: pl
    property var datos: ({})
    readonly property string archivo: "$HOME/.local/share/escritorios/plazos.json"
    Shell { id: sh }
    function cargar() { sh.run("cat \"" + archivo + "\"", (o, c) => { if (c === 0) try { datos = JSON.parse(o) } catch (e) {} }) }
    function clave(d) { const p = n => (n < 10 ? "0" : "") + n; return d.getFullYear() + "-" + p(d.getMonth() + 1) + "-" + p(d.getDate()) }
    function poner(k, texto) {
        const n = Object.assign({}, datos)
        if (texto) n[k] = texto; else delete n[k]
        datos = n
        sh.run("printf %s " + sh.q(JSON.stringify(n)) + " > \"" + archivo + "\"")
    }
    function faltan(k) { const [y, m, d] = k.split("-").map(Number), h = new Date(); return Math.round((Date.UTC(y, m-1, d) - Date.UTC(h.getFullYear(), h.getMonth(), h.getDate())) / 86400000) }
    readonly property string proximo: Object.keys(datos).filter(k => faltan(k) >= 0).sort()[0] || ""
    Component.onCompleted: cargar()
}
