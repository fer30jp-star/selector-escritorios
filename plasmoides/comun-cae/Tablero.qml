import QtQuick
import org.kde.kirigami as Kirigami
import org.kde.coreaddons as KCoreAddons
import org.kde.plasma.private.mpris as Mpris

// El «dashboard» de Caelestia: inicio, medios, rendimiento y acciones
Item {
    id: t
    property bool vivo: true
    property int pagina: 0
    property date now: new Date()
    property string uso: ""
    signal cerrar()
    implicitWidth: 860; implicitHeight: 452
    readonly property var hojas: [["Inicio", "go-home-symbolic"], ["Medios", "media-playback-start-symbolic"], ["Rendimiento", "utilities-system-monitor-symbolic"], ["Acciones", "system-run-symbolic"]]
    Timer { interval: 1000; repeat: true; running: t.vivo; triggeredOnStart: true; onTriggered: t.now = new Date() }
    onVivoChanged: if (vivo) refrescar()
    Component.onCompleted: refrescar()
    function refrescar() { plazos.cargar(); sh.run("cut -d. -f1 /proc/uptime", o => { const s = Number(o), h = Math.floor(s/3600), m = Math.floor(s/60)%60; t.uso = h > 24 ? Math.floor(h/24)+" d "+h%24+" h" : h ? h+" h "+m+" min" : m+" min" }) }
    Shell { id: sh }
    KCoreAddons.KUser { id: yo }
    Plazos { id: plazos }
    Datos { id: dat; activo: t.vivo }
    Acciones { id: ac }
    Espectro { id: es; activo: t.vivo && t.pagina === 1 }
    Mpris.Mpris2Model { id: mp }
    readonly property var j: mp.currentPlayer
    readonly property bool suena: !!j && j.playbackStatus === Mpris.PlaybackStatus.Playing
    readonly property real avance: j && j.length > 0 ? Math.min(1, j.position/j.length) : 0
    Timer { interval: 1000; repeat: true; running: t.vivo && t.suena; onTriggered: t.j.updatePosition() }
    function tiempo(us) { const s = Math.floor(us/1e6); return Math.floor(s/60)+":"+("0"+s%60).slice(-2) }

    component Tarjeta: Rectangle { radius: 22; color: Pal.tarjeta }
    component Mando: Rectangle { id: md
        property string icono
        property bool fuerte: false
        signal pulsado()
        width: fuerte ? 62 : 46; height: 46; radius: mm.containsMouse ? 15 : 23; color: fuerte ? Pal.primario : mm.containsMouse ? Pal.cont : Pal.trazo
        Behavior on radius { NumberAnimation { duration: 150 } }
        Kirigami.Icon { anchors.centerIn: parent; width: 22; height: 22; isMask: true; color: md.fuerte ? Pal.sobre : Pal.texto; source: md.icono }
        MouseArea { id: mm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: md.pulsado() } }
    component Mandos: Row { spacing: 10; opacity: t.j ? 1 : 0.4
        Mando { icono: "media-skip-backward-symbolic"; onPulsado: if (t.j) t.j.Previous() }
        Mando { fuerte: true; icono: t.suena ? "media-playback-pause-symbolic" : "media-playback-start-symbolic"; onPulsado: if (t.j) t.j.PlayPause() }
        Mando { icono: "media-skip-forward-symbolic"; onPulsado: if (t.j) t.j.Next() } }
    component Disco: Item { id: di // carátula redonda con el avance alrededor
        Canvas { id: av; anchors.fill: parent
            Connections { target: t; function onAvanceChanged() { av.requestPaint() } }
            onPaint: { const g = getContext("2d"), r = width/2-4, i = -Math.PI*.5; g.reset(); g.translate(width/2, height/2); g.lineWidth = 6; g.lineCap = "round"; g.strokeStyle = Pal.trazo; g.beginPath(); g.arc(0, 0, r, 0, 6.3); g.stroke(); if (t.avance > 0) { g.strokeStyle = Pal.primario; g.beginPath(); g.arc(0, 0, r, i, i+2*Math.PI*t.avance); g.stroke() } } }
        Kirigami.ShadowedImage { anchors.fill: parent; anchors.margins: 14; radius: width/2; color: Pal.cont; fillMode: Image.PreserveAspectCrop; source: t.j ? t.j.artUrl : "" }
        Kirigami.Icon { visible: !t.j || !t.j.artUrl; anchors.centerIn: parent; width: parent.width*0.3; height: width; isMask: true; color: Pal.texto; source: "emblem-music-symbolic" } }

    // pestañas
    Item { id: tabs; x: 8; y: 2; width: parent.width-16; height: 58
        Row { anchors.fill: parent
            Repeater { model: t.hojas
                Item { id: tb; required property int index; required property var modelData; width: tabs.width/4; height: 54
                    readonly property color c: t.pagina === index ? Pal.primario : Pal.suave
                    Kirigami.Icon { anchors.horizontalCenter: parent.horizontalCenter; y: 4; width: 22; height: 22; isMask: true; color: tb.c; source: tb.modelData[1] }
                    T { anchors.horizontalCenter: parent.horizontalCenter; y: 30; text: tb.modelData[0]; font.pixelSize: 14; color: tb.c }
                    MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: t.pagina = tb.index } } } }
        Rectangle { y: 55; width: parent.width; height: 1; color: Pal.trazo }
        Rectangle { y: 53; width: 64; height: 4; radius: 2; color: Pal.primario; x: tabs.width/4*(t.pagina+.5)-width/2; Behavior on x { NumberAnimation { duration: 320; easing.type: Easing.OutCubic } } }
        WheelHandler { onWheel: e => t.pagina = Math.max(0, Math.min(3, t.pagina+(e.angleDelta.y > 0 ? -1 : 1))) }
    }
    Item { id: vista; anchors { fill: parent; topMargin: 70; leftMargin: 8; rightMargin: 8; bottomMargin: 8 } clip: true
        readonly property real paso: width+24
        Row { spacing: 24; x: -t.pagina*vista.paso; Behavior on x { NumberAnimation { duration: 380; easing.type: Easing.OutCubic } }
            // ---------------- inicio
            Item { width: vista.width; height: vista.height
                Tarjeta { x: 0; y: 0; width: 100; height: parent.height
                    Column { anchors.centerIn: parent; spacing: 4
                        T { anchors.horizontalCenter: parent.horizontalCenter; text: Qt.formatTime(t.now, "hh AP").split(" ")[0]; font.pixelSize: 48; font.weight: Font.DemiBold; color: Pal.texto }
                        T { anchors.horizontalCenter: parent.horizontalCenter; text: "•••"; font.pixelSize: 26; color: Pal.primario }
                        T { anchors.horizontalCenter: parent.horizontalCenter; text: Qt.formatTime(t.now, "mm"); font.pixelSize: 48; font.weight: Font.DemiBold; color: Pal.texto }
                        T { anchors.horizontalCenter: parent.horizontalCenter; text: Qt.formatTime(t.now, "AP"); font.pixelSize: 16; color: Pal.suave } } }
                Tarjeta { x: 112; y: 0; width: 396; height: 116
                    Kirigami.ShadowedImage { id: cara; x: 16; y: 16; width: 84; height: 84; radius: 42; color: Pal.cont; fillMode: Image.PreserveAspectCrop; source: yo.faceIconUrl }
                    Kirigami.Icon { visible: yo.faceIconUrl.toString() === ""; anchors.centerIn: cara; width: 46; height: 46; isMask: true; color: Pal.texto; source: "user-identity-symbolic" }
                    Column { x: 118; anchors.verticalCenter: parent.verticalCenter; spacing: 6
                        T { width: 264; elide: Text.ElideRight; text: yo.fullName || yo.loginName; font.pixelSize: 19; font.weight: Font.DemiBold; color: Pal.primario }
                        T { width: 264; elide: Text.ElideRight; text: yo.os; font.pixelSize: 14 }
                        T { text: "Encendido hace "+t.uso; font.pixelSize: 14; color: Pal.suave } } }
                Tarjeta { x: 112; y: 128; width: 396; height: parent.height-128
                    Mes { anchors.fill: parent; anchors.margins: 12; now: new Date(t.now.getFullYear(), t.now.getMonth(), t.now.getDate()); plazos: plazosDe.p; QtObject { id: plazosDe; readonly property var p: plazos } } }
                Tarjeta { x: 520; y: 0; width: 120; height: parent.height
                    Row { anchors.centerIn: parent; spacing: 18
                        Repeater { model: [["cpu-symbolic", "CPU", dat.cpu, Pal.primario], ["", "GPU", dat.gpu, Pal.cian], ["", "RAM", dat.ram, Pal.rosa]].length
                            Column { id: rc; required property int index; spacing: 8
                                readonly property var v: [["CPU", dat.cpu, Pal.primario], ["GPU", dat.gpu, Pal.cian], ["RAM", dat.ram, Pal.rosa]][index]
                                T { anchors.horizontalCenter: parent.horizontalCenter; text: Math.round(rc.v[1]); font.pixelSize: 13 }
                                Rectangle { anchors.horizontalCenter: parent.horizontalCenter; width: 12; height: vista.height-96; radius: 6; color: Pal.trazo
                                    Rectangle { anchors.bottom: parent.bottom; width: 12; radius: 6; color: rc.v[2]; height: Math.max(12, parent.height*rc.v[1]/100); Behavior on height { NumberAnimation { duration: 600; easing.type: Easing.OutCubic } } } }
                                T { anchors.horizontalCenter: parent.horizontalCenter; text: rc.v[0]; font.pixelSize: 10; color: Pal.suave } } } } }
                Tarjeta { x: 652; y: 0; width: parent.width-652; height: parent.height
                    Column { anchors { top: parent.top; topMargin: 14; horizontalCenter: parent.horizontalCenter } spacing: 5; width: parent.width-24
                        Disco { width: 132; height: 132; anchors.horizontalCenter: parent.horizontalCenter }
                        T { width: parent.width; horizontalAlignment: Text.AlignHCenter; elide: Text.ElideRight; text: t.j && t.j.track ? t.j.track : "Nada sonando"; font.pixelSize: 15; font.weight: Font.DemiBold; color: Pal.primario }
                        T { width: parent.width; horizontalAlignment: Text.AlignHCenter; elide: Text.ElideRight; text: t.j ? t.j.artist || t.j.identity || "" : ""; font.pixelSize: 13; color: Pal.suave }
                        Row { anchors.horizontalCenter: parent.horizontalCenter; scale: 0.84; Mandos {} }
                        Personaje { id: gato; width: 130; height: 92; anchors.horizontalCenter: parent.horizontalCenter; quien: "gato"; acento: Pal.primario; dormido: !t.suena
                            Timer { interval: 50; repeat: true; running: t.vivo && t.suena && t.pagina === 0; onTriggered: gato.fase += 0.28 } } } }
            }
            // ---------------- medios
            Item { width: vista.width; height: vista.height
                Canvas { id: rueda; x: 10; width: parent.height; height: parent.height
                    Connections { target: es; enabled: t.pagina === 1; function onNivelesChanged() { rueda.requestPaint() } }
                    onPaint: { const g = getContext("2d"), s = es.niveles, R = width/2-4, r = R*.66; g.reset(); g.translate(width/2, height/2); g.lineCap = "round"; g.lineWidth = 5; g.strokeStyle = Pal.primario
                        for (let i = 0; i < 64; i++) { const k = i < 32 ? i : 63-i, v = Math.max(.03, (s[k] || 0)/100), a = Math.PI/2+i*Math.PI/32; g.globalAlpha = .45+.55*v; g.beginPath(); g.moveTo(r*Math.cos(a), r*Math.sin(a)); g.lineTo((r+v*(R-r))*Math.cos(a), (r+v*(R-r))*Math.sin(a)); g.stroke() } }
                    Disco { anchors.centerIn: parent; width: parent.width*.6; height: width } }
                Column { x: 410; anchors.verticalCenter: parent.verticalCenter; width: parent.width-x-20; spacing: 12
                    T { width: parent.width; wrapMode: Text.Wrap; maximumLineCount: 2; elide: Text.ElideRight; text: t.j && t.j.track ? t.j.track : "Nada sonando"; font.pixelSize: 28; font.weight: Font.DemiBold; color: Pal.primario }
                    T { width: parent.width; elide: Text.ElideRight; text: t.j ? t.j.artist || "" : "Pon algo y aparecerá aquí"; font.pixelSize: 18 }
                    T { width: parent.width; elide: Text.ElideRight; text: t.j ? t.j.album || t.j.identity || "" : ""; font.pixelSize: 15; color: Pal.suave }
                    Barra { width: parent.width; height: 12; valor: t.avance*100; visible: !!t.j }
                    T { visible: !!t.j && t.j.length > 0; text: t.j ? t.tiempo(t.j.position)+" / "+t.tiempo(t.j.length) : ""; font.pixelSize: 13; color: Pal.suave }
                    Mandos {} }
            }
            // ---------------- rendimiento
            Item { width: vista.width; height: vista.height
                Row { anchors.horizontalCenter: parent.horizontalCenter; y: 6; spacing: 16
                    Repeater { model: 4
                        Tarjeta { id: tr; required property int index; width: 192; height: 250
                            Anillo { anchors.centerIn: parent; width: 172; height: 172
                                valor: [dat.cpu, dat.gpu, dat.ram, dat.vram][tr.index]; color: [Pal.primario, Pal.cian, Pal.rosa, Pal.ambar][tr.index]; nombre: ["Procesador", "Gráfica", "Memoria", "Vídeo"][tr.index]
                                pie: tr.index === 0 && dat.temp ? Math.round(dat.temp)+" °C" : tr.index === 1 && dat.tempGpu ? Math.round(dat.tempGpu)+" °C" : "" } } } }
                Tarjeta { y: 272; width: parent.width; height: parent.height-272
                    Row { anchors.centerIn: parent; spacing: 46
                        T { text: "↓  "+dat.bajada; font.pixelSize: 17; color: Pal.cian }
                        T { text: "↑  "+dat.subida; font.pixelSize: 17; color: Pal.rosa }
                        T { text: "Disco  "+Math.round(dat.disco)+"%"; font.pixelSize: 17; color: Pal.ambar } } }
            }
            // ---------------- acciones
            Item { width: vista.width; height: vista.height
                Grid { anchors.centerIn: parent; columns: 4; spacing: 12
                    Repeater { model: ac.lista
                        Rectangle { id: bo; required property var modelData; width: 200; height: 112; radius: bm.containsMouse ? 34 : 22; color: bm.containsMouse ? Pal.cont : Pal.tarjeta
                            Behavior on radius { NumberAnimation { duration: 160 } } Behavior on color { ColorAnimation { duration: 140 } }
                            Kirigami.Icon { anchors.horizontalCenter: parent.horizontalCenter; y: 24; width: 34; height: 34; isMask: true; color: Pal.primario; source: bo.modelData[2] }
                            T { anchors.horizontalCenter: parent.horizontalCenter; y: 70; text: bo.modelData[1]; font.pixelSize: 15 }
                            MouseArea { id: bm; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { t.cerrar(); sh.lanzar(bo.modelData[3]) } } } } }
            }
        }
    }
}
