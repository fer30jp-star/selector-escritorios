import QtQuick
// Tiempo de Open-Meteo (sin clave) para el widget `tiempo`, cada 15 min.
// En Tessel lo pide el proveedor Tiempo del anfitrión (caché compartida, ver ProveedorClima.qml);
// en Plasma, o si el anfitrión aún no lo tiene, con curl a través de Shell.
// Sin latitud/longitud usa la ciudad de la zona horaria del sistema (zone1970.tab).
Item {
    id: cl
    property string latitud: ""
    property string longitud: ""
    property string unidad: "celsius"
    // {temp, codigo, dia, min, max, dias: [{fecha, codigo, min, max}]} (dias: los 4 siguientes a hoy)
    property var datos: null
    property string error: ""
    readonly property string clave: latitud + "," + longitud + "," + unidad
    ProveedorClima { id: pc }
    Shell { id: shc }
    Connections {
        target: pc.obj
        function onListo(c, texto, err) { if (c === cl.clave) cl.procesar(texto, err) }
    }
    Timer { id: pausa; interval: 400; onTriggered: cl.pedir() }  // junta los cambios de config seguidos
    onClaveChanged: pausa.restart()
    Timer { interval: 15*60*1000; running: true; repeat: true; onTriggered: cl.pedir() }
    Component.onCompleted: pedir()

    function pedir() {
        if (pc.obj) { pc.obj.pedir(latitud, longitud, unidad); return }
        if (latitud.trim() && longitud.trim()) { descargar(latitud.trim(), longitud.trim()); return }
        shc.run("readlink -f /etc/localtime; cat /usr/share/zoneinfo/zone1970.tab /usr/share/zoneinfo/zone.tab", (s) => {
            const l = s.split("\n"), zona = l[0].split("/zoneinfo/").pop()
            for (const f of l) {
                const c = f.split("\t")
                if (c.length < 3 || c[2] !== zona) continue
                const m = c[1].match(/^([+-])(\d\d)(\d\d)(\d\d)?([+-])(\d{3})(\d\d)(\d\d)?$/)  // ISO 6709
                if (!m) continue
                const g = (s, a, b, d) => (s === "+" ? 1 : -1)*(+a + b/60 + (+d || 0)/3600)
                descargar(g(m[1], m[2], m[3], m[4]).toFixed(4), g(m[5], m[6], m[7], m[8]).toFixed(4)); return
            }
            error = "Sin ubicación"
        })
    }
    function descargar(lat, lon) {
        const url = "https://api.open-meteo.com/v1/forecast?latitude=" + lat + "&longitude=" + lon + "&timezone=auto&forecast_days=5"
            + "&current=temperature_2m,weather_code,is_day&daily=weather_code,temperature_2m_max,temperature_2m_min"
            + (unidad === "fahrenheit" ? "&temperature_unit=fahrenheit" : "")
        shc.run("curl -sf --max-time 20 -A escritorios " + shc.q(url), (s, cod) => procesar(cod === 0 ? s : "", cod === 0 ? "" : "Sin conexión"))
    }
    function procesar(texto, err) {
        error = err || ""
        if (!texto) return  // se queda con lo último que hubo
        try {
            const j = JSON.parse(texto), d = j.daily
            const dia = (i) => ({fecha: d.time[i], codigo: d.weather_code[i], min: Math.round(d.temperature_2m_min[i]), max: Math.round(d.temperature_2m_max[i])})
            datos = {temp: Math.round(j.current.temperature_2m), codigo: j.current.weather_code, dia: j.current.is_day === 1,
                     min: dia(0).min, max: dia(0).max, dias: [1, 2, 3, 4].filter(i => i < d.time.length).map(dia)}
        } catch (e) { error = "Respuesta no válida" }
    }
    // Código WMO → icono del tema y texto
    function icono(c, deDia) {
        const n = deDia === false ? "-night" : ""
        return c === 0 ? "weather-clear" + n : c <= 2 ? "weather-few-clouds" + n : c === 3 ? "weather-overcast" : c <= 48 ? "weather-fog"
             : c <= 57 ? "weather-showers-scattered" : c <= 67 ? "weather-showers" : c <= 77 ? "weather-snow" : c <= 82 ? "weather-showers"
             : c <= 86 ? "weather-snow" : "weather-storm"
    }
    function texto(c) {
        return ({0: "Despejado", 1: "Casi despejado", 2: "Algo nublado", 3: "Nublado", 45: "Niebla", 48: "Niebla helada", 51: "Llovizna", 53: "Llovizna",
                 55: "Llovizna intensa", 56: "Llovizna helada", 57: "Llovizna helada", 61: "Lluvia débil", 63: "Lluvia", 65: "Lluvia fuerte", 66: "Lluvia helada",
                 67: "Lluvia helada", 71: "Nieve débil", 73: "Nieve", 75: "Nieve fuerte", 77: "Granizo fino", 80: "Chubascos", 81: "Chubascos", 82: "Chubascos fuertes",
                 85: "Chubascos de nieve", 86: "Chubascos de nieve", 95: "Tormenta", 96: "Tormenta con granizo", 99: "Tormenta con granizo"})[c] || ""
    }
}
