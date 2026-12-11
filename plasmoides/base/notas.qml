    fullRepresentation: Lienzo {
        w: 340; h: 300
        Layout.preferredWidth: w; Layout.preferredHeight: h
        Marco { anchors.fill: parent; titulo: tm.txt.notas; acento: root.acento; visibleMarco: cfg.marco; opacidad: cfg.opacidad/100
            QQC.ScrollView { anchors.fill: parent
                QQC.TextArea { id: ta; background: null; wrapMode: TextEdit.Wrap; textFormat: TextEdit.PlainText; color: tm.texto; selectionColor: root.acento; placeholderText: "Escribe aquí…"; placeholderTextColor: tm.suave; font.family: tm.fuente2; font.pixelSize: cfg.letra*tm.k
                    Component.onCompleted: text = cfg.texto
                    onTextChanged: if (text !== cfg.texto) gt.restart()
                    Timer { id: gt; interval: 700; onTriggered: Plasmoid.configuration.texto = ta.text }
                    Component.onDestruction: if (gt.running) Plasmoid.configuration.texto = text } }
        }
    }
