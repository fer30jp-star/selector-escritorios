import QtQuick
import QtQuick.Controls as QQC
import org.kde.kirigami as Kirigami
import org.kde.taskmanager as TaskManager
import org.kde.plasma.private.volume as PV
// Barra de aplicaciones en marcha, la misma abajo en todos los menús: ventanas abiertas (gestor de tareas
// de KDE) y lo que suena (plasma-pa). Clic: ir a la ventana · altavoz: silenciar · rueda sobre el altavoz:
// volumen · rueda en la barra: desplazarla · clic central: cerrar la ventana.
Item {
    id: a
    property real u: 1
    property bool activo: true
    property string titulo: "EN MARCHA"
    property color fondo: "#0b0b0b"
    property color texto: "#f6f4ef"
    property color acento: "#e60012"
    property color suave: "#9a9590"
    property string letra: ""
    property real radio: 0
    property color resalte: Qt.alpha(acento, 0.85)
    signal elegida()
    readonly property string fam: letra !== "" ? letra : Kirigami.Theme.defaultFont.family
    readonly property int cuantas: filas.length

    // ---------------------------------------------------------------- datos
    TaskManager.TasksModel {
        id: tareas
        filterByVirtualDesktop: false; filterByScreen: false; filterByActivity: false; filterHidden: false
        groupMode: TaskManager.TasksModel.GroupDisabled
        sortMode: TaskManager.TasksModel.SortAlpha
        onCountChanged: rehacer.restart()
        onDataChanged: rehacer.restart()
    }
    Instantiator {
        id: instancias
        model: PV.SinkInputModel {}
        delegate: QtObject { required property var model; readonly property var po: model.PulseObject }
        onObjectAdded: rehacer.restart()
        onObjectRemoved: rehacer.restart()
    }
    Timer { id: rehacer; interval: 120; onTriggered: a.calcular() }
    onActivoChanged: if (activo) calcular()

    property var filas: []
    function norm(s) { return String(s || "").toLowerCase().replace(/\.desktop$/, "").replace(/[^a-z0-9.]/g, "") }
    function iguala(f, pid, ids) {
        const p = f.properties || {}
        if (pid > 0 && Number(p["application.process.id"]) === pid) return true
        const nombres = [p["application.name"], p["application.process.binary"], p["pipewire.access.portal.app_id"], p["application.icon_name"], f.client ? f.client.name : ""].map(norm).filter(x => x.length > 2)
        return nombres.some(x => ids.some(i => i === x || i.endsWith("." + x) || x.endsWith("." + i) || (i.length > 3 && x.startsWith(i)) || (x.length > 3 && i.startsWith(x))))
    }
    function calcular() {
        if (!activo) return
        const todos = []
        for (let i = 0; i < instancias.count; i++) { const o = instancias.objectAt(i); if (o && o.po && !o.po.virtualStream) todos.push(o.po) }
        const R = TaskManager.AbstractTasksModel, usados = new Set(), out = []
        for (let i = 0; i < tareas.count; i++) {
            const ix = tareas.index(i, 0)
            if (!tareas.data(ix, R.IsWindow)) continue
            const pid = Number(tareas.data(ix, R.AppPid) || 0)
            const ids = [tareas.data(ix, R.AppId), tareas.data(ix, R.AppName)].map(norm).filter(x => x.length > 1)
            const suyos = todos.filter(f => iguala(f, pid, ids))
            suyos.forEach(f => usados.add(f))
            out.push({fila: i, nombre: tareas.data(ix, R.AppName) || tareas.data(ix, Qt.DisplayRole) || "", ventana: tareas.data(ix, Qt.DisplayRole) || "",
                      icono: tareas.data(ix, Qt.DecorationRole), flujos: suyos, activa: !!tareas.data(ix, R.IsActive)})
        }
        // lo que suena sin ventana (reproductores en la bandeja, navegadores en segundo plano…)
        for (const f of todos) if (!usados.has(f)) {
            const p = f.properties || {}
            out.push({fila: -1, nombre: p["application.name"] || (f.client ? f.client.name : "") || f.name || "Sonido", ventana: f.name || "",
                      icono: p["application.icon_name"] || "audio-volume-high", flujos: [f], activa: false})
        }
        filas = out
    }
    function ir(e) { if (e.fila >= 0) { tareas.requestActivate(tareas.makeModelIndex(e.fila)); a.elegida() } }
    function cerrar(e) { if (e.fila >= 0) tareas.requestClose(tareas.makeModelIndex(e.fila)) }
    function mudo(e) { return e.flujos.length > 0 && e.flujos.every(f => f.muted) }
    function silenciar(e) { const m = !mudo(e); e.flujos.forEach(f => f.muted = m) }
    function volumen(e, d) { e.flujos.forEach(f => { f.volume = Math.round(Math.max(0, Math.min(1.5, f.volume/65536 + d))*65536); if (d > 0) f.muted = false }) }

    // ---------------------------------------------------------------- vista
    Rectangle { anchors.fill: parent; radius: a.radio*a.u; color: Qt.alpha(a.fondo, 0.9); border.color: a.acento; border.width: Math.max(1, 3*a.u) }
    MouseArea { anchors.fill: parent }   // que un clic en la barra no cierre el menú
    Column {
        id: cab
        x: 20*a.u; anchors.verticalCenter: parent.verticalCenter; spacing: 0
        Text { text: a.titulo; color: a.acento; font.family: a.fam; font.pixelSize: 26*a.u; font.bold: a.letra === ""; renderType: Text.CurveRendering }
        Text { text: a.cuantas === 1 ? "1 app" : a.cuantas + " apps"; color: a.suave; font.family: a.fam; font.pixelSize: 17*a.u; renderType: Text.CurveRendering }
    }
    Text { anchors.centerIn: lista; visible: a.cuantas === 0; text: "Nada en marcha"; color: a.suave; font.family: a.fam; font.pixelSize: 20*a.u; renderType: Text.CurveRendering }
    ListView {
        id: lista
        anchors { left: cab.right; right: parent.right; top: parent.top; bottom: parent.bottom; leftMargin: 20*a.u; rightMargin: 12*a.u; topMargin: 10*a.u; bottomMargin: 10*a.u }
        orientation: ListView.Horizontal
        clip: true; spacing: 8*a.u; model: a.filas; boundsBehavior: Flickable.StopAtBounds
        QQC.ScrollBar.horizontal: QQC.ScrollBar { policy: lista.contentWidth > lista.width ? QQC.ScrollBar.AsNeeded : QQC.ScrollBar.AlwaysOff }
        WheelHandler { onWheel: e => { lista.contentX = Math.max(0, Math.min(lista.contentWidth-lista.width, lista.contentX-(e.angleDelta.y || e.angleDelta.x))) } }
        delegate: Item {
            id: d
            required property var modelData
            readonly property bool suena: modelData.flujos.some(f => !f.corked && !f.muted)
            readonly property bool callada: a.mudo(modelData)
            width: 290*a.u; height: ListView.view.height
            Rectangle { anchors.fill: parent; radius: a.radio*a.u; color: hm.containsMouse ? a.resalte : Qt.alpha(a.fondo, 0.82)
                border.color: d.modelData.activa ? a.acento : Qt.alpha(a.texto, 0.25); border.width: Math.max(1, 2*a.u) }
            MouseArea {
                id: hm
                anchors.fill: parent; hoverEnabled: true; cursorShape: d.modelData.fila >= 0 ? Qt.PointingHandCursor : Qt.ArrowCursor
                acceptedButtons: Qt.LeftButton | Qt.MiddleButton
                onClicked: m => { if (m.button === Qt.MiddleButton) a.cerrar(d.modelData); else a.ir(d.modelData) }
            }
            Kirigami.Icon { id: ic; x: 12*a.u; anchors.verticalCenter: parent.verticalCenter; width: 40*a.u; height: width; source: d.modelData.icono || "application-x-executable" }
            Column {
                anchors { left: ic.right; leftMargin: 12*a.u; right: alt.left; rightMargin: 8*a.u; verticalCenter: parent.verticalCenter }
                Text { width: parent.width; elide: Text.ElideRight; text: d.modelData.nombre; color: a.texto; font.family: a.fam; font.pixelSize: 21*a.u; renderType: Text.CurveRendering }
                Text { width: parent.width; elide: Text.ElideRight; visible: text !== "" && text !== d.modelData.nombre; text: d.modelData.ventana; color: hm.containsMouse ? a.texto : a.suave
                    font.pixelSize: 14*a.u; renderType: Text.CurveRendering }
            }
            // altavoz: solo si la aplicación tiene sonido
            Rectangle {
                id: alt
                visible: d.modelData.flujos.length > 0
                anchors { right: parent.right; rightMargin: 10*a.u; verticalCenter: parent.verticalCenter }
                width: visible ? 46*a.u : 0; height: 46*a.u; radius: width/2
                color: am.containsMouse ? a.texto : d.callada ? Qt.alpha(a.acento, 0.9) : "transparent"; border.color: a.texto; border.width: Math.max(1, 2*a.u)
                Kirigami.Icon { anchors.centerIn: parent; width: 26*a.u; height: width; isMask: true; color: am.containsMouse ? a.fondo : a.texto
                    source: d.callada ? "audio-volume-muted-symbolic" : d.suena ? "audio-volume-high-symbolic" : "audio-volume-low-symbolic" }
                // nivel de volumen alrededor
                Rectangle { anchors { left: parent.left; right: parent.right; top: parent.bottom; topMargin: 2*a.u } height: 3*a.u; color: Qt.alpha(a.texto, 0.25)
                    Rectangle { height: parent.height; color: a.acento; width: parent.width*Math.min(1, (d.modelData.flujos[0] ? d.modelData.flujos[0].volume : 0)/65536) } }
                MouseArea { id: am; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                    onClicked: a.silenciar(d.modelData)
                    onWheel: w => a.volumen(d.modelData, w.angleDelta.y > 0 ? 0.05 : -0.05) }
                QQC.ToolTip.visible: am.containsMouse; QQC.ToolTip.delay: 600
                QQC.ToolTip.text: (d.callada ? "Quitar silencio" : "Silenciar") + " · rueda: volumen " + Math.round((d.modelData.flujos[0] ? d.modelData.flujos[0].volume : 0)/655.36) + " %"
            }
        }
    }
}
