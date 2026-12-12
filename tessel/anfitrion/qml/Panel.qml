import QtQuick
import QtQuick.Layouts
import org.kde.layershell as LayerShell
import Anfitrion
// Un panel de KDE: ventana layer-shell pegada a su borde, con el fondo del tema de Plasma del perfil y los applets en fila
// (o columna) en modo compacto. Los panelspacer se estiran. Con visibilidad «ocultar» se queda en una franja de 3 px
// y sale al pasar el ratón. El globo (fullRepresentation de un applet compacto) es otra ventana junto al panel.
Window {
    id: p
    property var datos: ({})
    property string tema: ""
    property color texto: "white"
    property int pantallaAncho: 1920
    property int pantallaAlto: 1080
    readonly property var ls: LayerShell.Window
    // el anfitrión les pone la pantalla del panel (layer-shell quiere un QScreen)
    readonly property QtObject ventanaGlobo: globo
    readonly property QtObject ventanaAtrapa: atrapa
    readonly property string borde: datos.borde || "bottom"
    readonly property bool vert: borde === "left" || borde === "right"
    readonly property int grosor: datos.grosor || 44
    readonly property int hueco: datos.flotante ? 8 : 0
    readonly property bool hayEspaciador: (datos.applets || []).some(a => a.plugin === "org.kde.plasma.panelspacer" && a.expandir !== false)
    readonly property bool llenar: datos.largo === "llenar" || hayEspaciador
    // visibilidad de Plasma: 1 = ocultar solo; el panel principal (el del menú) se queda siempre a la vista
    readonly property bool ocultable: datos.visibilidad === 1 && !(datos.applets || []).some(a => /\.menu$/.test(a.plugin))
    property bool mostrar: !ocultable
    readonly property var m: Anfitrion.margenesPanel(tema, "widgets/panel-background", borde, !!datos.flotante)  // [izq, arr, der, aba]
    readonly property int largoContenido: (vert ? fila.implicitHeight + m[1] + m[3] : fila.implicitWidth + m[0] + m[2])
    readonly property int largo: llenar ? (vert ? pantallaAlto : pantallaAncho) - 2 * hueco : Math.max(grosor, largoContenido)
    // dónde empieza el panel a lo largo del borde (para colocar el globo)
    readonly property int inicio: llenar || datos.alineacion === "izquierda" ? hueco
                                : datos.alineacion === "derecha" ? (vert ? pantallaAlto : pantallaAncho) - largo - hueco
                                : Math.round(((vert ? pantallaAlto : pantallaAncho) - largo) / 2)

    color: "transparent"
    width: vert ? (mostrar ? grosor : 3) : largo
    height: vert ? largo : (mostrar ? grosor : 3)
    LayerShell.Window.scope: "escritorios-tessel-panel"
    LayerShell.Window.layer: LayerShell.Window.LayerTop
    LayerShell.Window.anchors: {
        const A = LayerShell.Window
        let a = borde === "top" ? A.AnchorTop : borde === "bottom" ? A.AnchorBottom : borde === "left" ? A.AnchorLeft : A.AnchorRight
        const ini = vert ? A.AnchorTop : A.AnchorLeft, fin = vert ? A.AnchorBottom : A.AnchorRight
        if (llenar) a |= ini | fin
        else if (datos.alineacion === "izquierda") a |= ini
        else if (datos.alineacion === "derecha") a |= fin
        return a
    }
    LayerShell.Window.exclusionZone: ocultable ? 0 : grosor + hueco
    LayerShell.Window.keyboardInteractivity: LayerShell.Window.KeyboardInteractivityNone
    LayerShell.Window.wantsToBeOnActiveScreen: false
    // flotante: hueco alrededor; oculto, la franja va pegada al borde para que el ratón la encuentre
    function margenes() {
        const e = mostrar ? hueco : 0
        Anfitrion.margenes4(ls, borde === "left" ? e : hueco, borde === "top" ? e : hueco, borde === "right" ? e : hueco, borde === "bottom" ? e : hueco)
    }
    Component.onCompleted: margenes()
    onMostrarChanged: margenes()

    // ---------------- ocultar solo
    HoverHandler { id: encima; enabled: p.ocultable; onHoveredChanged: if (hovered) { esconder.stop(); p.mostrar = true } else if (!globo.visible) esconder.restart() }
    Timer { id: esconder; interval: 700; onTriggered: if (p.ocultable && !encima.hovered && !globo.visible) p.mostrar = false }

    // ---------------- fondo del tema (FrameSvg pintado a medida)
    Image {
        id: fondo
        anchors.fill: parent
        visible: p.mostrar
        cache: false
        source: ""
        Timer { id: repintar; interval: 60; onTriggered: fondo.source = Anfitrion.fondoPanel(p.tema, "widgets/panel-background", p.borde, !!p.datos.flotante, p.width, p.height, p.llenar && !p.datos.flotante, p.llenar && !p.datos.flotante) }
    }
    onWidthChanged: repintar.restart()
    onHeightChanged: repintar.restart()

    // ---------------- applets
    Item {
        id: dentro
        // tamaño fijo (el del panel a la vista), aunque la ventana encoja a una franja al ocultarse
        x: p.m[0]; y: p.m[1]
        width: (p.vert ? p.grosor : p.width) - p.m[0] - p.m[2]
        height: (p.vert ? p.height : p.grosor) - p.m[1] - p.m[3]
        // oculto con opacidad, no con visible: el GridLayout no cuenta los invisibles y el panel perdería su largo
        opacity: p.mostrar ? 1 : 0
        enabled: p.mostrar
        GridLayout {
            id: fila
            anchors.fill: parent
            flow: p.vert ? GridLayout.TopToBottom : GridLayout.LeftToRight
            rows: p.vert ? -1 : 1; columns: p.vert ? 1 : -1
            rowSpacing: 2; columnSpacing: 2
            Repeater {
                model: p.datos.applets || []
                delegate: Item {
                    id: ranura
                    required property var modelData
                    readonly property bool espaciador: modelData.plugin === "org.kde.plasma.panelspacer"
                    readonly property Item cosa: carga.item ? (carga.item.representacion || carga.item) : null
                    readonly property real lado: p.vert ? dentro.width : dentro.height
                    function medida(r) {
                        if (!r) return lado
                        const L = r.Layout
                        const v = p.vert ? (L.preferredHeight > 0 ? L.preferredHeight : L.minimumHeight > 0 ? L.minimumHeight : r.implicitHeight)
                                         : (L.preferredWidth > 0 ? L.preferredWidth : L.minimumWidth > 0 ? L.minimumWidth : r.implicitWidth)
                        return v > 0 ? v : lado
                    }
                    readonly property real largo: espaciador ? (modelData.expandir === false ? (modelData.largo || 8) : 0) : medida(cosa)
                    visible: !(carga.item && carga.item.oculto === true)
                    Layout.fillWidth: !p.vert && espaciador && modelData.expandir !== false
                    Layout.fillHeight: p.vert ? (espaciador && modelData.expandir !== false) : true
                    Layout.preferredWidth: p.vert ? dentro.width : largo
                    Layout.preferredHeight: p.vert ? largo : dentro.height
                    Layout.minimumWidth: p.vert ? 0 : (espaciador ? 0 : largo)
                    Layout.minimumHeight: p.vert ? (espaciador ? 0 : largo) : 0
                    Loader {
                        id: carga
                        anchors.fill: parent
                        active: !ranura.espaciador
                        Component.onCompleted: if (!ranura.espaciador && ranura.modelData.url)
                            setSource(ranura.modelData.url, Object.assign({}, ranura.modelData.props || {},
                                ranura.modelData.propio ? { tesselConfig: Anfitrion.config(ranura.modelData.id), tesselFormFactor: p.vert ? 3 : 2,
                                                           tesselLocation: ({top: 3, bottom: 4, left: 5, right: 6})[p.borde], tesselPanel: p }
                                                       : { panel: p }))
                    }
                }
            }
        }
    }

    // ---------------- globo: la representación completa de un applet compacto, junto al panel
    property var duenio: null
    function globo(pi, abrir) {
        if (!abrir) { if (duenio === pi) { duenio = null; globo.visible = false; atrapa.visible = false } return }
        if (duenio && duenio !== pi) duenio.expanded = false
        duenio = pi
        const r = pi.representacion || pi
        const c = r.mapToItem(dentro, 0, 0)
        globo.centro = p.inicio + (p.vert ? c.y + m[1] + r.height / 2 : c.x + m[0] + r.width / 2)
        cargaGlobo.sourceComponent = pi.fullRepresentation
        atrapa.visible = true
        globo.visible = true
        globo.requestActivate()
    }
    // abre o cierra el globo de un botón propio (Residente, Boton… con su propio Component)
    function globoDe(item, comp, abrir) {
        if (!abrir) { duenio = null; globo.visible = false; atrapa.visible = false; return }
        if (duenio && duenio.expanded !== undefined) duenio.expanded = false
        duenio = item
        const c = item.mapToItem(dentro, 0, 0)
        globo.centro = p.inicio + (p.vert ? c.y + m[1] + item.height / 2 : c.x + m[0] + item.width / 2)
        cargaGlobo.sourceComponent = comp
        atrapa.visible = true
        globo.visible = true
        globo.requestActivate()
    }
    function cerrarGlobo() {
        if (duenio && duenio.expanded !== undefined) duenio.expanded = false
        duenio = null; globo.visible = false; atrapa.visible = false
        if (ocultable) esconder.restart()
    }
    // con el globo abierto, un clic fuera lo cierra (como en Plasma): ventana transparente que cubre la pantalla
    Window {
        id: atrapa
        readonly property var ls: LayerShell.Window
        visible: false
        color: "transparent"
        flags: Qt.FramelessWindowHint
        LayerShell.Window.scope: "escritorios-tessel-atrapa"
        LayerShell.Window.layer: LayerShell.Window.LayerTop
        LayerShell.Window.anchors: LayerShell.Window.AnchorTop | LayerShell.Window.AnchorBottom | LayerShell.Window.AnchorLeft | LayerShell.Window.AnchorRight
        LayerShell.Window.exclusionZone: -1
        LayerShell.Window.keyboardInteractivity: LayerShell.Window.KeyboardInteractivityNone
        LayerShell.Window.wantsToBeOnActiveScreen: false
        MouseArea { anchors.fill: parent; acceptedButtons: Qt.AllButtons; onPressed: p.cerrarGlobo() }
    }
    Window {
        id: globo
        property real centro: 0
        readonly property Item cosa: cargaGlobo.item
        readonly property int ancho: cosa ? Math.max(120, cosa.Layout.preferredWidth > 0 ? cosa.Layout.preferredWidth : cosa.Layout.minimumWidth > 0 ? cosa.Layout.minimumWidth : cosa.implicitWidth > 0 ? cosa.implicitWidth : 360) : 360
        readonly property int alto: cosa ? Math.max(80, cosa.Layout.preferredHeight > 0 ? cosa.Layout.preferredHeight : cosa.Layout.minimumHeight > 0 ? cosa.Layout.minimumHeight : cosa.implicitHeight > 0 ? cosa.implicitHeight : 360) : 360
        readonly property var mg: Anfitrion.margenesPanel(p.tema, "dialogs/background", "", true)
        width: ancho + mg[0] + mg[2]; height: alto + mg[1] + mg[3]
        visible: false
        color: "transparent"
        flags: Qt.FramelessWindowHint
        LayerShell.Window.scope: "escritorios-tessel-globo"
        LayerShell.Window.layer: LayerShell.Window.LayerTop
        LayerShell.Window.anchors: {
            const A = LayerShell.Window
            const b = p.borde === "top" ? A.AnchorTop : p.borde === "bottom" ? A.AnchorBottom : p.borde === "left" ? A.AnchorLeft : A.AnchorRight
            return b | (p.vert ? A.AnchorTop : A.AnchorLeft)
        }
        LayerShell.Window.exclusionZone: -1
        LayerShell.Window.keyboardInteractivity: LayerShell.Window.KeyboardInteractivityOnDemand
        LayerShell.Window.wantsToBeOnActiveScreen: false
        function colocar() {
            const total = p.vert ? p.pantallaAlto : p.pantallaAncho
            const lado = p.vert ? height : width
            const a = Math.max(8, Math.min(total - lado - 8, Math.round(centro - lado / 2)))
            const fuera = p.grosor + 2 * p.hueco + 4  // exclusionZone -1: no respeta la zona del panel
            if (p.vert) Anfitrion.margenes4(globo.ls, fuera, a, fuera, 0)
            else Anfitrion.margenes4(globo.ls, a, fuera, 0, fuera)
        }
        readonly property var ls: LayerShell.Window
        onCentroChanged: colocar()
        onWidthChanged: { colocar(); repintarGlobo.restart() }
        onHeightChanged: { colocar(); repintarGlobo.restart() }
        onVisibleChanged: if (visible) { colocar(); repintarGlobo.restart() }
        onActiveChanged: if (!active && visible) cierreDiferido.restart()
        Timer { id: cierreDiferido; interval: 150; onTriggered: if (!globo.active && globo.visible) p.cerrarGlobo() }
        Image {
            id: fondoGlobo
            anchors.fill: parent
            cache: false
            Timer { id: repintarGlobo; interval: 30; onTriggered: fondoGlobo.source = Anfitrion.fondoPanel(p.tema, "dialogs/background", "", true, globo.width, globo.height, false, false) }
        }
        Item {
            anchors { fill: parent; leftMargin: globo.mg[0]; topMargin: globo.mg[1]; rightMargin: globo.mg[2]; bottomMargin: globo.mg[3] }
            focus: true
            Keys.onEscapePressed: p.cerrarGlobo()
            Loader { id: cargaGlobo; anchors.fill: parent }
        }
    }
}
