#!/usr/bin/env python3
"""Genera los widgets de `base/` en todas las estéticas (p5, p3, nar, esc, cae), cada uno con su página de ajustes."""
import os, re, json, html
os.chdir(os.path.dirname(os.path.abspath(__file__)))
B=lambda d,l:('Bool',d,l); I=lambda d,l,a,b:('Int',d,l,a,b); C=lambda d,l,*o:('String',d,l,o); X=lambda d,l:('Texto',d,l)  # X: texto libre
COLOR=C('','Color principal',('','El del tema'),('#e60012','Rojo'),('#ff7a00','Naranja'),('#ffcf3f','Amarillo'),('#3ddc84','Verde'),('#3f8cff','Azul'),('#b48cff','Morado'),('#ff6fb5','Rosa'),('#f2f4f8','Blanco'))
MARCO={'acento':COLOR,'marco':B(True,'Mostrar marco y título'),'opacidad':I(100,'Opacidad del fondo (%)',0,100)}
RITMO={'intervalo':I(1500,'Actualizar cada (ms)',500,10000)}
AC=re.findall(r'\["(\w+)", "([^"]+)"',open('comun/Acciones.qml').read())
W={ # id: nombre, descripción, icono, categoría, ajustes
 'corredor':('Mascota del CPU','Corre más rápido cuanto más trabaja tu equipo','cpu','System Information',{'personaje':C('auto','Personaje',('auto','El del tema'),('gato','Gato'),('ladron','Ladrón fantasma'),('ninja','Ninja'),('sapo','Sapo'),('robot','Robot')),'metrica':C('cpu','Reacciona a',('cpu','Procesador'),('gpu','Gráfica'),('ram','Memoria'),('vram','Memoria de vídeo')),'numero':B(True,'Mostrar el porcentaje'),'duerme':I(3,'Se duerme por debajo de (%)',0,50),'acento':COLOR,**RITMO}),
 'sistema':('Estado del equipo','Barras de CPU, GPU, memoria, temperatura y red','utilities-system-monitor','System Information',{'verCpu':B(True,'Procesador'),'verGpu':B(True,'Gráfica'),'verRam':B(True,'Memoria'),'verVram':B(True,'Memoria de vídeo'),'verTemp':B(True,'Temperaturas'),'verRed':B(True,'Red'),**MARCO,**RITMO}),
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
}
MENU={k:B(True,'Mostrar '+n) for k,n in (('juegos','Juegos'),('internet','Internet'),('archivos','Archivos'),('comandos','la página de comandos'),('fondos','Fondos'),('ajustes','Ajustes'))}|{k:B(True,'Comando: '+n) for k,n in AC if k in 'bloquear captura silencio noche ventanas terminal monitor personalizar'.split()}
TEMAS={'p5':'Persona 5','p3':'Persona 3','nar':'Naruto','esc':'Sobrio','cae':'Caelestia'}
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
    preferredRepresentation: %s
    readonly property var cfg: Plasmoid.configuration
    Tema { id: tm }
    readonly property color acento: cfg.acento || tm.acento
    Shell { id: sh }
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
        d=f'{p}.{w}/contents/'; q='fullRepresentation' if w in ('corredor','sonido') else 'enBarra ? compactRepresentation : fullRepresentation'
        cab=CAB%q
        if w=='sonido': cab=cab.replace('\n\nPlasmoidItem','\nimport org.kde.plasma.private.volume as PV\n\nPlasmoidItem')
        if w!='musica': cab=cab.replace('import org.kde.plasma.private.mpris as Mpris\n','')
        wr(d+'ui/main.qml',cab+open(f'base/{w}.qml').read()+'}\n')
        ajustes(d,cfg)
        wr(f'{p}.{w}/metadata.json',json.dumps({"KPackageStructure":"Plasma/Applet","KPlugin":{"Id":f"{p}.{w}","Name":f"{n} ({tn})","Description":desc,"Icon":ic,"Category":cat,"Version":"1.0","License":"GPL-3.0","Authors":[{"Name":"Selector de escritorios"}]},"X-Plasma-API-Minimum-Version":"6.0"},ensure_ascii=False))

# --destino tessel: copia cada widget ya generado a ../tessel/widgets/<id>, con las piezas comunes y sin Plasma:
# Plasmoid.* pasa a `plasmoid.*` del shim (tessel/anfitrion/qml/TesselShim) y Shell/Datos a los de tessel/anfitrion/comun-tessel.
def tessel():
    import glob, shutil
    sys.path.insert(0, '../tessel/menu'); from generar import ORDENES, acciones
    dst_raiz, extra = '../tessel/widgets', '../tessel/anfitrion/comun-tessel'
    IMP = {'import org.kde.plasma.plasmoid\n': 'import TesselShim\n', 'import org.kde.plasma.core as PlasmaCore\n': 'import TesselShim as PlasmaCore\n',
           'import org.kde.plasma.private.volume as PV\n': 'import TesselShim as PV\n', 'import org.kde.plasma.private.mpris as Mpris\n': 'import TesselShim as Mpris\n',
           'import org.kde.ksysguard.sensors as Sensors\n': 'import TesselShim as Sensors\n', 'import org.kde.taskmanager as TaskManager\n': 'import TesselShim as TaskManager\n'}
    for src in sorted(glob.glob('*.*/metadata.json')):
        p = os.path.dirname(src); t = p.split('.')[0]
        if t not in TEMAS: continue
        d = f'{dst_raiz}/{p}'; ui = d + '/contents/ui/'
        shutil.rmtree(d, ignore_errors=True); shutil.copytree(p, d)
        for f in glob.glob('comun/*.qml') + glob.glob(f'comun-{t}/*') * (t != 'p5') + glob.glob(extra + '/*.qml'): shutil.copy(f, ui)
        if os.path.exists(f'{t}.juegos/contents/ui/JuegosPantalla.qml') and p == f'{t}.menu': shutil.copy(f'{t}.juegos/contents/ui/JuegosPantalla.qml', ui)
        for f in glob.glob(ui + '*.qml'):
            q = open(f).read(); o = q
            for a, b in IMP.items(): q = q.replace(a, b)
            q = re.sub(r'^\s*Plasmoid\.backgroundHints:.*\n', '', q, flags=re.M)
            if 'P5S.' not in q: q = q.replace('import org.kde.plasma.plasma5support as P5S\n', '')  # importado sin usar
            q = re.sub(r'\bPlasmoid\.', 'plasmoid.', q)
            for a, b in ORDENES: q = q.replace(a, b)  # órdenes de KDE → las de Tessel (las mismas que el menú)
            if f.endswith('/Acciones.qml'): q = acciones(q)
            if q != o: open(f, 'w').write(q)
    print('widgets para Tessel en', os.path.abspath(dst_raiz))
import sys
if sys.argv[1:3] == ['--destino', 'tessel']: tessel()
