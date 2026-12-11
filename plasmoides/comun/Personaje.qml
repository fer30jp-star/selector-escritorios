import QtQuick
// Corredor dibujado: gato, ladrón, ninja, sapo o robot. `fase` avanza el paso.
Canvas {
    id: p
    property string quien: "gato"
    property real fase: 0
    property bool dormido: false
    property color acento: "#e60012"
    onFaseChanged: requestPaint()
    onQuienChanged: requestPaint()
    onDormidoChanged: requestPaint()
    onAcentoChanged: requestPaint()
    onPaint: {
        const g = getContext("2d"); g.reset(); const e = Math.min(width/120, height/90); g.translate((width-120*e)/2, (height-90*e)/2); g.scale(e, e); g.lineCap = "round"; g.lineJoin = "round"
        const f = fase, sin = Math.sin, cos = Math.cos
        const L = (pts, w, c) => { g.strokeStyle = c; g.lineWidth = w; g.beginPath(); pts.forEach((q, i) => i ? g.lineTo(q[0], q[1]) : g.moveTo(q[0], q[1])); g.stroke() }
        const P = (pts, c) => { g.fillStyle = c; g.beginPath(); pts.forEach((q, i) => i ? g.lineTo(q[0], q[1]) : g.moveTo(q[0], q[1])); g.closePath(); g.fill() }
        const O = (x, y, rx, ry, c) => { g.fillStyle = c; g.beginPath(); g.ellipse(x-rx, y-ry, 2*rx, 2*ry); g.fill() }
        // sombra en el suelo
        O(60, 86, 34+4*sin(2*f), 3, "#50000000")
        if (dormido) g.globalAlpha = 0.85
        if (quien === "gato") {
            const y = dormido ? 14 : -3*Math.abs(sin(f)), k = dormido ? 0 : 1
            for (const [c, w] of [["#f6f4ef", 6], ["#16161a", 0]]) {
                const ex = w
                L([[30, 52+y], [18, 44+y-4*k*sin(f)], [10, 30+y+6*k*sin(f+1)]], 7+ex, c)
                if (!dormido) for (const [x, a] of [[40, 0], [46, Math.PI*.35], [76, Math.PI], [82, Math.PI*1.35]]) { const s = sin(f+a), u = cos(f+a); L([[x, 58+y], [x+9*s, 70+y/2], [x+14*s+(u > 0 ? 3 : -3), 83-6*Math.max(0, u)]], 7+ex, c) }
                O(58, 54+y, 30+ex/2, 14+ex/2, c); O(90, 38+y, 17+ex/2, 15+ex/2, c)
                P([[78-ex/2, 32+y], [80, 12+y-ex/2], [92, 24+y]], c); P([[92, 24+y], [104+ex/2, 12+y-ex/2], [105+ex/2, 34+y]], c)
            }
            O(98, 44+y, 8, 6, "#f6f4ef"); O(62, 62+y, 18, 5, "#f6f4ef")
            if (dormido) { L([[86, 37+y], [92, 39+y]], 2, "#f6f4ef"); L([[98, 37+y], [104, 36+y]], 2, "#f6f4ef") }
            else { O(90, 35+y, 4.5, 5.5, "#5ad0ff"); O(101, 35+y, 3.6, 5, "#5ad0ff"); O(91, 35+y, 1.6, 4, "#101010"); O(102, 35+y, 1.4, 3.6, "#101010") }
            O(103, 42+y, 2, 1.5, "#101010"); L([[76, 48+y], [86, 55+y], [98, 54+y]], 6, "#ffcf3f"); O(90, 57+y, 4, 4, acento)
        } else if (quien === "ladron" || quien === "ninja") {
            const n = quien === "ninja", y = dormido ? 0 : -4*Math.abs(sin(f)), ropa = n ? "#ff7a00" : "#15151a", pant = n ? "#e06000" : "#0d0d10", piel = "#ffd9ae"
            const hx = 60, hy = 58+y
            const pierna = (a, c) => { const s = dormido ? .15*sin(a) : sin(f+a), u = dormido ? 0 : cos(f+a), kx = hx+13*s+4, ky = hy+13-4*Math.max(0, u); L([[hx, hy], [kx, ky], [kx-5+9*s, ky+13-9*Math.max(0, u)]], 8, c); O(kx-2+9*s, ky+14-9*Math.max(0, u), 5, 3, n ? "#1d3557" : "#e60012") }
            pierna(Math.PI, n ? "#c04f00" : "#000")
            if (!n) for (let i = 0; i < 2; i++) P([[62, 36+y], [hx-4, hy+2], [hx-30-6*sin(f+i), hy+4+10*i+6*sin(f*1.4+i)], [hx-22, hy-8]], "#15151a")
            // brazos hacia atrás, a lo ninja
            L([[72, 34+y], [54, 38+y], [34, 33+y+4*sin(f)]], 7, n ? "#c04f00" : "#000"); O(33, 33+y+4*sin(f), 4, 4, n ? piel : "#e60012")
            pierna(0, pant); L([[hx, hy], [74, 34+y]], 16, ropa); if (n) L([[hx+2, hy-2], [75, 35+y]], 6, "#1b1b22")
            L([[73, 33+y], [54, 33+y], [33, 25+y-4*sin(f)]], 7, ropa); O(32, 25+y-4*sin(f), 4, 4, n ? piel : "#e60012")
            O(83, 24+y, 12, 12, piel)
            if (n) {
                P([[70, 22+y], [63, 14+y], [72, 13+y], [69, 2+y], [80, 8+y], [86, -2+y], [89, 8+y], [99, 4+y], [96, 14+y], [90, 18+y]], "#ffd23f")
                L([[71, 19+y], [95, 19+y]], 6, "#1d3557"); L([[84, 19+y], [93, 19+y]], 5, "#c3cad0"); L([[71, 19+y], [58, 16+y+3*sin(f*1.5)], [48, 21+y+4*sin(f*1.5+1)]], 4, "#1d3557")
                O(90, 25+y, 1.8, 2.8, "#1769c9"); for (const dy of [27, 30, 33]) L([[82, dy+y], [87, dy-1+y]], 1, "#7a4a2a")
            } else {
                P([[70, 24+y], [68, 10+y], [78, 6+y], [84, 10+y], [94, 6+y], [97, 16+y], [92, 19+y], [82, 16+y], [76, 24+y]], "#0d0d10")
                P([[78, 20+y], [97, 17+y], [96, 26+y], [88, 24+y], [80, 27+y]], "#f6f4ef"); O(84, 22.5+y, 2.4, 1.6, "#0b0b0b"); O(92, 21+y, 2.2, 1.6, "#0b0b0b")
            }
        } else if (quien === "sapo") {
            const s = dormido ? 0 : Math.max(0, sin(f)), y = -22*s
            L([[42, 62+y], [26, 64+y+10*s], [30-12*s, 82+y*.4]], 11, "#b8400f"); L([[78, 66+y], [84+8*s, 78+y*.5], [92+8*s, 83+y*.6]], 8, "#b8400f")
            O(60, 58+y, 31, 22-3*(1-s), "#e2601f"); O(66, 64+y, 22, 14, "#ffd9a0"); O(84, 42+y, 18, 14, "#e2601f"); O(78, 30+y, 8, 8, "#e2601f"); O(93, 30+y, 8, 8, "#e2601f")
            if (dormido) { L([[73, 30+y], [82, 31+y]], 2, "#3a1404"); L([[89, 31+y], [98, 30+y]], 2, "#3a1404") } else { O(79, 29+y, 5, 5, "#fff3cf"); O(94, 29+y, 5, 5, "#fff3cf"); L([[77, 29+y], [82, 29+y]], 2, "#1a0a04"); L([[92, 29+y], [97, 29+y]], 2, "#1a0a04") }
            L([[74, 47+y], [86, 51+y], [100, 45+y]], 2.5, "#7a2604"); P([[38, 48+y], [58, 38+y], [70, 50+y], [60, 70+y], [40, 66+y]], "#1d3557"); L([[41, 50+y], [58, 41+y]], 2, "#f7ecd2")
        } else {
            const y = dormido ? 2 : -1.5*Math.abs(sin(2*f)), luz = dormido ? "#455" : acento
            for (const x of [44, 76]) { O(x, 74, 12, 12, "#2b313d"); O(x, 74, 5, 5, luz); for (let i = 0; i < 3; i++) { const a = f*1.2+i*2.09; L([[x+5*cos(a), 74+5*sin(a)], [x+10*cos(a), 74+10*sin(a)]], 2, "#8b93a3") } }
            g.fillStyle = "#e8ebf2"; g.beginPath(); g.roundedRect(32, 40+y, 58, 28, 10, 10); g.fill(); g.fillStyle = "#c2c8d4"; g.fillRect(36, 60+y, 50, 4)
            g.fillStyle = "#e8ebf2"; g.beginPath(); g.roundedRect(48, 14+y, 46, 28, 10, 10); g.fill(); g.fillStyle = "#12141a"; g.beginPath(); g.roundedRect(60, 19+y, 31, 17, 6, 6); g.fill()
            if (dormido) { L([[67, 28+y], [73, 28+y]], 2, luz); L([[79, 28+y], [85, 28+y]], 2, luz) } else { const b = (f % 14) < .5; O(70, 27.5+y, 3.4, b ? .6 : 4, luz); O(82, 27.5+y, 3.4, b ? .6 : 4, luz) }
            L([[58, 14+y], [54-3*sin(f), 4+y]], 2.5, "#8b93a3"); O(54-3*sin(f), 4+y, 3.5, 3.5, luz); L([[36, 50+y], [26+4*sin(f), 56+y]], 5, "#c2c8d4")
        }
    }
}
