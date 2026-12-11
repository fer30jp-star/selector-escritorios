    // Los últimos juegos abiertos (de `juegos lista`), con pestañas pequeñas arriba para pasar de uno a otro
    toolTipMainText: "Jugados recientemente"
    Juegos { id: datos; Component.onCompleted: load() }
    readonly property var lista: datos.games.filter(g => g.last > 0).sort((a, b) => b.last - a.last).slice(0, cfg.cuantos)
    property string elegido: ""
    readonly property int sel: Math.max(0, lista.findIndex(g => g.id === elegido))
    readonly property var g: lista.length ? lista[sel] : null
    function ir(d) { if (lista.length) elegido = lista[(sel + d + lista.length) % lista.length].id }
    function hace(t) {
        const d = Math.floor((Date.now()/1000 - t) / 86400)
        return d <= 0 ? "Hoy" : d === 1 ? "Ayer" : d < 30 ? "Hace " + d + " días" : d < 365 ? "Hace " + Math.floor(d/30) + (d < 60 ? " mes" : " meses") : "Hace más de un año"
    }
    function jugar() { if (!g) return; datos.launch(g.id); recarga.restart() }
    Timer { id: recarga; interval: 3000; onTriggered: datos.load() }
    Timer { interval: 60000; repeat: true; running: true; onTriggered: datos.load() }

    fullRepresentation: Lienzo {
        w: 520; h: 310
        Layout.preferredWidth: w; Layout.preferredHeight: h
        Layout.minimumWidth: 260; Layout.minimumHeight: 155
        Marco { anchors.fill: parent; titulo: tm.txt.recientes; acento: root.acento; visibleMarco: cfg.marco; opacidad: cfg.opacidad/100
            Item {
                id: zona
                anchors.fill: parent
                WheelHandler { onWheel: e => root.ir(e.angleDelta.y > 0 ? -1 : 1) }
                // Pestañas
                Row {
                    id: pestanas
                    width: parent.width; height: 28; spacing: 6
                    Repeater {
                        model: root.lista
                        Item {
                            id: pe
                            required property var modelData
                            required property int index
                            readonly property bool activa: index === root.sel
                            width: (pestanas.width - pestanas.spacing*(root.lista.length-1)) / Math.max(1, root.lista.length); height: pestanas.height
                            Skew { anchors.fill: parent; slant: tm.id === "p5" ? 7 : tm.id === "nar" ? 4 : 0; color: pe.activa ? root.acento : pm.containsMouse ? "#40ffffff" : "#22ffffff"; border: tm.texto; borderWidth: pe.activa ? 1.5 : 0 }
                            T { anchors { fill: parent; leftMargin: 8; rightMargin: 8 } horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter; elide: Text.ElideRight; text: pe.modelData.name; font.pixelSize: 15*tm.k; color: pe.activa ? tm.texto : tm.suave }
                            MouseArea { id: pm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.elegido = pe.modelData.id }
                        }
                    }
                }
                // Juego elegido
                Item {
                    anchors { fill: parent; topMargin: pestanas.height + 12 }
                    visible: !!root.g
                    Item {
                        id: tapa
                        width: Math.round(height*2/3); height: parent.height
                        clip: true
                        Rectangle { anchors.fill: parent; color: "#80000000"; radius: tm.id === "cae" ? 10 : 0 }
                        // Fondo recortado y, encima, la carátula entera (las de Steam pueden ser verticales o apaisadas)
                        Image { anchors.fill: parent; source: root.g ? datos.url(root.g.cover) : ""; fillMode: Image.PreserveAspectCrop; asynchronous: true; sourceSize.height: 300; opacity: 0.35 }
                        Image { id: img; anchors.fill: parent; source: root.g ? datos.url(root.g.cover) : ""; fillMode: Image.PreserveAspectFit; asynchronous: true; sourceSize.height: 450
                            scale: tm2.containsMouse ? 1.04 : 1; Behavior on scale { NumberAnimation { duration: 120 } } }
                        Kirigami.Icon { visible: !root.g || !root.g.cover || img.status === Image.Error; anchors.centerIn: parent; width: parent.width*0.6; height: width; source: root.g ? datos.icono(root.g.icon) : "" }
                        Rectangle { anchors.fill: parent; color: "transparent"; border.color: root.acento; border.width: tm2.containsMouse ? 3 : 0; radius: tm.id === "cae" ? 10 : 0 }
                        MouseArea { id: tm2; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.jugar() }
                    }
                    Column {
                        anchors { left: tapa.right; leftMargin: 18; right: parent.right; top: parent.top; bottom: parent.bottom }
                        spacing: 6
                        T { width: parent.width; wrapMode: Text.Wrap; maximumLineCount: 3; elide: Text.ElideRight; text: root.g ? root.g.name : ""; font.pixelSize: 30*tm.k }
                        T { width: parent.width; elide: Text.ElideRight; text: root.g ? datos.nombre(root.g.source) || root.g.source : ""; font.family: tm.fuente2; font.pixelSize: 19*tm.k; color: root.acento }
                        T { width: parent.width; text: root.g ? root.hace(root.g.last) : ""; font.family: tm.fuente2; font.pixelSize: 17*tm.k; color: tm.suave }
                    }
                    Item {
                        id: boton
                        anchors { left: tapa.right; leftMargin: 18; bottom: parent.bottom }
                        width: 150; height: 44
                        Skew { anchors.fill: parent; slant: tm.id === "p5" ? 10 : tm.id === "nar" ? 5 : 0; color: bm.containsMouse ? tm.texto : root.acento; border: tm.texto; borderWidth: 2; shadow: tm.id === "p5" ? "#0b0b0b" : "transparent"; shadowOffset: 4 }
                        T { anchors.centerIn: parent; text: tm.id === "esc" || tm.id === "cae" ? "Jugar" : "JUGAR"; font.pixelSize: 22*tm.k; color: bm.containsMouse ? tm.fondo : tm.texto }
                        MouseArea { id: bm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.jugar() }
                    }
                    Row {
                        anchors { right: parent.right; bottom: parent.bottom; bottomMargin: 8 }
                        spacing: 4; visible: root.lista.length > 1
                        Repeater { model: root.lista.length
                            Rectangle { required property int index; width: index === root.sel ? 16 : 7; height: 7; radius: 3.5; color: index === root.sel ? root.acento : "#55ffffff" } }
                    }
                }
                T { visible: !root.g; anchors.centerIn: parent; text: "Aún no hay partidas recientes"; font.family: tm.fuente2; font.pixelSize: 20*tm.k; color: tm.suave }
            }
        }
    }
