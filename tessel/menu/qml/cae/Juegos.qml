import QtQuick
// Datos de `juegos lista` (Rust) y filtros
Item {
    id: j
    property var games: []
    property var sources: []
    property var launchers: []
    Shell { id: sh }
    function load() { sh.run("$HOME/.local/bin/juegos lista", (o, c) => { if (c === 0) { const d = JSON.parse(o); games = d.games; sources = d.sources; launchers = d.launchers } }) }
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
