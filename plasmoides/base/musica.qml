    Mpris.Mpris2Model { id: mp }
    readonly property var j: mp.currentPlayer
    readonly property bool suena: !!j && j.playbackStatus === Mpris.PlaybackStatus.Playing
    fullRepresentation: Lienzo {
        w: 430; h: 196
        Layout.preferredWidth: w; Layout.preferredHeight: h
        Marco { anchors.fill: parent; titulo: tm.txt.musica; acento: root.acento; visibleMarco: cfg.marco; opacidad: cfg.opacidad/100
            Item {
                anchors.fill: parent
                Item { id: disco; width: 112; height: 112; anchors.verticalCenter: parent.verticalCenter
                    Rectangle { anchors.fill: parent; radius: 56; color: "#101010"; border.color: root.acento; border.width: 4
                        Repeater { model: 4; Rectangle { required property int index; anchors.centerIn: parent; width: 96-index*14; height: width; radius: width/2; color: "transparent"; border.color: "#2c2c2c" } } }
                    Image { anchors.centerIn: parent; width: cfg.vinilo ? 58 : 112; height: width; fillMode: Image.PreserveAspectCrop; asynchronous: true; sourceSize.width: 224; source: root.j ? root.j.artUrl : "" }
                    Rectangle { visible: cfg.vinilo; anchors.centerIn: parent; width: 10; height: 10; radius: 5; color: tm.fondo }
                    Timer { interval: 50; repeat: true; running: root.suena && cfg.vinilo && disco.visible; onTriggered: disco.rotation = (disco.rotation+1.6)%360 } }
                Column { x: 128; anchors.verticalCenter: parent.verticalCenter; width: parent.width-x; spacing: 5
                    T { width: parent.width; elide: Text.ElideRight; text: root.j && root.j.track ? root.j.track : tm.txt.silencio; font.pixelSize: 23*tm.k }
                    T { width: parent.width; elide: Text.ElideRight; text: root.j ? root.j.artist || root.j.identity || "" : ""; font.family: tm.fuente2; font.pixelSize: 18*tm.k; color: root.acento }
                    Row { spacing: 10; topPadding: 4
                        Repeater { model: [["⏮", "Previous"], [root.suena ? "⏸" : "▶", "PlayPause"], ["⏭", "Next"]]
                            Item { id: bt; required property var modelData; width: 48; height: 36; opacity: root.j ? 1 : 0.4
                                Skew { anchors.fill: parent; slant: 8; color: bm.containsMouse ? root.acento : "#30ffffff"; border: tm.texto; borderWidth: 1.5 }
                                Text { anchors.centerIn: parent; text: bt.modelData[0]; color: tm.texto; font.pixelSize: 18 }
                                MouseArea { id: bm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: if (root.j) root.j[bt.modelData[1]]() } } } }
                }
            }
        }
    }
