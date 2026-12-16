    Datos { id: dat; intervalo: root.despierto ? cfg.intervalo : Math.max(cfg.intervalo, 5000) }
    property var hist: []
    Timer { interval: Math.max(500, cfg.intervalo); running: true; repeat: true; onTriggered: root.hist = root.hist.concat([[dat.cpu, dat.gpu]]).slice(-60) }
    fullRepresentation: Lienzo {
        id: f
        w: 420; h: cfg.grafica ? 400 : 290
        Layout.preferredWidth: w; Layout.preferredHeight: h
        Marco { anchors.fill: parent; titulo: tm.txt.hud; acento: root.acento; visibleMarco: cfg.marco; opacidad: cfg.opacidad/100
            Item {
                anchors.fill: parent
                Canvas { // corona de marcas que gira
                    id: marcas
                    width: 218; height: 218
                    onPaint: { const g = getContext("2d"); g.reset(); g.translate(109, 109); g.strokeStyle = root.acento; for (let i = 0; i < 72; i++) { const a = i*Math.PI/36, l = i%6 ? 5 : 11; g.globalAlpha = i%6 ? .35 : .9; g.lineWidth = i%6 ? 1 : 2; g.beginPath(); g.moveTo(106*Math.cos(a), 106*Math.sin(a)); g.lineTo((106-l)*Math.cos(a), (106-l)*Math.sin(a)); g.stroke() } }
                    Timer { interval: 60; running: f.visible; repeat: true; onTriggered: marcas.rotation = (marcas.rotation+0.15+dat.cpu*0.02)%360 }
                }
                Canvas {
                    id: aros
                    width: 218; height: 218
                    readonly property var v: [dat.cpu, dat.gpu, dat.ram, dat.vram]
                    onVChanged: requestPaint()
                    onPaint: { const g = getContext("2d"), c = [tm.cpu, tm.gpu, tm.ram, tm.vram]; g.reset(); g.translate(109, 109); g.lineCap = "butt"
                        for (let i = 0; i < 4; i++) { const r = 88-i*13; g.lineWidth = 9; g.globalAlpha = .18; g.strokeStyle = c[i]; g.beginPath(); g.arc(0, 0, r, -Math.PI*.5, Math.PI*1.1); g.stroke(); g.globalAlpha = 1; g.beginPath(); g.arc(0, 0, r, -Math.PI*.5, -Math.PI*.5+Math.PI*1.6*Math.max(.01, v[i]/100)); g.stroke() } }
                }
                Column { x: 109-width/2; y: 109-height/2; T { anchors.horizontalCenter: parent.horizontalCenter; text: Math.round(dat.cpu)+"%"; font.pixelSize: 30*tm.k } T { anchors.horizontalCenter: parent.horizontalCenter; text: Math.round(dat.temp)+"°C"; font.family: tm.fuente2; font.pixelSize: 18*tm.k; color: root.acento } }
                Column { x: 238; y: 14; spacing: 7
                    Repeater { model: [["CPU", dat.cpu+0, tm.cpu, "%"], ["GPU", dat.gpu+0, tm.gpu, "%"], ["RAM", dat.ram+0, tm.ram, "%"], ["VRAM", dat.vram+0, tm.vram, "%"], ["GPU °C", dat.tempGpu+0, tm.texto, "°"], ["DISCO", dat.disco+0, tm.suave, "%"]]
                        Row { required property var modelData; spacing: 8
                            Rectangle { width: 5; height: 24; color: modelData[2] }
                            T { width: 66; anchors.verticalCenter: parent.verticalCenter; text: modelData[0]; font.family: tm.fuente2; font.pixelSize: 19*tm.k }
                            T { anchors.verticalCenter: parent.verticalCenter; text: Math.round(modelData[1])+modelData[3]; font.pixelSize: 19*tm.k; color: modelData[2] } } } }
                Item { visible: cfg.grafica; y: 228; width: parent.width; height: 96
                    Rectangle { anchors.fill: parent; color: tm.id === "cae" ? Qt.alpha(tm.texto, 0.05) : "#30000000"; border.color: Qt.alpha(tm.id === "cae" ? tm.texto : "#ffffff", tm.id === "cae" ? 0.1 : 0.25); radius: tm.id === "cae" ? 14 : 0 }
                    Canvas { id: gr; anchors.fill: parent; anchors.margins: 2
                        Connections { target: root; function onHistChanged() { gr.requestPaint() } }
                        onPaint: { const g = getContext("2d"), h = root.hist; g.reset(); g.strokeStyle = tm.id === "cae" ? Qt.alpha(tm.texto, 0.1) : "#22ffffff"; for (let i = 1; i < 4; i++) { g.beginPath(); g.moveTo(0, height*i/4); g.lineTo(width, height*i/4); g.stroke() }
                            [[0, tm.cpu], [1, tm.gpu]].forEach(([k, col]) => { g.strokeStyle = col; g.lineWidth = 2; g.beginPath(); h.forEach((x, i) => { const px = width*(60-h.length+i)/59, py = height-2-(height-6)*x[k]/100; i ? g.lineTo(px, py) : g.moveTo(px, py) }); g.stroke() }) } } }
            }
        }
    }
