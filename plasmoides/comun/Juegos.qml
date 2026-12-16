import QtQuick
// Datos de `juegos lista` (Rust) y filtros
Item {
    id: j
    property var games: []
    property var sources: []
    property var launchers: []
    Shell { id: sh }
    function load() { sh.run("$HOME/.local/bin/juegos lista", (o, c) => { if (c === 0) { const d = JSON.parse(o); games = d.games; sources = d.sources; launchers = d.launchers
        const p = Object.assign({}, proton); for (const g of games) if (g.proton) p[g.id] = g.proton; proton = p } }) }
    // ---- ProtonDB: qué tal va cada juego en Linux (se pregunta al elegirlo y se guarda unos días)
    property var proton: ({})
    readonly property var conProton: ["steam", "heroic", "epic", "lutris"]
    function consultable(g) { return !!g && conProton.includes(g.source) }
    function protondb(g) {
        if (!consultable(g) || proton[g.id] !== undefined) return
        const p = Object.assign({}, proton); p[g.id] = null; proton = p   // null: preguntando
        sh.run("$HOME/.local/bin/juegos protondb " + sh.q(g.id), (o, c) => {
            const q = Object.assign({}, proton); let d = {}
            try { d = c === 0 ? JSON.parse(o) : {} } catch (e) {}
            q[g.id] = d[g.id] || {appid: "", tier: ""}; proton = q })
    }
    readonly property var niveles: ({platinum: ["PLATINO", "#b4c7dc"], gold: ["ORO", "#cfb53b"], silver: ["PLATA", "#a6a6a6"], bronze: ["BRONCE", "#cd7f32"], borked: ["NO FUNCIONA", "#ff3b3b"], pending: ["SIN NOTA", "#6f6f6f"]})
    // {texto, color, detalle, url} o null si aún no se sabe / no hay ficha
    function nivel(id) {
        const p = proton[id]
        if (!p || !p.appid) return null
        const n = p.nativo ? ["NATIVO", "#4cd964"] : niveles[p.tier] || (p.total ? niveles.pending : null)
        if (!n) return {texto: "SIN INFORMES", color: "#6f6f6f", detalle: "sin informes todavía", url: "https://www.protondb.com/app/" + p.appid}
        const partes = [p.nativo ? "nativo en Linux" + (p.tier && niveles[p.tier] ? " · Proton: " + niveles[p.tier][0].toLowerCase() : "") : n[0].toLowerCase()]
        if (p.total) partes.push(Math.round((p.score || 0)*100) + " % de " + p.total + (p.total === 1 ? " informe" : " informes"))
        if (p.trending && p.trending !== p.tier && niveles[p.trending]) partes.push("últimamente " + niveles[p.trending][0].toLowerCase())
        return {texto: n[0], color: n[1], detalle: partes.join(" · "), url: "https://www.protondb.com/app/" + p.appid}
    }
    function launch(id) { sh.run("$HOME/.local/bin/juegos lanzar " + sh.q(id)) }
    function norm(s) { return s.toLowerCase().normalize("NFD").replace(/[\u0300-\u036f]/g, "") }
    function query(src, text) {
        if (text) { const t = norm(text); return games.filter(g => norm(g.name).includes(t)) }
        if (src === "recientes") return games.filter(g => g.last > 0).sort((a, b) => b.last - a.last).slice(0, 20)
        return src === "todos" ? games : games.filter(g => g.source === src)
    }
    function nombre(src) { const s = sources.find(s => s.id === src); return s ? s.name : "" }
    // Launcher que corresponde a una fuente
    function launcherDe(src) {
        const id = {steam: "launcher:steam", heroic: "launcher:com.heroicgameslauncher.hgl", epic: "launcher:epic-games-launcher", lutris: "launcher:net.lutris.Lutris", prism: "launcher:org.prismlauncher.PrismLauncher", roblox: "launcher:org.vinegarhq.Sober", emuladores: "launcher:ES-DE"}[src]
        return launchers.find(l => l.id === id) || null
    }
    function icono(i) { return i && i.startsWith("/") ? "file://" + encodeURI(i) : i }
    function url(p) { return p ? "file://" + p.split("/").map(encodeURIComponent).join("/") : "" }
}
