    Espectro { id: es; activo: cfg.estilo !== "volumen" && root.despierto }
    readonly property string estilo: cfg.estilo === "auto" ? (enBarra && tm.sonido === "circulo" ? "barras" : tm.sonido) : cfg.estilo
    readonly property var salida: PV.PreferredDevice.sink
    readonly property real volumen: salida ? salida.volume/65536 : 0
    readonly property bool mudo: !!salida && salida.muted
    function poner(v) { if (salida) { salida.volume = Math.round(Math.max(0, Math.min(1, v))*65536); if (v > 0) salida.muted = false } }
    function silenciar() { if (salida) salida.muted = !salida.muted }
    toolTipMainText: mudo ? "Silenciado" : "Volumen " + Math.round(volumen*100) + " %"
    toolTipSubText: "Rueda: volumen · clic central: silenciar"
    fullRepresentation: MouseArea {
        id: f
        readonly property bool vertical: Plasmoid.formFactor === PlasmaCore.Types.Vertical
        readonly property bool conMarco: cfg.marco && !root.enBarra
        readonly property bool conVolumen: cfg.volumen && !root.enBarra && root.estilo !== "volumen"
        Layout.minimumWidth: root.enBarra && !vertical ? cfg.ancho : 80
        Layout.preferredWidth: root.enBarra ? (vertical ? -1 : cfg.ancho) : 480
        Layout.maximumWidth: root.enBarra && !vertical ? cfg.ancho : -1
        Layout.minimumHeight: root.enBarra && vertical ? cfg.ancho : 20
        Layout.preferredHeight: root.enBarra ? (vertical ? cfg.ancho : -1) : 200
        acceptedButtons: root.enBarra ? Qt.LeftButton | Qt.MiddleButton : Qt.MiddleButton
        onClicked: root.silenciar()
        onWheel: w => root.poner(root.volumen+(w.angleDelta.y > 0 ? 0.05 : -0.05))
        Loader { anchors.fill: parent; active: f.conMarco; sourceComponent: Marco { titulo: tm.txt.sonido; acento: root.acento; opacidad: cfg.opacidad/100 } }
        Item {
            anchors { fill: parent; leftMargin: f.conMarco ? 34 : 3; rightMargin: f.conMarco ? 34 : 3; topMargin: f.conMarco ? 50 : 3; bottomMargin: f.conMarco ? 32 : 3 }
            opacity: root.mudo ? 0.4 : 1
            Canvas {
                id: cv
                visible: root.estilo !== "volumen"
                anchors { fill: parent; bottomMargin: f.conVolumen ? 34 : 0 }
                renderStrategy: Canvas.Cooperative
                property var v: []
                Connections { target: es; enabled: cv.visible
                    function onNivelesChanged() {
                        // Se agrupan las 48 bandas en las columnas pedidas
                        const s = es.niveles, n = Math.max(4, cfg.barras), o = []
                        for (let i = 0; i < n; i++) { let m = 0; const a = Math.floor(i*s.length/n), b = Math.max(a+1, Math.floor((i+1)*s.length/n)); for (let k = a; k < b; k++) m = Math.max(m, s[k]); o.push(Math.min(1, m/100*cfg.fuerza/100)) }
                        cv.v = o; cv.requestPaint()
                    } }
                onPaint: {
                    const g = getContext("2d"), n = Math.max(1, v.length), w = width, h = height; g.reset()
                    const c2 = root.enBarra && tm.id === "nar" ? "#c8202f" : tm.gpu, grad = (x0, y0, x1, y1) => { const q = g.createLinearGradient(x0, y0, x1, y1); q.addColorStop(0, root.acento); q.addColorStop(1, cfg.degradado ? c2 : root.acento); return q }
                    const val = i => v[i] || 0
                    if (root.estilo === "espejo") {
                        g.fillStyle = grad(0, h/2, 0, 0); const p = w/n
                        for (let i = 0; i < n; i++) { const a = Math.max(1, val(Math.abs(Math.floor(n/2)-i)*2 % n)*h/2); g.fillRect(i*p+p*.15, h/2-a, p*.7, 2*a) }
                    } else if (root.estilo === "onda") {
                        for (const [k, al] of [[1, .9], [.62, .5], [.32, .3]]) {
                            g.globalAlpha = al; g.fillStyle = grad(0, 0, w, 0); g.beginPath(); g.moveTo(0, h)
                            let px = 0, py = h-val(0)*h*k*.95-1; g.lineTo(px, py)
                            for (let i = 1; i < n; i++) { const x = i*w/(n-1), y = h-val(i)*h*k*.95-1; g.quadraticCurveTo(px, py, (px+x)/2, (py+y)/2); px = x; py = y }
                            g.lineTo(px, py); g.lineTo(w, h); g.closePath(); g.fill()
                        }
                    } else if (root.estilo === "circulo") {
                        const R = Math.min(w, h)/2, r = R*.5; g.translate(w/2, h/2); g.lineCap = "round"; g.lineWidth = Math.max(1.5, 2.2*r/n)
                        g.strokeStyle = root.acento; g.globalAlpha = .35; g.beginPath(); g.arc(0, 0, r*.9, 0, 6.3); g.stroke(); g.globalAlpha = 1
                        const bajo = (val(0)+val(1)+val(2))/3; g.fillStyle = root.acento; g.beginPath(); g.arc(0, 0, r*(.25+.5*bajo), 0, 6.3); g.fill()
                        for (let s = -1; s < 2; s += 2) for (let i = 0; i < n; i++) { const a = -Math.PI/2+s*Math.PI*(i+.5)/n, q = r+Math.max(.02, val(i))*(R-r-g.lineWidth); g.strokeStyle = cfg.degradado && val(i) > .6 ? c2 : root.acento; g.beginPath(); g.moveTo(r*Math.cos(a), r*Math.sin(a)); g.lineTo(q*Math.cos(a), q*Math.sin(a)); g.stroke() }
                    } else if (root.estilo === "puntos") {
                        const p = w/n, fil = Math.max(3, Math.round(h/Math.max(5, Math.min(p, 12)))), q = h/fil
                        for (let i = 0; i < n; i++) for (let j = 0; j < fil; j++) { const on = j < Math.round(val(i)*fil); if (!on && j) { g.globalAlpha = .12 } else g.globalAlpha = 1; const t = j/fil; g.fillStyle = !cfg.degradado ? root.acento : t > .8 ? "#ff4a3a" : t > .55 ? c2 : root.acento; g.fillRect(i*p+p*.14, h-(j+1)*q+q*.14, p*.72, q*.72) }
                    } else { // barras; las de Persona 5 van inclinadas
                        const p = w/n, sk = tm.id === "p5" ? Math.min(h*.12, 14) : 0; g.fillStyle = grad(0, h, 0, 0)
                        for (let i = 0; i < n; i++) { const a = Math.max(2, val(i)*h), x = i*(w-sk)/n, b = (w-sk)/n*.72; g.beginPath(); g.moveTo(x, h); g.lineTo(x+sk*a/h, h-a); g.lineTo(x+sk*a/h+b, h-a); g.lineTo(x+b, h); g.closePath(); g.fill() }
                    }
                }
            }
            // volumen: icono, barra que se arrastra y porcentaje
            Row {
                id: fv
                visible: f.conVolumen || root.estilo === "volumen"
                anchors { left: parent.left; right: parent.right; bottom: f.conVolumen ? parent.bottom : undefined; verticalCenter: f.conVolumen ? undefined : parent.verticalCenter }
                height: Math.min(28, parent.height); spacing: 10
                Kirigami.Icon { id: iv; width: fv.height; height: width; isMask: true; color: root.enBarra ? Kirigami.Theme.textColor : tm.texto; source: root.mudo ? "audio-volume-muted-symbolic" : root.volumen > 0.6 ? "audio-volume-high-symbolic" : "audio-volume-medium-symbolic"
                    MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: root.silenciar() } }
                Item { width: fv.width-iv.width-tv.width-20; height: fv.height
                    Barra { anchors.verticalCenter: parent.verticalCenter; width: parent.width; height: Math.min(16, fv.height); valor: root.volumen*100; colorBarra: root.acento }
                    MouseArea { id: mv; anchors.fill: parent; cursorShape: Qt.PointingHandCursor; preventStealing: true; onPressed: m => root.poner(m.x/width); onPositionChanged: m => { if (pressed) root.poner(m.x/width) } } }
                T { id: tv; width: 46; anchors.verticalCenter: parent.verticalCenter; horizontalAlignment: Text.AlignRight; text: Math.round(root.volumen*100)+"%"; font.pixelSize: 19*tm.k; color: root.enBarra ? Kirigami.Theme.textColor : tm.texto }
            }
        }
    }
