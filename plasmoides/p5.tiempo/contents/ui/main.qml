import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore
import org.kde.kirigami as Kirigami

PlasmoidItem {
    id: root
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground
    readonly property bool enBarra: Plasmoid.formFactor === PlasmaCore.Types.Horizontal || Plasmoid.formFactor === PlasmaCore.Types.Vertical
    preferredRepresentation: Plasmoid.formFactor === PlasmaCore.Types.Vertical && width >= 150 ? fullRepresentation : enBarra ? compactRepresentation : fullRepresentation
    readonly property var cfg: Plasmoid.configuration
    Tema { id: tm }
    readonly property color acento: cfg.acento || tm.acento
    Shell { id: sh }
    // En el escritorio, pestaña pequeña que despliega el widget al pasar el ratón (ajuste «pestana»)
    readonly property bool pestana: !enBarra && cfg.pestana
    // en una barra vertical ancha (la barra lateral), el widget entero, a lo ancho
    readonly property bool vertical: Plasmoid.formFactor === PlasmaCore.Types.Vertical
    readonly property bool anchoLateral: vertical && width >= 150
    readonly property bool despierto: !pestana || (!!fullRepresentationItem && !!fullRepresentationItem.abierta)
    fullRepresentation: pestana ? pestanaC : anchoLateral && true ? lateralC : completo
    Component { id: lateralC; Item {
        readonly property var it: cl.item
        readonly property real aw: it && it.Layout.preferredWidth > 0 ? it.Layout.preferredWidth : 300
        readonly property real ah: it && it.Layout.preferredHeight > 0 ? it.Layout.preferredHeight : 200
        Layout.fillWidth: true; Layout.minimumHeight: Math.round(width*ah/aw); Layout.preferredHeight: Layout.minimumHeight; Layout.maximumHeight: Layout.minimumHeight
        Loader { id: cl; anchors.fill: parent; sourceComponent: root.completo } } }
    Component { id: pestanaC; Pestana { titulo: tm.txt.clima; resumen: root.resumen; icono: Plasmoid.icon; acento: root.acento; contenido: root.completo; escala: cfg.escala/100; teclado: false } }
    readonly property string resumen: d ? d.temp + "°" : ""
    Clima { id: cl; latitud: cfg.latitud; longitud: cfg.longitud; unidad: cfg.unidad }
    readonly property var d: cl.datos
    // los días van en mayúsculas si el tema escribe así sus títulos
    readonly property bool may: tm.txt.sistema === tm.txt.sistema.toUpperCase()
    function nombreDia(f) {
        const n = ["dom", "lun", "mar", "mié", "jue", "vie", "sáb"][new Date(f + "T12:00:00").getDay()]
        return may ? n.toUpperCase() : n[0].toUpperCase() + n.slice(1)
    }
    readonly property string aviso: cl.error ? cl.error : "Cargando…"
    toolTipMainText: d ? d.temp + "° · " + cl.texto(d.codigo) : "Tiempo"
    toolTipSubText: d ? "Mín " + d.min + "° · Máx " + d.max + "°" : aviso

    // Versión apaisada (el hueco del antiguo Small.Weather y la barra): sin marco, con un fondo suave
    Component { id: banda; Lienzo {
        w: 440; h: 110
        Layout.preferredWidth: 220; Layout.preferredHeight: 55
        Rectangle { anchors.fill: parent; radius: 22; color: tm.fondo; opacity: cfg.marco ? 0.55*cfg.opacidad/100 : 0 }
        T { anchors.centerIn: parent; visible: !root.d; text: root.aviso; font.family: tm.fuente2; font.pixelSize: 26*tm.k; color: tm.suave }
        Row { visible: !!root.d; anchors.verticalCenter: parent.verticalCenter; x: 12; spacing: 8
            Kirigami.Icon { width: 82; height: 82; anchors.verticalCenter: parent.verticalCenter; source: root.d ? cl.icono(root.d.codigo, root.d.dia) : "" }
            Column { anchors.verticalCenter: parent.verticalCenter; width: 100
                T { text: root.d ? root.d.temp + "°" : ""; font.pixelSize: 56*tm.k; color: root.acento }
                T { text: root.d ? root.d.max + "° / " + root.d.min + "°" : ""; font.family: tm.fuente2; font.pixelSize: 18*tm.k; color: tm.suave } }
            Repeater { model: root.d ? root.d.dias : []
                Column { required property var modelData; width: 54; anchors.verticalCenter: parent.verticalCenter; spacing: 1
                    T { anchors.horizontalCenter: parent.horizontalCenter; text: root.nombreDia(modelData.fecha); font.family: tm.fuente2; font.pixelSize: 16*tm.k }
                    Kirigami.Icon { anchors.horizontalCenter: parent.horizontalCenter; width: 32; height: 32; source: cl.icono(modelData.codigo) }
                    T { anchors.horizontalCenter: parent.horizontalCenter; text: modelData.max + "°"; font.family: tm.fuente2; font.pixelSize: 15*tm.k } } } }
    } }
    compactRepresentation: banda
    property Component completo: Item {
        id: rep
        Layout.preferredWidth: 360; Layout.preferredHeight: 250
        readonly property bool apaisado: width > 2.4*height
        Loader { anchors.fill: parent; active: rep.apaisado; sourceComponent: banda }
        Lienzo {
            anchors.fill: parent; visible: !rep.apaisado
            w: 360; h: 250
            Marco { anchors.fill: parent; titulo: tm.txt.clima; acento: root.acento; visibleMarco: cfg.marco; opacidad: cfg.opacidad/100
                T { anchors.centerIn: parent; visible: !root.d; text: root.aviso; font.family: tm.fuente2; font.pixelSize: 24*tm.k; color: tm.suave }
                Item { anchors.fill: parent; visible: !!root.d
                    // ahora: icono, temperatura, estado y mín/máx de hoy
                    Kirigami.Icon { id: ic; width: 84; height: 84; source: root.d ? cl.icono(root.d.codigo, root.d.dia) : "" }
                    Column { anchors { left: ic.right; leftMargin: 8; verticalCenter: ic.verticalCenter } spacing: 0
                        T { text: root.d ? root.d.temp + "°" : ""; font.pixelSize: 62*tm.k; color: root.acento }
                        T { width: 120; elide: Text.ElideRight; text: root.d ? cl.texto(root.d.codigo) : ""; font.family: tm.fuente2; font.pixelSize: 17*tm.k; color: tm.suave } }
                    Column { anchors { right: parent.right; verticalCenter: ic.verticalCenter } spacing: 4
                        T { anchors.right: parent.right; text: root.d ? "▲ " + root.d.max + "°" : ""; font.family: tm.fuente2; font.pixelSize: 21*tm.k; color: tm.cpu }
                        T { anchors.right: parent.right; text: root.d ? "▼ " + root.d.min + "°" : ""; font.family: tm.fuente2; font.pixelSize: 21*tm.k; color: tm.ram } }
                    // los 4 días siguientes
                    Row { anchors { bottom: parent.bottom; left: parent.left; right: parent.right }
                        Repeater { model: root.d ? root.d.dias : []
                            Column { required property var modelData; width: parent.width/4; spacing: 1
                                T { anchors.horizontalCenter: parent.horizontalCenter; text: root.nombreDia(modelData.fecha); font.family: tm.fuente2; font.pixelSize: 16*tm.k }
                                Kirigami.Icon { anchors.horizontalCenter: parent.horizontalCenter; width: 32; height: 32; source: cl.icono(modelData.codigo) }
                                T { anchors.horizontalCenter: parent.horizontalCenter; text: modelData.max + "° " + modelData.min + "°"; font.family: tm.fuente2; font.pixelSize: 15*tm.k; color: tm.suave } } } }
                }
            }
        }
    }
}
