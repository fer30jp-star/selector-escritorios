    Acciones { id: ac }
    readonly property var visibles: ac.lista.filter(a => cfg[a[0]])
    readonly property int cols: Math.max(1, Math.min(cfg.columnas, visibles.length))
    fullRepresentation: Lienzo {
        w: 70+root.cols*96; h: 74+Math.ceil(root.visibles.length/root.cols)*92
        Layout.preferredWidth: w; Layout.preferredHeight: h
        Marco { anchors.fill: parent; titulo: tm.txt.acciones; acento: root.acento; visibleMarco: cfg.marco; opacidad: cfg.opacidad/100
            Grid { anchors.centerIn: parent; columns: root.cols; spacing: 8
                Repeater { model: root.visibles
                    Item { id: b; required property var modelData; width: 88; height: 84
                        Skew { anchors.fill: parent; slant: 10; color: bm.containsMouse ? root.acento : "#24ffffff"; border: tm.texto; borderWidth: bm.containsMouse ? 2 : 0 }
                        Kirigami.Icon { anchors.horizontalCenter: parent.horizontalCenter; y: 10; width: 38; height: 38; isMask: true; color: tm.texto; source: b.modelData[2]; scale: bm.pressed ? 0.85 : bm.containsMouse ? 1.12 : 1; Behavior on scale { NumberAnimation { duration: 90 } } }
                        T { anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 9 } width: 82; horizontalAlignment: Text.AlignHCenter; fontSizeMode: Text.HorizontalFit; minimumPixelSize: 8; text: b.modelData[1]; font.family: tm.fuente2; font.pixelSize: 17*tm.k }
                        MouseArea { id: bm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: sh.lanzar(b.modelData[3]) } } } }
        }
    }
