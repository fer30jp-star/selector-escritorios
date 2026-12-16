#!/usr/bin/env python3
"""Deriva de los widgets de Persona 5 los de Naruto (nar.*) y los sobrios (esc.*), para que todos los escritorios tengan lo mismo."""
import os, re, json, shutil
os.chdir(os.path.dirname(os.path.abspath(__file__)))
COL={'#f6f4ef':'#f7ecd2','#e60012':'#e06000','#0b0b0b':'#241a12','#1d1d1d':'#4a2c1a','#8f000c':'#8a3a00','#ff4a58':'#ff9a3c','#9a9590':'#a08a66','#77736e':'#9c8560',
 '#3a3a3a':'#7a4a2a','#101010':'#efe0bd','#e6161616':'#4a2c1a','#4a4744':'#6b3a1e','#151515':'#33241a','#d80b0b0b':'#e0241a12','#cc0b0b0b':'#d0241a12','#777':'#a08a66','#1f5fd0':'#1d3557'}
def base(p,f='main',col=None,k=.72,fonts=('Shojumaru','Reggae One')):
    col=col or COL; t=open(f'p5.{p}/contents/ui/{f}.qml').read()
    t=re.sub(r'"(#[0-9a-f]+)"',lambda m:'"'+col.get(m[1],m[1])+'"',t)
    t=re.sub(r'font\.pixelSize: ([^;}\n]+?)(?= *[;}\n])',rf'font.pixelSize: {k}*(\1)',t)
    return t.replace('"Anton"',f'"{fonts[0]}"').replace('"Bebas Neue"',f'"{fonts[1]}"')
def sub(t,a,b):
    assert a in t,a
    return t.replace(a,b)
def cut(t,a,b,new):
    i=t.index(a); j=t.index(b,i); return t[:i]+new+t[j:]
def seal(k,bg='#e06000'): return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 96 96" width="96" height="96"><circle cx="48" cy="48" r="45" fill="#241a12"/><circle cx="48" cy="48" r="41" fill="#f7ecd2"/><circle cx="48" cy="48" r="37" fill="{bg}"/><text x="48" y="67" font-family="Yuji Boku" font-size="54" text-anchor="middle" fill="#f7ecd2">{k}</text></svg>'
def put(p,name,desc,cat,t,icon=None,pre='nar'):
    d=f'{pre}.{p}/contents/ui/'; os.makedirs(d,exist_ok=True); open(d+'main.qml','w').write(t)
    if icon: open(d+'icono.svg','w').write(icon)
    m={"KPackageStructure":"Plasma/Applet","KPlugin":{"Id":pre+"."+p,"Name":name,"Description":desc,"Icon":"applications-games","Category":cat,"Version":"1.0","License":"GPL-3.0","Authors":[{"Name":"Selector de escritorios"}]},"X-Plasma-API-Minimum-Version":"6.0"}
    if p=='menu': m["X-Plasma-Provides"]=["org.kde.plasma.launchermenu"]  # para que lo abra Alt+F1
    json.dump(m,open(f'{pre}.{p}/metadata.json','w'),ensure_ascii=False)
def pantalla(t,pre):
    os.makedirs(f'{pre}.juegos/contents/ui',exist_ok=True); open(f'{pre}.juegos/contents/ui/JuegosPantalla.qml','w').write(t)
# --- fondos
t=base('waywallen'); t=sub(t,'"FONDOS"','"GENJUTSU"'); t=sub(t,'"Persona 5"','"Naruto"'); t=sub(t,'"@persona5"','"@naruto"'); t=sub(t,'Workshop P5','Workshop Naruto'); t=sub(t,"'persona 5'","'naruto'"); t=t.replace('color: "#ffcf3f"','color: "#8a3a00"')
put('waywallen','Naruto Fondos','Genjutsu: cambia los fondos de Waywallen','Utilities',t,seal('幻','#6a2c91'))
# --- lanzadores
t=base('launchers'); t=sub(t,'"EQUIPO"','"INVOCACIÓN"'); put('launchers','Naruto Lanzadores','Invoca Steam, Heroic, Epic y compañía','Application Launchers',t,seal('召','#1d3557'))
# --- juegos
t=base('juegos','JuegosPantalla'); t=sub(t,'ELIGE TU JUEGO','LIBRO DE MISIONES'); t=sub(t,'size: 72*scr.u; text','size: 64*scr.u; text')
t=sub(t,'rotation: 3; transform','rotation: 0; transform')
t=cut(t,'        Canvas {\n            anchors.fill: parent\n','        Ransom {','''                Rectangle { anchors.fill: parent; gradient: Gradient { GradientStop { position: 0; color: "#401d3557" } GradientStop { position: 1; color: "#80e06000" } } }
                Espiral { x: -260*scr.u; y: 420*scr.u; width: 900*scr.u; height: width; color: "#30ff8a1f"; RotationAnimator on rotation { running: win.visible; from: 0; to: 360; duration: 60000; loops: Animation.Infinite } }
                Pergamino { x: 440*scr.u; y: 150*scr.u; width: parent.width-480*scr.u; height: parent.height-220*scr.u; varilla: 34*scr.u; abierto: Math.max(0.02, 1-scr.slide); MouseArea { anchors.fill: parent } }
''')
t=sub(t,'rotation: 2; color','rotation: 0; color'); t=sub(t,'rotation: index % 2 ? -2 : -4','rotation: 0'); t=sub(t,'? 46 : 40','? 48 : 40')
t=re.sub(r'leftMargin: 500\*scr\.u; rightMargin: 60\*scr\.u; topMargin: 220\*scr\.u; bottomMargin: 84\*scr\.u','leftMargin: 500*scr.u; rightMargin: 90*scr.u; topMargin: 200*scr.u; bottomMargin: 110*scr.u',t)
t=sub(t,'font.pixelSize: 0.72*(40*scr.u) }\n        Item','font.pixelSize: 0.72*(40*scr.u); color: "#241a12" }\n        Item')
t=sub(t,'bottomMargin: 18*scr.u } width','bottomMargin: 10*scr.u } width')
pantalla(t,'nar')
put('juegos','Naruto Juegos','Tus juegos como misiones, por tienda','Application Launchers',base('juegos'),seal('遊','#c8202f'))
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

# ================================================================ versión sobria, para «original» y escritorios sin tema
GRIS={'#f6f4ef':'#f2f4f8','#e60012':'#3f8cff','#0b0b0b':'#12141a','#1d1d1d':'#262b36','#8f000c':'#1f4f99','#ff4a58':'#7fb2ff','#9a9590':'#8b93a3','#ffcf3f':'#9cc4ff',
 '#4a4744':'#3a4150','#151515':'#1a1d25','#d80b0b0b':'#d812141a','#cc0b0b0b':'#cc12141a','#777':'#556','#9a080808':'#a00d0f14'}
F=('Noto Sans','Noto Sans')
neu=lambda p,f='main':base(p,f,GRIS,.66,F).replace('rotation: -2','rotation: 0')
svg=lambda x:f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 48" width="96" height="96"><g fill="none" stroke="#f2f4f8" stroke-width="3" stroke-linecap="round" stroke-linejoin="round">{x}</g></svg>'
t=neu('waywallen')
for a,b in (('"FONDOS"','"Fondos"'),('"Persona 5"','"Favoritos"'),('"@persona5"','""'),('Workshop P5','Workshop'),(" --search 'persona 5'",'')): t=sub(t,a,b)
t=sub(t,'Btn { label: "★ "+root.temaNombre;','Btn { visible: root.temaClave !== ""; label: "★ "+root.temaNombre;')
put('waywallen','Fondos','Cambia los fondos de Waywallen','Utilities',t,svg('<rect x="6" y="9" width="36" height="30" rx="4"/><path d="M6 33l10-11 8 8 6-6 12 11"/><circle cx="32" cy="18" r="3"/>'),'esc')
t=sub(neu('launchers'),'"EQUIPO"','"Lanzadores"')
put('launchers','Lanzadores','Steam, Heroic, Epic y compañía','Application Launchers',t,svg('<rect x="7" y="7" width="14" height="14" rx="3"/><rect x="27" y="7" width="14" height="14" rx="3"/><rect x="7" y="27" width="14" height="14" rx="3"/><rect x="27" y="27" width="14" height="14" rx="3"/>'),'esc')
t=neu('juegos','JuegosPantalla'); t=sub(t,'ELIGE TU JUEGO','Juegos'); t=sub(t,'rotation: 3; transform','rotation: 0; transform'); t=sub(t,'rotation: 2; color','rotation: 0; color')
t=sub(t,'rotation: index % 2 ? -2 : -4','rotation: 0'); t=sub(t,'rotation: g.cur ? -2.5 : 0','rotation: 0')
t=cut(t,'        Canvas {\n            anchors.fill: parent\n','        Ransom {','')
pantalla(t,'esc'); put('juegos','Juegos','Todos tus juegos, por tienda','Application Launchers',neu('juegos'),svg('<path d="M14 14h20c7 0 10 20 5 21-4 1-6-6-9-6H18c-3 0-5 7-9 6-5-1-2-21 5-21z"/><path d="M16 19v6M13 22h6M31 20v.1M34 24v.1"/>'),'esc')

# ================================================================ Caelestia: los colores salen de Pal, así sirven para claro y oscuro
PAL={'#f6f4ef':'Pal.texto','#e60012':'Pal.cont','#0b0b0b':'Pal.tarjeta2','#1d1d1d':'Pal.tarjeta','#8f000c':'Pal.cont','#ff4a58':'Pal.primario','#9a9590':'Pal.suave','#777':'Pal.trazo','#ffcf3f':'Pal.ambar',
 '#4a4744':'Pal.trazo','#151515':'Pal.tarjeta2','#d80b0b0b':'Qt.alpha(Pal.fondo, 0.88)','#cc0b0b0b':'Qt.alpha(Pal.fondo, 0.85)','#9a080808':'Qt.alpha(Pal.fondo, 0.55)'}
def cris(p,f='main'):
    t=open(f'p5.{p}/contents/ui/{f}.qml').read()
    t=re.sub(r'"(#[0-9a-f]+)"',lambda m:PAL.get(m[1],m[0]),t)
    t=re.sub(r'font\.pixelSize: ([^;}\n]+?)(?= *[;}\n])',r'font.pixelSize: 0.64*(\1)',t)
    t=t.replace('"Anton"','Pal.letra').replace('"Bebas Neue"','Pal.letra').replace('.toUpperCase()','')
    return re.sub(r'rotation: -?[\d.]+(?=[ ;\n])','rotation: 0',re.sub(r'rotation: [\w.]+(?: % 2)? \? -?[\d.]+ : -?[\d.]+','rotation: 0',t))
# el icono de la barra pasa a ser un botón redondo del color del texto
def icono(t): return re.sub(r'        Image \{ anchors\.fill: parent;[^\n]*source: "icono\.svg"[^\n]*\n','        Boton { anchors.fill: parent; icono: Qt.resolvedUrl("icono.svg"); sobre: parent.containsMouse }\n',t,count=1)
t=icono(cris('waywallen'))
for a,b in (('"FONDOS"','"Fondos"'),('AL AZAR','Al azar'),('"Persona 5"','"Cristal"'),('"@persona5"','"@caelestia"'),('Workshop P5','Workshop'),("'persona 5'","'crystal'")): t=sub(t,a,b)
put('waywallen','Fondos (Caelestia)','Cambia los fondos de Waywallen','Utilities',t,svg('<rect x="6" y="9" width="36" height="30" rx="6"/><path d="M6 33l10-11 8 8 6-6 12 11"/><circle cx="32" cy="18" r="3"/>'),'cae')
t=sub(icono(cris('launchers')),'"EQUIPO"','"Lanzadores"')
put('launchers','Lanzadores (Caelestia)','Steam, Heroic, Epic y compañía','Application Launchers',t,svg('<rect x="7" y="7" width="14" height="14" rx="5"/><rect x="27" y="7" width="14" height="14" rx="5"/><rect x="7" y="27" width="14" height="14" rx="5"/><rect x="27" y="27" width="14" height="14" rx="5"/>'),'cae')
t=cris('juegos','JuegosPantalla'); t=cut(t,'        Canvas {\n            anchors.fill: parent\n','        Ransom {','')
for a,b in (('ELIGE TU JUEGO','Juegos'),('ESCRIBE PARA BUSCAR','Escribe para buscar'),('NO HAY NINGUNO CON ESE NOMBRE','Nada con ese nombre'),('ÁBRELO PARA VER SUS JUEGOS','Ábrelo para ver sus juegos'),('NADA POR AQUÍ','Nada por aquí'),('"ABRIR "','"Abrir "')): t=sub(t,a,b)
t=sub(t,'(cur ? 34 : (index % 3)*10)','(cur ? 20 : 0)')
t=re.sub(r' *Rectangle \{ visible: g\.cur;[^\n]*\n','',t)
t=sub(t,'Rectangle { anchors.fill: parent; color: g.cur ? Pal.texto : Pal.trazo;','Rectangle { anchors.fill: parent; radius: 20*scr.u; color: g.cur ? Pal.primario : Pal.trazo;')
t=sub(t,'color: Pal.tarjeta2; clip: true','radius: 18*scr.u; color: Pal.tarjeta2')
t=sub(t,'Image { anchors.fill: parent; asynchronous: true; smooth: true;','Kirigami.ShadowedImage { anchors.fill: parent; radius: 18*scr.u; color: "transparent"; asynchronous: true;')
t=sub(t,'height: 42*scr.u; color: g.cur','height: 42*scr.u; bottomLeftRadius: 18*scr.u; bottomRightRadius: 18*scr.u; color: g.cur')
t=sub(t,'x: -6*scr.u; y: 6*scr.u; width: st','x: 8*scr.u; y: 8*scr.u; width: st')
t2=icono(cris('juegos')); t2=sub(t2,'Layout.minimumWidth: height; Layout.preferredWidth: height','readonly property bool vert: Plasmoid.formFactor === 3\n        Layout.minimumWidth: vert ? 0 : height; Layout.preferredWidth: vert ? -1 : height; Layout.minimumHeight: vert ? width : 0; Layout.preferredHeight: vert ? width : -1')
pantalla(t,'cae'); put('juegos','Juegos (Caelestia)','Todos tus juegos, por tienda','Application Launchers',t2,svg('<path d="M14 14h20c7 0 10 20 5 21-4 1-6-6-9-6H18c-3 0-5 7-9 6-5-1-2-21 5-21z"/><path d="M16 19v6M13 22h6M31 20v.1M34 24v.1"/>'),'cae')

# ================================================================ Persona 3: el mismo diseño en azul de medianoche, cian y luz de luna
P3={'#f6f4ef':'#eaf6ff','#e60012':'#1e9bff','#0b0b0b':'#06102a','#1d1d1d':'#13265a','#8f000c':'#0a4fa8','#ff4a58':'#5cc8ff','#9a9590':'#8aa0c4','#77736e':'#6d7fa6',
 '#3a3a3a':'#22345e','#101010':'#0a1634','#e6161616':'#e60c1a3c','#4a4744':'#2e4170','#151515':'#0c1a3c','#d80b0b0b':'#d806102a','#cc0b0b0b':'#cc06102a','#777':'#6d7fa6',
 '#ffcf3f':'#fff0a0','#ff1f3d':'#40b8ff','#ff2a3a':'#3db8ff','#2a2a2a':'#1a3170','#9a080808':'#9a040c22','#e2601f':'#2f8fe0','#c04f00':'#1f6fc0','#b8400f':'#1a5fb0','#ff7a00':'#5ce1ff','#e06000':'#1e9bff'}
F3=('Barlow Condensed','Barlow Semi Condensed')
def p3(p,f='main'):
    t=base(p,f,P3,.95,F3).replace('rgba(230,0,18,','rgba(30,155,255,')
    return t
def icono3(p): return re.sub(r'"(#[0-9a-fA-F]{3,6})"',lambda m:'"'+P3.get(m[1].lower(),m[1])+'"',open(f'p5.{p}/contents/ui/icono.svg').read())
t=p3('waywallen')
for a,b in (('"Persona 5"','"Persona 3"'),('"@persona5"','"@persona3"'),('Workshop P5','Workshop P3'),("'persona 5'","'persona 3'")): t=sub(t,a,b)
put('waywallen','Persona 3 Fondos','Cambia los fondos de Waywallen','Utilities',t,icono3('waywallen'),'p3')
put('launchers','Persona 3 Lanzadores','Steam, Heroic, Epic y compañía','Application Launchers',p3('launchers'),icono3('launchers'),'p3')
t=p3('juegos','JuegosPantalla')
# en vez de puntos rojos de cómic, burbujas que suben
t=sub(t,'c.fillStyle = "rgba(30,155,255,.35)"','c.strokeStyle = "rgba(92,225,255,.35)"; c.lineWidth = 2*scr.u')
t=re.sub(r'for \(let j = 0; j < 30; j\+\+\)[^\n]*\n',r'for (let i = 0; i < 46; i++) { const x = ((i*397)%1000)/1000*w, y = h*(.25+((i*613)%1000)/1000*.75), r = (4+(i*7)%22)*scr.u; c.beginPath(); c.arc(x, y, r, 0, 6.3); c.stroke() }\n',t,count=1)
pantalla(t,'p3'); put('juegos','Persona 3 Juegos','Todos tus juegos, por tienda','Application Launchers',p3('juegos'),icono3('juegos'),'p3')
put('reloj','Persona 3 Reloj','Hora, fecha y calendario','Date and Time',p3('reloj'),None,'p3')
put('calendario','Persona 3 Calendario','Fecha, hora y tus plazos','Date and Time',p3('calendario'),None,'p3')
t=p3('menu'); t=sub(t,'text: "PHANTOM"','text: "MEMENTO MORI"')
# la luna en vez de las estrellas
t=re.sub(r' *for \(const \[x, y, r, k\] of \[\[\.47[^\n]*\n','''                        c.fillStyle = "#fff0a0"; c.beginPath(); c.arc(.47*w, .16*h, 120*scr.u, 0, 6.3); c.fill()
                        c.fillStyle = "#06102a"; c.beginPath(); c.arc(.47*w+46*scr.u, .16*h-22*scr.u, 104*scr.u, 0, 6.3); c.fill()
                        c.strokeStyle = "rgba(92,225,255,.4)"; c.lineWidth = 2*scr.u
                        for (let i = 0; i < 28; i++) { c.beginPath(); c.arc(((i*397)%1000)/1000*w*.6, h*(.3+((i*613)%1000)/1000*.7), (5+(i*7)%20)*scr.u, 0, 6.3); c.stroke() }
''',t,count=1)
assert 'MEMENTO' in t and '#fff0a0' in t
put('menu','Persona 3 Menú','Menú a pantalla completa','Application Launchers',t,icono3('menu'),'p3')

# ================================================================ Marvel: el mismo diseño con los colores del héroe elegido, que salen de Pal
MAR={'#f6f4ef':'Pal.papel','#e60012':'Pal.color','#0b0b0b':'Pal.negro','#ffcf3f':'Pal.segundo','#8f000c':'Pal.hondo','#9a9590':'Pal.suave','#77736e':'Pal.suave','#777':'Pal.suave','#ff4a58':'Pal.claro',
 '#ff1f3d':'Pal.claro','#4a4744':'Pal.gris(0.3)','#3a3a3a':'Pal.gris(0.2)','#1d1d1d':'Pal.placa','#151515':'Pal.placa','#101010':'Pal.negro','#d80b0b0b':'Qt.alpha(Pal.negro, 0.85)','#cc0b0b0b':'Qt.alpha(Pal.negro, 0.8)',
 '#9a080808':'Qt.alpha(Pal.negro, 0.6)','#e6161616':'Qt.alpha(Pal.placa, 0.9)'}
def mar(p,f='main'):
    t=open(f'p5.{p}/contents/ui/{f}.qml').read()
    t=re.sub(r'"(#[0-9a-f]+)"',lambda m:MAR.get(m[1],m[0]),t)
    t=re.sub(r'"rgba\(230,0,18,([.\d]+)\)"',r'Pal.a(Pal.color, \1)',t)
    # los lienzos se vuelven a pintar al cambiar de héroe
    t=re.sub(r'^( *)(Canvas \{[^\n]*)$',r'\1\2\n\1    readonly property color _c: Pal.color; on_CChanged: requestPaint(); readonly property color _s: Pal.segundo; on_SChanged: requestPaint()',t,flags=re.M)
    return t.replace('"Anton"','"Bangers"')
# las chapas de la barra son las de Persona 5 con fondo del héroe
def chapa(p): return re.sub(r' *Image \{[^\n]*source: "icono\.svg"[^\n]*\n',lambda m:m[0].split('Image')[0]+'Icono { anchors.fill: parent; nombre: "%s"; sobre: parent.containsMouse }\n'%p,mar(p),count=1)
t=chapa('waywallen')
for a,b in (('"Persona 5"','"Marvel"'),('"@persona5"','"marvel-"'),('Workshop P5','Workshop'),("'persona 5'","'marvel'")): t=sub(t,a,b)
put('waywallen','Marvel Fondos','Cambia los fondos de Waywallen','Utilities',t,None,'mar')
put('launchers','Marvel Lanzadores','Steam, Heroic, Epic y compañía','Application Launchers',chapa('launchers'),None,'mar')
pantalla(mar('juegos','JuegosPantalla'),'mar'); put('juegos','Marvel Juegos','Todos tus juegos, por tienda','Application Launchers',chapa('juegos'),None,'mar')
put('reloj','Marvel Reloj','Hora, fecha y calendario','Date and Time',mar('reloj'),None,'mar')
put('calendario','Marvel Calendario','Fecha, hora y tus plazos','Date and Time',mar('calendario'),None,'mar')
t=mar('menu')
t=sub(t,'size: 74*scr.u; text: "PHANTOM"','size: Math.min(82, 1500/Math.max(1, text.length))*scr.u; text: (Pal.heroe.nombre || "Marvel").toUpperCase()')
t=re.sub(r' *Image \{[^\n]*source: "icono\.svg"[^\n]*\n','        Chapa { anchors.fill: parent; capas: Pal.heroe.emblema; scale: btn.containsMouse ? 1.15 : 1; rotation: btn.containsMouse ? -10 : 0; Behavior on scale { NumberAnimation { duration: 90 } } }\n',t,count=1)
t=sub(t,'["FONDOS",','["HÉROE AL AZAR", () => exec("\\"$HOME/.local/bin/temas\\" heroe azar")],\n                ["FONDOS",')
# una entrada más: la lista se aprieta un poco
t=sub(t,'[74,66,62,66,62,70,60,56,64][index]','[70,62,60,62,60,64,64,58,56,62][index]'); t=sub(t,'[90,150,110,170,120,180,130,100,160][index]','[90,150,110,170,120,180,130,160,100,160][index]')
t=sub(t,'(150+index*86)*scr.u','(146+index*(win.entries.length > 9 ? 78 : 86))*scr.u'); t=sub(t,'[-5,-2,-6,-3,-5,-2,-6,-3,-5][index]','[-5,-2,-6,-3,-5,-2,-4,-6,-3,-5][index]')
put('menu','Marvel Menú','Menú a pantalla completa','Application Launchers',t,None,'mar')
