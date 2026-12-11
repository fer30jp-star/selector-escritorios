    Plazos { id: pl }
    Timer { interval: 60000; running: true; repeat: true; triggeredOnStart: true; onTriggered: pl.cargar() }
    readonly property int dias: pl.proximo ? pl.faltan(pl.proximo) : -1
    fullRepresentation: Lienzo {
        w: 330; h: 190
        Layout.preferredWidth: w; Layout.preferredHeight: h
        Marco { anchors.fill: parent; titulo: tm.txt.plazo; acento: root.acento; visibleMarco: cfg.marco; opacidad: cfg.opacidad/100
            Row { anchors.centerIn: parent; spacing: 16; visible: root.dias >= 0
                T { id: n; text: root.dias; font.pixelSize: 84*tm.k; color: root.dias <= 3 ? "#ff4a3a" : root.acento }
                Column { anchors.verticalCenter: parent.verticalCenter; spacing: 2
                    T { text: root.dias === 1 ? "DÍA" : "DÍAS"; font.pixelSize: 24*tm.k }
                    T { width: 160; wrapMode: Text.Wrap; maximumLineCount: 3; elide: Text.ElideRight; text: pl.datos[pl.proximo] || ""; font.family: tm.fuente2; font.pixelSize: 18*tm.k } } }
            Column { anchors.centerIn: parent; visible: root.dias < 0; spacing: 6
                T { anchors.horizontalCenter: parent.horizontalCenter; text: tm.txt.sinPlazo; font.pixelSize: 24*tm.k }
                T { anchors.horizontalCenter: parent.horizontalCenter; text: "Añádelos en el calendario"; font.family: tm.fuente2; font.pixelSize: 16*tm.k; color: tm.suave } }
        }
    }
