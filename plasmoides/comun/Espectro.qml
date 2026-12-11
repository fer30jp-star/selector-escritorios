import QtQuick
// Niveles de lo que suena (0-100, 48 bandas). El programa `sonido` arranca solo y se apaga cuando nadie pregunta.
Item {
    id: e
    property bool activo: true
    property var niveles: []
    property int vacios: 0
    property double ultimo: 0
    readonly property bool suena: vacios < 25
    Shell { id: sh }
    Timer { interval: e.suena ? 40 : 250; repeat: true; running: e.activo; onTriggered: e.pedir() }
    property bool espera: false
    Timer { id: limite; interval: 1500; onTriggered: e.espera = false }
    function pedir() {
        if (espera) return
        espera = true; limite.restart()
        const x = new XMLHttpRequest()
        x.onreadystatechange = () => {
            if (x.readyState !== XMLHttpRequest.DONE) return
            espera = false
            if (x.status !== 200) { vacios = 25; const t = Date.now(); if (t-ultimo > 5000) { ultimo = t; sh.lanzar("\"$HOME/.local/bin/sonido\"") } return }
            const v = x.responseText.split(" ").map(Number)
            vacios = v.some(n => n > 0) ? 0 : Math.min(25, vacios+1)
            niveles = v
        }
        x.open("GET", "http://127.0.0.1:47831/"); x.send()
    }
}
