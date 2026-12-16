    Datos { id: dat; intervalo: root.despierto ? cfg.intervalo : Math.max(cfg.intervalo, 5000) }
    readonly property var vals: [dat.cpu, dat.gpu, dat.ram, dat.vram, Math.min(100, dat.temp)]
    fullRepresentation: Lienzo {
        w: 340; h: 360
        Layout.preferredWidth: w; Layout.preferredHeight: h
        Marco { anchors.fill: parent; titulo: tm.txt.radar; acento: root.acento; visibleMarco: cfg.marco; opacidad: cfg.opacidad/100
            Item {
                id: zona
                anchors.fill: parent
                readonly property real r: Math.min(width, height)*0.36
                readonly property real cx: width/2
                readonly property real cy: height/2+8
                Canvas {
                    id: cv
                    anchors.fill: parent
                    property var v: [0, 0, 0, 0, 0]
                    Connections { target: root; function onValsChanged() { cv.v = cv.v.map((x, i) => x+(root.vals[i]-x)*0.6); cv.requestPaint() } }
                    onPaint: {
                        const g = getContext("2d"), n = 5, R = zona.r; g.reset(); g.translate(zona.cx, zona.cy)
                        const pt = (i, k) => [R*k*Math.sin(i*2*Math.PI/n), -R*k*Math.cos(i*2*Math.PI/n)]
                        const poly = ks => { g.beginPath(); for (let i = 0; i < n; i++) { const q = pt(i, ks(i)); i ? g.lineTo(q[0], q[1]) : g.moveTo(q[0], q[1]) } g.closePath() }
                        g.strokeStyle = tm.suave; g.lineWidth = 1; for (const k of [.25, .5, .75, 1]) { poly(() => k); g.stroke() }
                        for (let i = 0; i < n; i++) { const q = pt(i, 1); g.beginPath(); g.moveTo(0, 0); g.lineTo(q[0], q[1]); g.stroke() }
                        poly(i => .08+.92*v[i]/100); g.globalAlpha = .6; g.fillStyle = root.acento; g.fill(); g.globalAlpha = 1; g.strokeStyle = tm.texto; g.lineWidth = 3; g.stroke()
                        g.fillStyle = tm.gpu; for (let i = 0; i < n; i++) { const q = pt(i, .08+.92*v[i]/100); g.beginPath(); g.arc(q[0], q[1], 4, 0, 6.3); g.fill() }
                    }
                }
                Repeater { model: 5
                    Column { id: et; required property int index; readonly property real a: index*2*Math.PI/5
                        x: Math.max(-8, Math.min(zona.width-width+8, zona.cx+zona.r*1.3*Math.sin(a)-width/2)); y: zona.cy-zona.r*1.25*Math.cos(a)-height/2
                        T { anchors.horizontalCenter: parent.horizontalCenter; text: tm.ejes[et.index]; font.family: tm.fuente2; font.pixelSize: 16*tm.k }
                        T { anchors.horizontalCenter: parent.horizontalCenter; text: Math.round(root.vals[et.index])+(et.index === 4 ? "°" : "%"); font.pixelSize: 17*tm.k; color: root.acento } } }
            }
        }
    }
