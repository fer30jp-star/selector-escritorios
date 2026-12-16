#!/usr/bin/env python3
"""Genera los widgets de `base/` en todas las estéticas (p5, p3, nar, esc, cae, mar), cada uno con su página de ajustes."""
import os, re, json, html
os.chdir(os.path.dirname(os.path.abspath(__file__)))
B=lambda d,l:('Bool',d,l); I=lambda d,l,a,b:('Int',d,l,a,b); C=lambda d,l,*o:('String',d,l,o); X=lambda d,l:('Texto',d,l)  # X: texto libre
COLOR=C('','Color principal',('','El del tema'),('#e60012','Rojo'),('#ff7a00','Naranja'),('#ffcf3f','Amarillo'),('#3ddc84','Verde'),('#3f8cff','Azul'),('#b48cff','Morado'),('#ff6fb5','Rosa'),('#f2f4f8','Blanco'))
MARCO={'acento':COLOR,'marco':B(True,'Mostrar marco y título'),'opacidad':I(100,'Opacidad del fondo (%)',0,100)}
RITMO={'intervalo':I(1500,'Actualizar cada (ms)',500,10000)}
AC=re.findall(r'\["(\w+)", "([^"]+)"',open('comun/Acciones.qml').read())
W={ # id: nombre, descripción, icono, categoría, ajustes
 'corredor':('Mascota del CPU','Corre más rápido cuanto más trabaja tu equipo','cpu','System Information',{'personaje':C('auto','Personaje',('auto','El del tema'),('gato','Gato'),('ladron','Ladrón fantasma'),('ninja','Ninja'),('sapo','Sapo'),('robot','Robot')),'metrica':C('cpu','Reacciona a',('cpu','Procesador'),('gpu','Gráfica'),('ram','Memoria'),('vram','Memoria de vídeo')),'numero':B(True,'Mostrar el porcentaje'),'duerme':I(3,'Se duerme por debajo de (%)',0,50),'acento':COLOR,**RITMO}),
 'sistema':('Estado del equipo','Barras de CPU, GPU, memoria, temperatura y red','utilities-system-monitor','System Information',{'mascotas':B(True,'Mascotas que corren con la CPU y la gráfica'),'mascotaCpu':C('auto','Mascota de la CPU',('auto','El del tema'),('gato','Gato (Morgana)'),('ladron','Ladrón fantasma'),('ninja','Ninja'),('sapo','Sapo'),('robot','Robot')),'mascotaGpu':C('auto','Mascota de la gráfica',('auto','El del tema'),('gato','Gato (Morgana)'),('ladron','Ladrón fantasma'),('ninja','Ninja'),('sapo','Sapo'),('robot','Robot')),'verCpu':B(True,'Procesador'),'verGpu':B(True,'Gráfica'),'verRam':B(True,'Memoria'),'verVram':B(True,'Memoria de vídeo'),'verTemp':B(True,'Temperaturas'),'verRed':B(True,'Red'),**MARCO,**RITMO}),
 'radar':('Radar de rendimiento','Pentágono de atributos de tu equipo','office-chart-polar','System Information',{**MARCO,**RITMO}),
 'hud':('Panel tecnológico','Anillos y gráfica en vivo de CPU, GPU y memoria','speedometer','System Information',{'grafica':B(True,'Gráfica del último minuto'),**MARCO,**RITMO}),
 'musica':('Música','Carátula y controles de lo que suena','media-playback-start','Multimedia',{'vinilo':B(True,'Disco que gira'),**MARCO}),
 'temporizador':('Temporizador','Ratos de concentración y descanso','chronometer','Date and Time',{'minTrabajo':I(25,'Minutos de concentración',1,180),'minDescanso':I(5,'Minutos de descanso',1,60),'seguir':B(False,'Seguir solo con el siguiente'),**MARCO}),
 'plazo':('Cuenta atrás','Días que faltan para tu próxima fecha del calendario','view-calendar-upcoming','Date and Time',MARCO),
 'misiones':('Misiones','Tus pendientes con rango y experiencia','view-task','Utilities',MARCO),
 'acciones':('Acciones rápidas','Botones para bloquear, capturar, silenciar y más','system-run','Utilities',{'columnas':I(4,'Columnas',1,12),**{k:B(True,n) for k,n in AC},**MARCO}),
 'sonido':('Barra de sonido','Lo que suena, en vivo, y el volumen','audio-volume-high','Multimedia',{'estilo':C('auto','Forma',('auto','La del tema'),('barras','Barras'),('espejo','Espejo'),('onda','Onda'),('circulo','Círculo'),('puntos','Puntos (ecualizador)'),('volumen','Solo volumen')),'barras':I(32,'Número de barras',4,48),'fuerza':I(100,'Sensibilidad (%)',20,300),'degradado':B(True,'Dos colores'),'volumen':B(True,'Mostrar control de volumen (escritorio)'),'ancho':I(180,'Largo en la barra de tareas (px)',40,800),**MARCO}),
 'recientes':('Jugados recientemente','Tus últimos juegos, con pestañas para cambiar y jugar de un clic','applications-games','Fun and Games',{'cuantos':I(6,'Juegos en las pestañas',2,10),**MARCO}),
 'tiempo':('Tiempo','Temperatura, estado del cielo y los próximos 4 días (Open-Meteo)','weather-few-clouds','Environment and Weather',{'latitud':X('','Latitud (vacía: la de tu zona horaria)'),'longitud':X('','Longitud (vacía: la de tu zona horaria)'),'unidad':C('celsius','Unidad',('celsius','Grados Celsius'),('fahrenheit','Grados Fahrenheit')),**MARCO}),
 'notas':('Notas','Un cuaderno a mano en el escritorio','knotes','Utilities',{'letra':I(20,'Tamaño de letra',10,48),**MARCO,'texto':('Oculto','','')}),
 'lateral':('Barra lateral','Micrófono, música (Spotify primero), historial del portapapeles y los ajustes de la barra lateral','view-split-left-right','Utilities',{'verMicro':B(True,'Micrófono'),'verMusica':B(True,'Música'),'spotify':B(True,'Si Spotify está abierto, mostrar ese'),'verPortapapeles':B(True,'Historial del portapapeles'),'cuantosClip':I(5,'Entradas del portapapeles',3,30),'verAjustes':B(True,'Ajustes de la barra y del dibujo'),**MARCO}),
}
MENU={k:B(True,'Mostrar '+n) for k,n in (('juegos','Juegos'),('internet','Internet'),('archivos','Archivos'),('comandos','la página de comandos'),('fondos','Fondos'),('ajustes','Ajustes'))}|{k:B(True,'Comando: '+n) for k,n in AC if k in 'bloquear captura silencio noche ventanas terminal monitor personalizar'.split()}
PEST={ # id: título, dato que se ve con la pestaña dormida
 'corredor':('cfg.metrica.toUpperCase()','Math.round(carga) + "%"'),
 'sistema':('tm.txt.sistema','"CPU " + Math.round(dat.cpu) + "% · GPU " + Math.round(dat.gpu) + "%"'),
 'radar':('tm.txt.radar','"CPU " + Math.round(dat.cpu) + "% · RAM " + Math.round(dat.ram) + "%"'),
 'hud':('tm.txt.hud','"CPU " + Math.round(dat.cpu) + "% · GPU " + Math.round(dat.gpu) + "%"'),
 'musica':('tm.txt.musica','j && j.track ? (suena ? "" : "❚❚ ") + j.track : ""'),
 'temporizador':('descanso ? tm.txt.descanso : tm.txt.tiempo','corre || resta !== total ? Math.floor(resta/60) + ":" + String(resta%60).padStart(2, "0") : ""'),
 'plazo':('tm.txt.plazo','dias >= 0 ? dias + (dias === 1 ? " día" : " días") : ""'),
 'misiones':('tm.txt.misiones','lista.length ? String(lista.length) : ""'),
 'acciones':('tm.txt.acciones','""'),
 'sonido':('tm.txt.sonido','mudo ? "Silenciado" : Math.round(volumen*100) + "%"'),
 'recientes':('tm.txt.recientes','g ? g.name : ""'),
 'tiempo':('tm.txt.clima','d ? d.temp + "°" : ""'),
 'notas':('tm.txt.notas','(cfg.texto || "").split("\\n")[0]'),
 'lateral':('root.tx("Barra")','microMudo ? tx("Micro silenciado") : j && j.track ? j.track : ""'),
}
SIEMPRE=('corredor','sonido','lateral')   # se ven enteros también en la barra de tareas
TECLADO=('notas','misiones')
PESTANA={'pestana':B(True,'En el escritorio: pestaña que se despliega al pasar el ratón'),'escala':I(100,'Tamaño al desplegarse (%)',50,250)}
TEMAS={'p5':'Persona 5','p3':'Persona 3','nar':'Naruto','esc':'Sobrio','cae':'Caelestia','mar':'Marvel'}
CAB='''import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC
import org.kde.plasma.plasmoid
import org.kde.plasma.core as PlasmaCore
import org.kde.kirigami as Kirigami
import org.kde.plasma.private.mpris as Mpris

PlasmoidItem {
    id: root
    Plasmoid.backgroundHints: PlasmaCore.Types.NoBackground
    readonly property bool enBarra: Plasmoid.formFactor === PlasmaCore.Types.Horizontal || Plasmoid.formFactor === PlasmaCore.Types.Vertical
    preferredRepresentation: Plasmoid.formFactor === PlasmaCore.Types.Vertical && width >= 150 ? fullRepresentation : %s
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
    fullRepresentation: pestana ? pestanaC : anchoLateral && %s ? lateralC : completo
    Component { id: lateralC; Item {
        readonly property var it: cl.item
        readonly property real aw: it && it.Layout.preferredWidth > 0 ? it.Layout.preferredWidth : 300
        readonly property real ah: it && it.Layout.preferredHeight > 0 ? it.Layout.preferredHeight : 200
        Layout.fillWidth: true; Layout.minimumHeight: Math.round(width*ah/aw); Layout.preferredHeight: Layout.minimumHeight; Layout.maximumHeight: Layout.minimumHeight
        Loader { id: cl; anchors.fill: parent; sourceComponent: root.completo } } }
    Component { id: pestanaC; Pestana { titulo: %s; resumen: root.resumen; icono: Plasmoid.icon; acento: root.acento; contenido: root.completo; escala: cfg.escala/100; teclado: %s } }
    readonly property string resumen: %s
'''
def wr(p,t): os.makedirs(os.path.dirname(p),exist_ok=True); open(p,'w').write(t)
def ajustes(d,cfg):
    e=''.join(f'    <entry name="{k}" type="{"String" if c[0] in ("Oculto","Texto") else c[0]}"><default>{str(c[1]).lower() if c[0]=="Bool" else html.escape(str(c[1]))}</default></entry>\n' for k,c in cfg.items())
    wr(d+'config/main.xml',f'<?xml version="1.0" encoding="UTF-8"?>\n<kcfg xmlns="http://www.kde.org/standards/kcfg/1.0">\n  <kcfgfile name=""/>\n  <group name="General">\n{e}  </group>\n</kcfg>\n')
    wr(d+'config/config.qml','import org.kde.plasma.configuration\nConfigModel { ConfigCategory { name: "Ajustes"; icon: "configure"; source: "Ajustes.qml" } }\n')
    a=b=''
    for k,c in cfg.items():
        if c[0]=='Oculto': continue
        a+=f'    property alias cfg_{k}: c_{k}.'+{'Bool':'checked','Int':'value','String':'valor','Texto':'text'}[c[0]]+'\n'
        if c[0]=='Bool': b+=f'        QQC.CheckBox {{ id: c_{k}; text: "{c[2]}" }}\n'
        elif c[0]=='Texto': b+=f'        QQC.TextField {{ id: c_{k}; Kirigami.FormData.label: "{c[2]}:" }}\n'
        elif c[0]=='Int': b+=f'        QQC.SpinBox {{ id: c_{k}; from: {c[3]}; to: {c[4]}; stepSize: {100 if c[4]>999 else 5 if c[4]==100 else 1}; Kirigami.FormData.label: "{c[2]}:" }}\n'
        else:
            m=json.dumps([{'v':v,'t':t} for v,t in c[3]],ensure_ascii=False)
            b+=f'        QQC.ComboBox {{ id: c_{k}; property string valor; Kirigami.FormData.label: "{c[2]}:"; textRole: "t"; valueRole: "v"; model: {m}; onActivated: valor = currentValue; onValorChanged: currentIndex = Math.max(0, indexOfValue(valor)); Component.onCompleted: currentIndex = Math.max(0, indexOfValue(valor)) }}\n'
    wr(d+'ui/Ajustes.qml',f'import QtQuick\nimport QtQuick.Controls as QQC\nimport org.kde.kirigami as Kirigami\nimport org.kde.kcmutils as KCM\n\nKCM.SimpleKCM {{\n{a}    Kirigami.FormLayout {{\n{b}    }}\n}}\n')
ajustes('cae.apps/contents/',{'cuantas':I(8,'Apps en la barra',1,20)})
ajustes('cae.tablero/contents/',{'marco':B(True,'Marco de cristal alrededor de la pantalla'),'grosor':I(10,'Grosor del marco (px)',2,40),'radio':I(26,'Redondeo de las esquinas (px)',0,80),'arriba':B(True,'Bajar al llevar el ratón al borde de arriba')})
for p,tn in TEMAS.items():
    if p!='esc': ajustes(f'{p}.menu/contents/',MENU)
    for w,(n,desc,ic,cat,cfg) in W.items():
        if p=='nar' and w=='misiones': continue  # Naruto tiene la suya, en pergamino
        d=f'{p}.{w}/contents/'; q='fullRepresentation' if w in SIEMPRE else 'enBarra ? compactRepresentation : fullRepresentation'
        ti,re_=PEST[w]; cab=CAB%(q,'false' if w in SIEMPRE else 'true',ti,'true' if w in TECLADO else 'false',re_)
        if w in ('sonido','lateral'): cab=cab.replace('\n\nPlasmoidItem','\nimport org.kde.plasma.private.volume as PV\n\nPlasmoidItem')
        if w=='lateral': cab=cab.replace('\n\nPlasmoidItem','\nimport org.kde.plasma.private.clipboard as Clip\n\nPlasmoidItem')
        if w not in ('musica','lateral'): cab=cab.replace('import org.kde.plasma.private.mpris as Mpris\n','')
        b=open(f'base/{w}.qml').read()
        b,veces=re.subn(r'^    fullRepresentation:','    property Component completo:',b,flags=re.M); assert veces==1,w
        wr(d+'ui/main.qml',cab+b+'}\n')
        ajustes(d,{**cfg,**PESTANA})
        wr(f'{p}.{w}/metadata.json',json.dumps({"KPackageStructure":"Plasma/Applet","KPlugin":{"Id":f"{p}.{w}","Name":f"{n} ({tn})","Description":desc,"Icon":ic,"Category":cat,"Version":"1.0","License":"GPL-3.0","Authors":[{"Name":"Selector de escritorios"}]},"X-Plasma-API-Minimum-Version":"6.0"},ensure_ascii=False))
