    Datos { id: dat; intervalo: root.despierto ? cfg.intervalo : Math.max(cfg.intervalo, 5000) }
    readonly property var filas: [[tm.barras[0], dat.cpu, tm.cpu, dat.temp, cfg.verCpu], [tm.barras[1], dat.gpu, tm.gpu, dat.tempGpu, cfg.verGpu], [tm.barras[2], dat.ram, tm.ram, 0, cfg.verRam], [tm.barras[3], dat.vram, tm.vram, 0, cfg.verVram]].filter(x => x[4])
    // mascotas: una corre al ritmo de la CPU y otra al de la gráfica (la de la CPU es la del tema: Morgana en Persona 5)
    readonly property string bichoCpu: cfg.mascotaCpu === "auto" ? tm.personaje : cfg.mascotaCpu
    readonly property string bichoGpu: cfg.mascotaGpu !== "auto" ? cfg.mascotaGpu : ({gato: "robot", ninja: "sapo", robot: "gato", ladron: "robot", sapo: "ninja"})[bichoCpu] || "robot"
    fullRepresentation: Lienzo {
        w: 400; h: 66+root.filas.length*48+(cfg.verRed ? 34 : 0)+(cfg.mascotas ? 88 : 0)
        Layout.preferredWidth: w; Layout.preferredHeight: h
        Marco { anchors.fill: parent; titulo: tm.txt.sistema; acento: root.acento; visibleMarco: cfg.marco; opacidad: cfg.opacidad/100
            Column {
                anchors.fill: parent; spacing: 4
                Row { visible: cfg.mascotas; width: parent.width; height: visible ? 84 : 0
                    Repeater {
                        model: 2
                        Item {
                            id: ms
                            required property int index
                            readonly property var modelData: index ? [root.bichoGpu, 0, tm.barras[1], tm.gpu] : [root.bichoCpu, 0, tm.barras[0], tm.cpu]
                            readonly property real carga: index ? dat.gpu : dat.cpu
                            width: parent.width/2; height: 84
                            Personaje { id: per; width: 104; height: 78; anchors.verticalCenter: parent.verticalCenter; renderStrategy: Canvas.Cooperative; quien: ms.modelData[0]; acento: ms.modelData[3]; dormido: ms.carga < 3 }
                            Timer { interval: 50; repeat: true; running: ms.visible && !per.dormido && root.despierto; onTriggered: per.fase += 0.10+ms.carga*0.0065 }
                            Column { anchors { left: per.right; leftMargin: 2; verticalCenter: parent.verticalCenter }
                                T { text: Math.round(ms.carga)+"%"; font.pixelSize: 30*tm.k; color: ms.carga > 90 ? "#ff4a3a" : ms.modelData[3] }
                                T { text: per.dormido ? "zZz" : ms.modelData[2]; font.family: tm.fuente2; font.pixelSize: 16*tm.k } }
                        }
                    } }
                Repeater {
                    model: root.filas.length
                    Item { id: fl; required property int index; readonly property var r: root.filas[index] || ["", 0, "white", 0]; width: parent.width; height: 44
                        T { text: fl.r[0]; font.family: tm.fuente2; font.pixelSize: 21*tm.k }
                        T { anchors.right: parent.right; text: (fl.r[3] > 0 && cfg.verTemp ? Math.round(fl.r[3])+"°   " : "")+Math.round(fl.r[1])+"%"; font.pixelSize: 20*tm.k; color: fl.r[1] > 90 ? "#ff4a3a" : fl.r[2] }
                        Barra { y: 25; width: parent.width; height: 16; valor: fl.r[1]; colorBarra: fl.r[2] } }
                }
                Row { visible: cfg.verRed; spacing: 26; topPadding: 4
                    T { text: "▼ "+dat.bajada; font.family: tm.fuente2; font.pixelSize: 19*tm.k; color: tm.ram }
                    T { text: "▲ "+dat.subida; font.family: tm.fuente2; font.pixelSize: 19*tm.k; color: root.acento } }
            }
        }
    }
