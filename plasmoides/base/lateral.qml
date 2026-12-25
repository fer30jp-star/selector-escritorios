    // Barra lateral: micrófono, música (Spotify primero), historial del portapapeles y ajustes de la propia barra
    // (a qué lado va, qué widgets lleva dentro y si Plasma dibuja con la gráfica o solo con la CPU).
    readonly property bool may: tm.txt.sistema === tm.txt.sistema.toUpperCase()
    function tx(s) { return may ? s.toUpperCase() : s }
    readonly property string esc: "\"$HOME/.local/bin/escritorio\" "

    // ---- micrófono (plasma-pa)
    readonly property var micro: PV.PreferredDevice.source
    readonly property bool microMudo: !!micro && micro.muted
    function alternarMicro() { if (micro) micro.muted = !micro.muted }

    // ---- música: cualquier reproductor MPRIS; si Spotify está abierto, ese
    Mpris.Mpris2Model { id: mp }
    readonly property var j: mp.currentPlayer
    readonly property bool suena: !!j && j.playbackStatus === Mpris.PlaybackStatus.Playing
    readonly property bool esSpotify: !!j && /spotify/i.test(j.identity || "")
    function buscarSpotify() {
        if (!cfg.spotify) return
        const n = mp.rowCount()
        for (let i = 1; i < n; i++) { mp.currentIndex = i; if (mp.currentPlayer && /spotify/i.test(mp.currentPlayer.identity || "")) return }
        mp.currentIndex = 0
    }
    Connections { target: mp; function onRowsInserted() { spot.restart() } function onRowsRemoved() { spot.restart() } }
    Timer { id: spot; interval: 500; onTriggered: root.buscarSpotify() }
    property real pos: 0
    Timer { interval: 1000; repeat: true; running: root.suena && root.despierto && cfg.verMusica
        onTriggered: { root.j.updatePosition(); root.pos = root.j.position } }
    function tiempo(us) { const s = Math.max(0, Math.floor(us/1e6)); return Math.floor(s/60) + ":" + String(s%60).padStart(2, "0") }

    // ---- portapapeles (el historial de Klipper, el mismo del icono de la bandeja)
    Clip.KlipperInterface { id: klipperVivo }
    Clip.HistoryModel { id: clip }
    property string copiado: ""
    Timer { id: olvida; interval: 1500; onTriggered: root.copiado = "" }

    // ---- barra lateral y modo de dibujo (órdenes de `escritorio`)
    property string lado: ""
    property string ocultar: ""
    property var dentro: []
    property string grafica: ""
    property bool pendiente: false
    property bool verAjustesBarra: false
    function leer() {
        sh.run(esc + "lateral estado", (o, c) => { if (c === 0) try { const d = JSON.parse(o); lado = d.lado || ""; ocultar = d.ocultar || ""; dentro = d.widgets || [] } catch (e) {} })
        sh.run(esc + "grafica", (o, c) => { if (c === 0) grafica = o.trim() })
    }
    function lateral(a) { sh.run(esc + "lateral " + a, () => leer()) }
    function ponerGrafica(m) { sh.run(esc + "grafica " + m, (o, c) => { if (c === 0) { grafica = m; pendiente = true } }) }
    readonly property var movibles: [["sistema", "Estado"], ["radar", "Radar"], ["hud", "Panel tec."], ["musica", "Música"], ["sonido", "Sonido"], ["tiempo", "Tiempo"],
        ["temporizador", "Temporizador"], ["plazo", "Cuenta atrás"], ["misiones", "Misiones"], ["acciones", "Acciones"], ["recientes", "Juegos"], ["notas", "Notas"]]
    Component.onCompleted: { spot.start(); leer() }
    toolTipMainText: "Barra lateral"
    toolTipSubText: microMudo ? "Micrófono silenciado" : "Micrófono abierto"

    fullRepresentation: Item {
        id: lat
        Layout.minimumWidth: 180; Layout.preferredWidth: 250
        Layout.preferredHeight: Math.min(760, col.implicitHeight+20); Layout.minimumHeight: Layout.preferredHeight; Layout.maximumHeight: Layout.preferredHeight
        Rectangle { anchors.fill: parent; visible: cfg.marco; radius: tm.id === "cae" ? 22 : tm.id === "esc" ? 12 : 3; color: tm.fondo; opacity: cfg.opacidad/100
            border.color: root.acento; border.width: 2 }
        Flickable {
            anchors.fill: parent; anchors.margins: 10
            contentHeight: col.implicitHeight; clip: true; boundsBehavior: Flickable.StopAtBounds
            QQC.ScrollBar.vertical: QQC.ScrollBar {}
            ColumnLayout {
                id: col
                width: parent.width; spacing: 10

                // ======== micrófono
                RowLayout {
                    visible: cfg.verMicro; Layout.fillWidth: true; spacing: 10
                    Rectangle {
                        Layout.preferredWidth: 42; Layout.preferredHeight: 42; radius: 21
                        color: root.microMudo ? "#e8323a" : mm.containsMouse ? Qt.lighter(root.acento, 1.2) : root.acento
                        Kirigami.Icon { anchors.centerIn: parent; width: 22; height: 22; isMask: true; color: "#ffffff"
                            source: root.microMudo ? "microphone-sensitivity-muted-symbolic" : "microphone-sensitivity-high-symbolic" }
                        MouseArea { id: mm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.alternarMicro() }
                    }
                    ColumnLayout {
                        Layout.fillWidth: true; spacing: 0
                        T { text: root.tx(!root.micro ? "Sin micrófono" : root.microMudo ? "Micro silenciado" : "Micro abierto"); font.pixelSize: 18*tm.k; color: root.microMudo ? "#ff5a5a" : tm.texto }
                        T { Layout.fillWidth: true; elide: Text.ElideRight; text: root.micro ? (root.micro.description || "") : ""; font.family: tm.fuente2; font.pixelSize: 13*tm.k; color: tm.suave }
                    }
                }

                // ======== música
                ColumnLayout {
                    visible: cfg.verMusica; Layout.fillWidth: true; spacing: 6
                    RowLayout { Layout.fillWidth: true
                        T { text: root.tx("Música"); font.pixelSize: 17*tm.k; color: root.acento }
                        T { Layout.fillWidth: true; horizontalAlignment: Text.AlignRight; elide: Text.ElideLeft; text: root.j ? (root.j.identity || "") : ""; font.family: tm.fuente2; font.pixelSize: 15*tm.k; color: tm.suave } }
                    RowLayout {
                        Layout.fillWidth: true; spacing: 10
                        Rectangle {
                            Layout.preferredWidth: 54; Layout.preferredHeight: 54; color: "#22ffffff"; radius: tm.id === "cae" ? 14 : 2; clip: true
                            Image { anchors.fill: parent; fillMode: Image.PreserveAspectCrop; asynchronous: true; sourceSize.width: 160; source: root.j ? (root.j.artUrl || "") : "" }
                            Kirigami.Icon { anchors.centerIn: parent; visible: !root.j || !root.j.artUrl; width: 30; height: 30; source: root.esSpotify || !root.j ? "spotify" : "media-optical-audio"; fallback: "media-optical-audio" }
                        }
                        ColumnLayout {
                            Layout.fillWidth: true; spacing: 2
                            T { Layout.fillWidth: true; elide: Text.ElideRight; text: root.j && root.j.track ? root.j.track : root.tx(root.j ? "Nada sonando" : "Ningún reproductor"); font.pixelSize: 16*tm.k }
                            T { Layout.fillWidth: true; elide: Text.ElideRight; text: root.j ? (root.j.artist || root.j.album || "") : "Abre Spotify u otro reproductor"; font.family: tm.fuente2; font.pixelSize: 14*tm.k; color: root.acento }
                        }
                    }
                    // avance de la canción; clic para saltar
                    Item {
                        visible: !!root.j && root.j.length > 0; Layout.fillWidth: true; Layout.preferredHeight: 26
                        Barra { width: parent.width; height: 12; valor: root.j && root.j.length > 0 ? 100*root.pos/root.j.length : 0; colorBarra: root.acento }
                        MouseArea { width: parent.width; height: 14; enabled: !!root.j && root.j.canSeek; cursorShape: Qt.PointingHandCursor
                            onClicked: m => { const d = m.x/width*root.j.length - root.pos; root.j.Seek(Math.round(d)); root.pos += d } }
                        T { y: 13; text: root.tiempo(root.pos); font.family: tm.fuente2; font.pixelSize: 13*tm.k; color: tm.suave }
                        T { y: 13; anchors.right: parent.right; text: root.j ? root.tiempo(root.j.length) : ""; font.family: tm.fuente2; font.pixelSize: 13*tm.k; color: tm.suave }
                    }
                    RowLayout {
                        Layout.fillWidth: true; spacing: 6
                        Repeater {
                            model: root.j ? [["⏮", "Previous"], [root.suena ? "⏸" : "▶", "PlayPause"], ["⏭", "Next"], ["⤢", "Raise"]] : [["▶  " + root.tx("Abrir Spotify"), "abrir"]]
                            Item {
                                id: bt
                                required property var modelData
                                Layout.fillWidth: true; Layout.preferredHeight: 28
                                visible: modelData[1] !== "Raise" || (!!root.j && root.j.canRaise)
                                Skew { anchors.fill: parent; slant: 8; color: bm.containsMouse ? root.acento : "#30ffffff"; border: tm.texto; borderWidth: 1.5 }
                                T { anchors.centerIn: parent; text: bt.modelData[0]; font.pixelSize: 15*tm.k }
                                MouseArea { id: bm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                                    onClicked: { if (bt.modelData[1] === "abrir") sh.lanzar("spotify || flatpak run com.spotify.Client"); else if (root.j) root.j[bt.modelData[1]]() } }
                            }
                        }
                    }
                }

                // ======== portapapeles
                ColumnLayout {
                    visible: cfg.verPortapapeles; Layout.fillWidth: true; spacing: 6
                    RowLayout { Layout.fillWidth: true
                        T { text: root.tx("Portapapeles"); font.pixelSize: 17*tm.k; color: root.acento }
                        Item { Layout.fillWidth: true }
                        T { visible: rep.count > 0; text: root.tx("Vaciar"); font.family: tm.fuente2; font.pixelSize: 15*tm.k; color: vm.containsMouse ? root.acento : tm.suave
                            MouseArea { id: vm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: clip.clearHistory() } } }
                    T { visible: rep.count === 0; text: "Lo que copies aparecerá aquí"; font.family: tm.fuente2; font.pixelSize: 15*tm.k; color: tm.suave }
                    Repeater {
                        id: rep
                        model: clip
                        Item {
                            id: ci
                            required property int index
                            required property var model
                            visible: index < cfg.cuantosClip
                            Layout.fillWidth: true; Layout.preferredHeight: visible ? 34 : 0
                            Rectangle { anchors.fill: parent; radius: tm.id === "cae" ? 12 : 2; color: cm.containsMouse ? Qt.alpha(root.acento, 0.35) : "#1effffff"
                                border.color: ci.index === 0 ? root.acento : "transparent"; border.width: 1 }
                            T { anchors { left: parent.left; right: xb.left; verticalCenter: parent.verticalCenter; leftMargin: 10; rightMargin: 6 }
                                text: root.copiado === ci.model.uuid ? root.tx("¡Copiado!") : ci.model.display ? String(ci.model.display).replace(/\s+/g, " ").trim() : root.tx("Imagen")
                                elide: Text.ElideRight; maximumLineCount: 1; font.family: tm.fuente2; font.pixelSize: 14*tm.k
                                color: root.copiado === ci.model.uuid ? root.acento : tm.texto }
                            MouseArea { id: cm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                                onClicked: { const u = ci.model.uuid; clip.moveToTop(u); root.copiado = u; olvida.restart() } }
                            T { id: xb; anchors { right: parent.right; rightMargin: 8; verticalCenter: parent.verticalCenter } visible: cm.containsMouse || xm.containsMouse; text: "✕"; font.pixelSize: 16*tm.k; color: xm.containsMouse ? "#ff5a5a" : tm.suave
                                MouseArea { id: xm; anchors.fill: parent; anchors.margins: -6; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: clip.remove(ci.model.uuid) } }
                        }
                    }
                }

                // ======== la barra: lado, widgets que lleva y modo de dibujo
                ColumnLayout {
                    visible: cfg.verAjustes; Layout.fillWidth: true; spacing: 8
                    T { text: (root.verAjustesBarra ? "▾ " : "▸ ") + root.tx("Ajustes"); font.pixelSize: 15*tm.k; color: am.containsMouse ? root.acento : tm.suave
                        MouseArea { id: am; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.verAjustesBarra = !root.verAjustesBarra } }
                    RowLayout {
                        visible: root.verAjustesBarra
                        Layout.fillWidth: true; spacing: 6
                        Repeater {
                            model: [["◀ " + root.tx("Izquierda"), "izquierda"], [root.tx("Derecha") + " ▶", "derecha"], [root.tx("Quitar"), "quitar"]]
                            Item {
                                id: lb
                                required property var modelData
                                readonly property bool sel: root.lado === modelData[1]
                                Layout.fillWidth: true; Layout.preferredHeight: 32
                                Skew { anchors.fill: parent; slant: 7; color: lb.sel || lm.containsMouse ? root.acento : "#24ffffff"; border: tm.texto; borderWidth: lb.sel ? 2 : 1 }
                                T { anchors.centerIn: parent; text: lb.modelData[0]; font.family: tm.fuente2; font.pixelSize: 15*tm.k }
                                MouseArea { id: lm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.lateral(lb.modelData[1]) }
                            }
                        }
                    }
                    T { visible: root.verAjustesBarra && root.lado !== ""; Layout.fillWidth: true; wrapMode: Text.Wrap; text: "Ocultar la barra:"; font.family: tm.fuente2; font.pixelSize: 14*tm.k; color: tm.suave }
                    RowLayout {
                        visible: root.verAjustesBarra && root.lado !== ""
                        Layout.fillWidth: true; spacing: 6
                        Repeater {
                            // siempre: sale al llevar el ratón al borde; ventanas: se aparta solo si una ventana la tapa
                            model: [[root.tx("Siempre"), "siempre"], [root.tx("Si estorba"), "ventanas"], [root.tx("Nunca"), "nunca"]]
                            Item {
                                id: ob
                                required property var modelData
                                readonly property bool sel: root.ocultar === modelData[1]
                                Layout.fillWidth: true; Layout.preferredHeight: 30
                                Skew { anchors.fill: parent; slant: 7; color: ob.sel || om.containsMouse ? root.acento : "#24ffffff"; border: tm.texto; borderWidth: ob.sel ? 2 : 1 }
                                T { anchors.centerIn: parent; text: ob.modelData[0]; font.family: tm.fuente2; font.pixelSize: 14*tm.k }
                                MouseArea { id: om; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.lateral("ocultar " + ob.modelData[1]) }
                            }
                        }
                    }
                    T { visible: root.verAjustesBarra; Layout.fillWidth: true; wrapMode: Text.Wrap; text: "Widgets en la barra (marcados) o en el escritorio:"; font.family: tm.fuente2; font.pixelSize: 14*tm.k; color: tm.suave }
                    Flow {
                        visible: root.verAjustesBarra; Layout.fillWidth: true; spacing: 6
                        Repeater {
                            model: root.movibles
                            Item {
                                id: wb
                                required property var modelData
                                readonly property bool sel: root.dentro.includes(modelData[0])
                                width: wt.implicitWidth+24; height: 30
                                Skew { anchors.fill: parent; slant: 6; color: wb.sel ? root.acento : wm.containsMouse ? "#40ffffff" : "#1effffff"; border: tm.texto; borderWidth: wb.sel ? 1.5 : 0.8 }
                                T { id: wt; anchors.centerIn: parent; text: (wb.sel ? "✓ " : "") + wb.modelData[1]; font.family: tm.fuente2; font.pixelSize: 14*tm.k }
                                MouseArea { id: wm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; enabled: root.lado !== ""
                                    onClicked: root.lateral((wb.sel ? "sacar " : "poner ") + wb.modelData[0]) }
                            }
                        }
                    }
                    T { visible: root.verAjustesBarra && root.lado === ""; Layout.fillWidth: true; wrapMode: Text.Wrap; text: "Elige un lado para crear la barra."; font.family: tm.fuente2; font.pixelSize: 14*tm.k; color: tm.suave }
                    T { visible: root.verAjustesBarra; Layout.topMargin: 6; text: root.tx("Dibujo de Plasma"); font.pixelSize: 19*tm.k; color: root.acento }
                    RowLayout {
                        visible: root.verAjustesBarra; Layout.fillWidth: true; spacing: 6
                        Repeater {
                            model: [["Con gráfica", "gpu"], ["Solo CPU y RAM", "cpu"]]
                            Item {
                                id: gb
                                required property var modelData
                                readonly property bool sel: root.grafica === modelData[1]
                                Layout.fillWidth: true; Layout.preferredHeight: 32
                                Skew { anchors.fill: parent; slant: 7; color: gb.sel || gm.containsMouse ? root.acento : "#24ffffff"; border: tm.texto; borderWidth: gb.sel ? 2 : 1 }
                                T { anchors.centerIn: parent; text: gb.modelData[0]; font.family: tm.fuente2; font.pixelSize: 15*tm.k }
                                MouseArea { id: gm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: if (!gb.sel) root.ponerGrafica(gb.modelData[1]) }
                            }
                        }
                    }
                    T { visible: root.verAjustesBarra && root.grafica === "cpu"; Layout.fillWidth: true; wrapMode: Text.Wrap; text: "Ojo: sin la gráfica, los fondos animados (waywallen) se ven en negro."; font.family: tm.fuente2; font.pixelSize: 13*tm.k; color: tm.suave }
                    T { visible: root.verAjustesBarra && root.pendiente; Layout.fillWidth: true; wrapMode: Text.Wrap; text: "Se aplica al reiniciar Plasma (o al volver a entrar en la sesión)."; font.family: tm.fuente2; font.pixelSize: 14*tm.k; color: tm.suave }
                    Item {
                        visible: root.verAjustesBarra && root.pendiente; Layout.fillWidth: true; Layout.preferredHeight: 32
                        Skew { anchors.fill: parent; slant: 7; color: rm.containsMouse ? root.acento : "#24ffffff"; border: tm.texto; borderWidth: 1 }
                        T { anchors.centerIn: parent; text: root.tx("Reiniciar Plasma ahora"); font.family: tm.fuente2; font.pixelSize: 15*tm.k }
                        MouseArea { id: rm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: sh.lanzar("systemctl --user restart plasma-plasmashell.service") }
                    }
                }
            }
        }
    }
