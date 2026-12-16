    Datos { id: dat; intervalo: root.despierto ? cfg.intervalo : Math.max(cfg.intervalo, 5000) }
    readonly property real carga: dat.de(cfg.metrica)
    toolTipMainText: cfg.metrica.toUpperCase() + " " + Math.round(carga) + " %"
    fullRepresentation: Lienzo {
        id: f
        w: cfg.numero ? 230 : 124; h: 96
        Layout.minimumWidth: height*w/h*0.5; Layout.preferredWidth: height*w/h; Layout.preferredHeight: 96
        Personaje { id: per; x: 2; y: 3; width: 120; height: 90; renderStrategy: Canvas.Cooperative; quien: cfg.personaje === "auto" ? tm.personaje : cfg.personaje; acento: root.acento; dormido: root.carga < cfg.duerme }
        Timer { interval: 50; repeat: true; running: f.visible && !per.dormido; onTriggered: per.fase += 0.10+root.carga*0.0065 }
        T { visible: cfg.numero; x: 124; anchors.verticalCenter: parent.verticalCenter; width: 106; text: Math.round(root.carga)+"%"; font.pixelSize: 46*tm.k; style: root.enBarra || tm.id === "cae" ? Text.Normal : Text.Outline; styleColor: "#c0000000"; color: root.carga > 85 ? "#ff4a3a" : root.enBarra ? Kirigami.Theme.textColor : tm.texto }
        T { visible: cfg.numero; x: 126; y: 72; text: per.dormido ? "zZz" : cfg.metrica.toUpperCase(); font.pixelSize: 15*tm.k; color: root.acento; style: root.enBarra || tm.id === "cae" ? Text.Normal : Text.Outline; styleColor: "#c0000000" }
    }
