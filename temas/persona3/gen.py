#!/usr/bin/env python3
"""Genera e instala el tema Persona 3: el de Persona 5 pasado a azul de medianoche, agua y luna.

Toma `persona5/gen.py` y le cambia colores, nombres y letra; luego rehace lo que en P3 es distinto
(botones de ventana con luna y reloj, Konsole y pantalla de arranque de la Hora Oscura).
"""
import os, re
AQUI = os.path.dirname(os.path.abspath(__file__))
# rojo -> azul eléctrico, negro -> azul de medianoche, blanco -> blanco frío, dorado -> luz de luna
COL = {
    '#e60012': '#1e9bff', '#0b0b0b': '#06102a', '#f6f4ef': '#eaf6ff', '#ffcf3f': '#fff0a0',
    '#101010': '#0a1634', '#191919': '#0f1f45', '#151515': '#0c1a3c', '#1d1d1d': '#13265a', '#2a2a2a': '#1a3170',
    '#0d0d0d': '#081230', '#1a1a1a': '#0e1c40', '#b3000f': '#0b6fd6', '#ffd0d4': '#cfeaff', '#ff4a58': '#5cc8ff',
    '#ff5a66': '#6fd0ff', '#ff1f3d': '#40b8ff', '#c98a8f': '#8fb6d9', '#9a9590': '#8aa0c4', '#8f000c': '#0a4fa8',
    '#5a5652': '#3d5688', '#3a3a3a': '#22345e', '#777777': '#6d7fa6', '#777': '#6d7fa6', '#444444': '#2c3d66',
    '#4a4744': '#2e4170', '#d8d2c6': '#c9dcf2', '#f0ece2': '#e4f0fb', '#b9b4ab': '#a9c0dd', '#ff8a9a': '#9ad9ff',
    '#ff4a6a': '#4fb4ff', '#ffe08a': '#fff4b8', '#c9303c': '#2f7fd6', '#7bd88f': '#7be0c0',
}
src = open(os.path.join(AQUI, '../persona5/gen.py')).read()
src = re.sub(r"'(#[0-9a-fA-F]{3,6})'", lambda m: "'" + COL.get(m[1].lower(), m[1]) + "'", src)
src = re.sub(r'"(#[0-9a-fA-F]{3,6})"', lambda m: '"' + COL.get(m[1].lower(), m[1]) + '"', src)
src = src.replace('246,244,239,255', '234,246,255,255').replace('140,135,130,255', '109,127,166,255')
src = src.replace('Persona5', 'Persona3').replace('Persona 5', 'Persona 3').replace('"Anton"', '"Barlow Condensed"')
src = src.replace("print('tema ok')", '')
src = src.replace("__file__", repr(os.path.join(AQUI, '../persona5/gen.py')))  # para que encuentre `comun`
g = {'__name__': '__p3__'}
exec(compile(src, 'persona3/gen.py', 'exec'), g)
w, button, A, S, rgb, sec = g['w'], g['button'], g['A'], g['S'], g['rgb'], g['sec']
CYA, NAV, WHT, MOON = '#1e9bff', '#06102a', '#eaf6ff', '#fff0a0'

# ---------------------------------------------------------------- botones: luna creciente y reloj
moon = lambda f, r=7.4: f'<path fill-rule="evenodd" fill="{f}" d="M12,{12-r} a{r},{r} 0 1,0 0.01,0 Z M15.2,{12-r-0.6} a{r*0.86},{r*0.86} 0 1,1 -0.01,0 Z"/>'
button('maximize', lambda f: moon(f))
button('restore', lambda f: moon(f, 5.6))
button('keepabove', lambda f: f'<circle cx="12" cy="12" r="6.4" fill="none" stroke="{f}" stroke-width="1.8"/><path d="M12,8 L12,12 L15,13.6" fill="none" stroke="{f}" stroke-width="1.8" stroke-linecap="round"/>')

# ---------------------------------------------------------------- Konsole: noche y la Hora Oscura (verde)
pal = ['#06102a', '#ff5470', '#3dffa2', '#fff0a0', '#1e9bff', '#9a7cff', '#5ce1ff', '#dbeaff']
inten = ['#2e4170', '#ff8aa0', '#8affc6', '#fff7c8', '#6fc2ff', '#c2adff', '#9cefff', '#ffffff']
k = sec('Background', NAV) + sec('BackgroundIntense', '#0c1a3c') + sec('Foreground', WHT) + sec('ForegroundIntense', '#ffffff')
for i in range(8):
    k += sec(f'Color{i}', pal[i]) + sec(f'Color{i}Intense', inten[i])
w(S + '/konsole/Persona3.colorscheme', k + '[General]\nDescription=Persona 3\nOpacity=0.9\nBlur=true\n')

# ---------------------------------------------------------------- arranque: luna llena sobre el agua
w(S + '/plasma/look-and-feel/Persona3/contents/splash/Splash.qml', '''import QtQuick
Rectangle {
    id: root
    property int stage
    gradient: Gradient { GradientStop { position: 0; color: "#020818" } GradientStop { position: 0.62; color: "#0a2a6b" } GradientStop { position: 1; color: "#04102c" } }
    // luna con halo verdoso de la Hora Oscura
    Rectangle { id: luna; width: root.height*0.34; height: width; radius: width/2; x: root.width*0.62; y: root.height*0.12; color: "#fff3b8"
        Rectangle { anchors.centerIn: parent; width: parent.width*1.5; height: width; radius: width/2; color: "#2a3dffa2"; z: -1 } }
    // reflejo en el agua
    Repeater { model: 7
        Rectangle { required property int index; x: luna.x + luna.width/2 - width/2; y: root.height*0.66 + index*root.height*0.035; width: luna.width*(0.9 - index*0.1); height: root.height*0.008; radius: height/2; color: "#fff3b8"; opacity: 0.55 - index*0.07 } }
    Rectangle { y: root.height*0.64; width: root.width; height: 2; color: "#5ce1ff"; opacity: 0.6 }
    Text { x: root.width*0.08; y: root.height*0.62 - height; text: "MEMENTO MORI"; color: "#eaf6ff"; font.family: "Barlow Condensed"; font.italic: true; font.bold: true; font.pixelSize: root.height*0.11 }
    Rectangle { x: root.width*0.08; y: root.height*0.7; width: root.width*0.34; height: 6; color: "#14306e"
        Rectangle { height: parent.height; color: "#1e9bff"; width: parent.width*Math.min(1, root.stage/6); Behavior on width { NumberAnimation { duration: 300 } } } }
}
''')
print('tema Persona 3 ok')
