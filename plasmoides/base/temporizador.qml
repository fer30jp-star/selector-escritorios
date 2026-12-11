    property bool descanso: false
    property bool corre: false
    property double fin: 0
    property int resta: total
    property int hechos: 0
    readonly property int total: (descanso ? cfg.minDescanso : cfg.minTrabajo)*60
    onTotalChanged: if (!corre) resta = total
    function alternar() { if (corre) { corre = false } else { fin = Date.now()+resta*1000; corre = true } }
    function reiniciar() { corre = false; descanso = false; resta = total }
    Timer { interval: 250; repeat: true; running: root.corre; onTriggered: {
        root.resta = Math.max(0, Math.ceil((root.fin-Date.now())/1000))
        if (root.resta > 0) return
        root.corre = false
        if (!root.descanso) root.hechos++
        sh.run("notify-send -a Escritorio "+sh.q(root.descanso ? "¡De vuelta!" : "¡Bien hecho! Toca descansar")+" "+sh.q(root.descanso ? tm.txt.tiempo : tm.txt.descanso))
        root.descanso = !root.descanso; root.resta = root.total
        if (cfg.seguir) root.alternar()
    } }
    fullRepresentation: Lienzo {
        w: 330; h: 250
        Layout.preferredWidth: w; Layout.preferredHeight: h
        Marco { anchors.fill: parent; titulo: root.descanso ? tm.txt.descanso : tm.txt.tiempo; acento: root.acento; visibleMarco: cfg.marco; opacidad: cfg.opacidad/100
            Column {
                anchors.centerIn: parent; spacing: 8; width: parent.width
                T { anchors.horizontalCenter: parent.horizontalCenter; text: Math.floor(root.resta/60)+":"+("0"+root.resta%60).slice(-2); font.pixelSize: 68*tm.k; color: root.corre ? tm.texto : tm.suave }
                Barra { width: parent.width; height: 14; valor: 100*(1-root.resta/root.total); colorBarra: root.descanso ? tm.ram : root.acento }
                Row { anchors.horizontalCenter: parent.horizontalCenter; spacing: 10
                    Repeater { model: [[root.corre ? "PAUSA" : "EMPEZAR", 0], ["REINICIAR", 1]]
                        Item { id: bt; required property var modelData; width: 116; height: 36
                            Skew { anchors.fill: parent; slant: 9; color: bm.containsMouse ? tm.texto : bt.modelData[1] ? "#30ffffff" : root.acento; border: tm.texto; borderWidth: 1.5 }
                            T { anchors.centerIn: parent; text: bt.modelData[0]; font.family: tm.fuente2; font.pixelSize: 18*tm.k; color: bm.containsMouse ? tm.fondo : tm.texto }
                            MouseArea { id: bm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: bt.modelData[1] ? root.reiniciar() : root.alternar() } } } }
                T { anchors.horizontalCenter: parent.horizontalCenter; text: "★".repeat(Math.min(8, root.hechos)) || "0 completadas"; font.family: tm.fuente2; font.pixelSize: 16*tm.k; color: tm.gpu }
            }
        }
    }
