#!/usr/bin/env python3
"""Crea nar.waywallen, nar.launchers, nar.reloj y nar.juegos a partir de sus gemelos de Persona 5."""
import os, re, json, shutil
os.chdir(os.path.dirname(os.path.abspath(__file__)))
COL={'#f6f4ef':'#f7ecd2','#e60012':'#e06000','#0b0b0b':'#241a12','#1d1d1d':'#4a2c1a','#8f000c':'#8a3a00','#ff4a58':'#ff9a3c','#9a9590':'#a08a66','#77736e':'#9c8560',
 '#3a3a3a':'#7a4a2a','#101010':'#efe0bd','#e6161616':'#4a2c1a','#4a4744':'#6b3a1e','#151515':'#33241a','#d80b0b0b':'#e0241a12','#cc0b0b0b':'#d0241a12','#777':'#a08a66','#1f5fd0':'#1d3557'}
def base(p):
    t=open(f'p5.{p}/contents/ui/main.qml').read()
    t=re.sub(r'"(#[0-9a-f]+)"',lambda m:'"'+COL.get(m[1],m[1])+'"',t)
    t=re.sub(r'font\.pixelSize: ([^;}\n]+?)(?= *[;}\n])',r'font.pixelSize: 0.72*(\1)',t)
    return t.replace('"Anton"','"Shojumaru"').replace('"Bebas Neue"','"Reggae One"')
def sub(t,a,b):
    assert a in t,a
    return t.replace(a,b)
def cut(t,a,b,new):
    i=t.index(a); j=t.index(b,i); return t[:i]+new+t[j:]
def seal(k,bg='#e06000'): return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 96 96" width="96" height="96"><circle cx="48" cy="48" r="45" fill="#241a12"/><circle cx="48" cy="48" r="41" fill="#f7ecd2"/><circle cx="48" cy="48" r="37" fill="{bg}"/><text x="48" y="67" font-family="Yuji Boku" font-size="54" text-anchor="middle" fill="#f7ecd2">{k}</text></svg>'
def put(p,name,desc,cat,t,icon=None):
    d=f'nar.{p}/contents/ui/'; os.makedirs(d,exist_ok=True); open(d+'main.qml','w').write(t)
    if icon: open(d+'icono.svg','w').write(icon)
    json.dump({"KPackageStructure":"Plasma/Applet","KPlugin":{"Id":"nar."+p,"Name":name,"Description":desc,"Icon":"applications-games","Category":cat,"Version":"1.0","License":"GPL-3.0","Authors":[{"Name":"fernandoj"}]},"X-Plasma-API-Minimum-Version":"6.0"},open(f'nar.{p}/metadata.json','w'),ensure_ascii=False)
# --- fondos
t=base('waywallen'); t=sub(t,'"FONDOS"','"GENJUTSU"'); t=sub(t,'"Persona 5"','"Naruto"'); t=sub(t,'"@persona5"','"@naruto"'); t=sub(t,'Workshop P5','Workshop Naruto'); t=sub(t,"'persona 5'","'naruto'"); t=t.replace('color: "#ffcf3f"','color: "#8a3a00"')
put('waywallen','Naruto Fondos','Genjutsu: cambia los fondos de Waywallen','Utilities',t,seal('幻','#6a2c91'))
# --- lanzadores
t=base('launchers'); t=sub(t,'"EQUIPO"','"INVOCACIÓN"'); put('launchers','Naruto Lanzadores','Invoca Steam, Heroic, Epic y compañía','Application Launchers',t,seal('召','#1d3557'))
# --- juegos
t=base('juegos'); t=sub(t,'ELIGE TU JUEGO','LIBRO DE MISIONES'); t=sub(t,'size: 72*scr.u; text','size: 64*scr.u; text')
t=sub(t,'rotation: 3; transform','rotation: 0; transform')
t=cut(t,'                Canvas {\n                    anchors.fill: parent\n','                Ransom {','''                Rectangle { anchors.fill: parent; gradient: Gradient { GradientStop { position: 0; color: "#401d3557" } GradientStop { position: 1; color: "#80e06000" } } }
                Espiral { x: -260*scr.u; y: 420*scr.u; width: 900*scr.u; height: width; color: "#30ff8a1f"; RotationAnimator on rotation { running: win.visible; from: 0; to: 360; duration: 60000; loops: Animation.Infinite } }
                Pergamino { x: 440*scr.u; y: 150*scr.u; width: parent.width-480*scr.u; height: parent.height-220*scr.u; varilla: 34*scr.u; abierto: Math.max(0.02, 1-scr.slide); MouseArea { anchors.fill: parent } }
''')
t=sub(t,'rotation: 2; color','rotation: 0; color'); t=sub(t,'rotation: index % 2 ? -2 : -4','rotation: 0'); t=sub(t,'? 46 : 40','? 48 : 40')
t=re.sub(r'leftMargin: 500\*scr\.u; rightMargin: 60\*scr\.u; topMargin: 220\*scr\.u; bottomMargin: 84\*scr\.u','leftMargin: 500*scr.u; rightMargin: 90*scr.u; topMargin: 200*scr.u; bottomMargin: 110*scr.u',t)
t=sub(t,'font.pixelSize: 0.72*(40*scr.u) }\n                Item','font.pixelSize: 0.72*(40*scr.u); color: "#241a12" }\n                Item')
t=sub(t,'bottomMargin: 18*scr.u } width','bottomMargin: 10*scr.u } width')
put('juegos','Naruto Juegos','Tus juegos como misiones, por tienda','Application Launchers',t,seal('遊','#c8202f'))
# --- reloj
t=base('reloj')
t=cut(t,'    compactRepresentation: MouseArea','    fullRepresentation','''    readonly property string horaNinja: "子丑寅卯辰巳午未申酉戌亥"[Math.floor(((now.getHours()+1)%24)/2)]
    compactRepresentation: MouseArea {
        id: cr
        hoverEnabled: true
        Layout.minimumWidth: fila.width+16; Layout.preferredWidth: fila.width+16
        onClicked: root.expanded = !root.expanded
        Row {
            id: fila
            anchors.centerIn: parent; spacing: 10
            Rectangle { width: cr.height*0.86; height: width; radius: width/2; anchors.verticalCenter: parent.verticalCenter; color: cr.containsMouse ? "#e06000" : "#c8202f"; border.color: "#241a12"; border.width: 2
                T { anchors.centerIn: parent; text: root.horaNinja; font.family: "Yuji Boku"; font.pixelSize: parent.height*0.66 } }
            T { anchors.verticalCenter: parent.verticalCenter; text: Qt.formatTime(root.now, "h:mm:ss AP"); font.pixelSize: cr.height*0.46; color: "#241a12" }
            T { anchors.verticalCenter: parent.verticalCenter; text: root.dias[root.now.getDay()]+" "+root.now.getDate()+"/"+(root.now.getMonth()+1); font.pixelSize: cr.height*0.36; color: "#8a3a00" }
        }
    }

''')
t=cut(t,'        Canvas { // fondo rojo','        T { id: num','''        Rectangle { width: parent.width; height: 178; color: "#1d3557"; clip: true
            Espiral { x: 380; y: -70; width: 320; height: 320; color: "#2a4a75" }
            Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 6; color: "#e06000" } }
''')
t=sub(t,'x: 22; y: -30; rotation: -6','x: 22; y: 14; rotation: 0'); t=t.replace('y: 30; rotation: -5;','y: 34; rotation: 0;').replace('y: 92; rotation: -5;','y: 104; rotation: 0;').replace('y: 24; spacing: 4; rotation: -5','y: 24; spacing: 4')
t=sub(t,'x: num.x+num.width+46;','x: num.x+num.width+20;'); t=sub(t,'font.pixelSize: 0.72*(30); color: "#241a12"','font.pixelSize: 0.72*(30); color: "#ff9a3c"')
t=sub(t,'height: 64; rotation: -1.2','height: 64')
t=sub(t,'for (let i = 0; i < 10; i++) { const a = -Math.PI/2+i*Math.PI/5, q = i%2 ? r*.55 : r;','for (let i = 0; i < 8; i++) { const a = -Math.PI/2+i*Math.PI/4, q = i%2 ? r*.42 : r;')
t=sub(t,'st(s*.86, "#e06000")','st(s*.88, "#e06000")')
put('reloj','Naruto Reloj','Hora ninja y calendario','Date and Time',t)
