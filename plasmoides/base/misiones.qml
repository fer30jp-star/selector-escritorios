    readonly property string archivo: "$HOME/.local/share/escritorios/misiones.json"
    property var lista: []
    property int xp: 0
    property bool cargado: false
    readonly property var puntos: ({D: 10, C: 25, B: 50, A: 100, S: 200})
    readonly property var tinte: ({D: "#5f8f3e", C: "#2f6f9f", B: "#6a2c91", A: "#e06000", S: "#c8202f"})
    readonly property var rangos: tm.rangos
    readonly property int rango: { let n = 0; rangos.forEach((r, i) => { if (xp >= r[0]) n = i }); return n }
    readonly property int tope: rango < 5 ? rangos[rango+1][0] : xp
    function cargar() { sh.run("cat \"" + archivo + "\"", (o, c) => { if (c === 0 && o.trim()) try { const d = JSON.parse(o); lista = d.lista || []; xp = d.xp || 0 } catch (e) { return } cargado = true }) }
    function guardar() { if (cargado) sh.run("printf %s " + sh.q(JSON.stringify({xp: xp, lista: lista})) + " > \"" + archivo + "\"") }
    function nueva(t, r) { lista = lista.concat([{t: t, r: r}]); guardar() }
    function quitar(i, cumplida) { if (cumplida) xp += puntos[lista[i].r] || 0; lista = lista.filter((_, k) => k !== i); guardar() }
    Component.onCompleted: cargar()

    fullRepresentation: Item {
        implicitWidth: 400; implicitHeight: 440
        Layout.minimumWidth: 300; Layout.minimumHeight: 280
        Marco {
            anchors.fill: parent; titulo: tm.txt.misiones; acento: root.acento; visibleMarco: cfg.marco; opacidad: cfg.opacidad/100
            ColumnLayout {
                anchors.fill: parent; spacing: 8
                RowLayout {
                    T { text: root.rangos[root.rango][1]; font.pixelSize: 20*tm.k; color: root.acento }
                    Rectangle { Layout.fillWidth: true; height: 14; radius: 7; color: "#30ffffff"; border.color: "#80ffffff"
                        Rectangle { x: 2; y: 2; height: 10; radius: 5; color: root.acento; readonly property real d: root.rangos[root.rango][0]; width: Math.max(10, (parent.width-4)*(root.tope > d ? (root.xp-d)/(root.tope-d) : 1)); Behavior on width { NumberAnimation { duration: 400 } } } }
                    T { text: root.xp+" XP"; font.pixelSize: 16*tm.k; color: tm.texto }
                }
                ListView {
                    id: lv
                    Layout.fillWidth: true; Layout.fillHeight: true; clip: true; spacing: 5; model: root.lista
                    QQC.ScrollBar.vertical: QQC.ScrollBar {}
                    T { visible: lv.count === 0; anchors.centerIn: parent; horizontalAlignment: Text.AlignHCenter; text: "Sin misiones.\nEscribe una abajo."; font.family: tm.fuente2; font.pixelSize: 20*tm.k; color: tm.suave }
                    delegate: Rectangle {
                        id: m
                        required property int index
                        required property var modelData
                        width: lv.width; height: Math.max(40, tx.implicitHeight+14); radius: 5; color: mh.hovered ? "#50ffffff" : "#28ffffff"; border.color: "#40ffffff"
                        HoverHandler { id: mh }
                        Rectangle { id: sello; x: 7; anchors.verticalCenter: parent.verticalCenter; width: 28; height: 28; radius: 14; color: root.tinte[m.modelData.r] || "#5f8f3e"; T { anchors.centerIn: parent; text: m.modelData.r; font.pixelSize: 19*tm.k } }
                        T { id: tx; anchors { left: sello.right; leftMargin: 10; right: ok.left; rightMargin: 6; verticalCenter: parent.verticalCenter } wrapMode: Text.Wrap; text: m.modelData.t; font.family: tm.fuente2; font.pixelSize: 19*tm.k; color: tm.texto }
                        T { id: ok; anchors { right: no.left; rightMargin: 8; verticalCenter: parent.verticalCenter } text: "✔"; font.pixelSize: 24*tm.k; color: ma.containsMouse ? "#7bd88f" : tm.suave; MouseArea { id: ma; anchors.fill: parent; anchors.margins: -6; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.quitar(m.index, true) } }
                        T { id: no; anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter } text: "✕"; font.pixelSize: 20*tm.k; color: mb.containsMouse ? "#c8202f" : tm.suave; MouseArea { id: mb; anchors.fill: parent; anchors.margins: -5; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: root.quitar(m.index, false) } }
                    }
                }
                RowLayout {
                    spacing: 8
                    Rectangle { id: rb; property int i: 0; readonly property string r: "DCBAS"[i]; width: 34; height: 34; radius: 17; color: root.tinte[r]; border.color: tm.texto; border.width: 2; T { anchors.centerIn: parent; text: rb.r; font.pixelSize: 21*tm.k } MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: rb.i = (rb.i+1)%5 } }
                    Rectangle { Layout.fillWidth: true; height: 34; radius: 5; color: "#28ffffff"; border.color: inp.activeFocus ? root.acento : "#80ffffff"; border.width: 2
                        TextInput { id: inp; anchors.fill: parent; anchors.margins: 8; verticalAlignment: TextInput.AlignVCenter; clip: true; maximumLength: 120; color: tm.texto; selectionColor: root.acento; font.family: tm.fuente2; font.pixelSize: 19*tm.k
                            onAccepted: if (text.trim() && root.cargado) { root.nueva(text.trim(), rb.r); text = "" }
                            T { visible: !inp.text && !inp.activeFocus; anchors.verticalCenter: parent.verticalCenter; text: "Nueva misión…"; font: inp.font; color: tm.suave } } }
                }
            }
        }
    }
