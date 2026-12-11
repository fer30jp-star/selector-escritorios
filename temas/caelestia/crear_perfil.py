#!/usr/bin/env python3
"""Crea los perfiles «caelestia» y «caelestia-oscuro» a partir de «persona5» (una vez; --forzar los rehace)."""
import os, re, shutil, sys, json, subprocess
sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../herramientas'))
from editar_paneles import *
from barra_apps import aplicar
H=os.path.expanduser('~'); R=H+'/.local/share/escritorios/'; O=R+'persona5/'
en_uso=open(R+'actual').read().strip()
C=lambda c:f'[Containments][{c}]'
def crear(perfil,N,titulo,desc,acento,iconos,fondo):
    P=R+perfil+'/'; F=P+'archivos/'
    if os.path.exists(P) and '--forzar' not in sys.argv: return print(f'{perfil} ya existe (usa --forzar para rehacerlo)')
    if en_uso==perfil: sys.exit(f'Sal primero del escritorio {perfil}.')
    shutil.rmtree(P,ignore_errors=True); shutil.copytree(O,P)
    shutil.rmtree(P+'deshacer',ignore_errors=True)
    for x in ('vista.png','perfil.json','fondos','piezas.json'):
        if os.path.exists(P+x): os.remove(P+x)
    rd=lambda f:open(F+f).read() if os.path.exists(F+f) else ''
    def wr(f,t): open(F+f,'w').write(t)
    f='plasma-org.kde.plasma.desktop-appletsrc'; s=parse(rd(f)); sh=parse(rd('plasmashellrc'))
    keep={'org.kde.kdeconnect','KdeControlStation','org.kde.plasma.volume','org.kde.plasma.battery','org.kde.plasma.notifications','org.kde.plasma.devicenotifier','org.kde.plasma.shutdownorswitch'}
    barras=[c for c,a,p in applets(s) if p=='p5.menu']; muelles=[c for c,a,p in applets(s) if p=='org.kde.plasma.icontasks']
    for c in barras: # barra vertical a la izquierda, unida al marco de la pantalla
        put(s,C(c),'location','5'); put(s,C(c),'formfactor','3'); by={}; extra=[]; spac=[]; apaga=[]
        for cc,a,p in list(applets(s)):
            if cc!=c: continue
            if p in ('p5.sonido','p5.corredor'): drop(s,c,a)
            elif p.startswith('p5.'): put(s,f'{C(c)}[Applets][{a}]','plugin','cae.'+p[3:]); by[p[3:]]=a
            elif p=='org.kde.plasma.panelspacer' and not spac: spac.append(a)
            elif p=='org.kde.plasma.shutdownorswitch': apaga.append(a)
            elif p in keep: extra.append(a)
            elif p=='org.kde.plasma.icon' and re.search('easyeffects|systemmonitor|konsole',get(s,f'{C(c)}[Applets][{a}][Configuration]','url') or ''): extra.insert(0,a)
            else: drop(s,c,a)
        for w in ('espacios','tablero'): by[w]=add(s,c,'cae.'+w)
        put(s,C(c)+'[General]','AppletOrder',';'.join([by[k] for k in ('menu','espacios','tablero','juegos','launchers','waywallen')]+spac+extra+[by['reloj']]+apaga))
        v=f'[PlasmaViews][Panel {c}]'
        for k,x in (('panelVisibility','0'),('floating','0'),('floatingApplets','0'),('panelLengthMode','0'),('alignment','132')): put(sh,v,k,x)
        put(sh,v+'[Defaults]','thickness','52')
    for c in muelles: # muelle de ventanas, oculto abajo
        put(s,C(c),'location','4'); put(s,C(c),'formfactor','2'); v=f'[PlasmaViews][Panel {c}]'
        for k,x in (('panelVisibility','1'),('floating','1'),('alignment','132'),('panelLengthMode','1')): put(sh,v,k,x)
        put(sh,v+'[Defaults]','thickness','54')
    aplicar(s,sh) # barra izquierda oculta y «Apps» a la derecha
    wr('plasmashellrc',dump(sh))
    # ---- escritorio principal
    cal=next((c,a) for c,a,p in applets(s) if p=='p5.calendario'); d=cal[0]; g=''
    for c,a,p in list(applets(s)):
        if c!=d: continue
        if p.startswith('p5.') and p!='p5.calendario' or 'catwalk' in p: drop(s,c,a) # lo cubren el tablero y los de abajo
        elif 'Weather' in p: g+=f'Applet-{a}:1120,64,224,64,0;'; clima=a
    put(s,f'{C(d)}[Applets][{cal[1]}]','plugin','cae.calendario'); g+=f'Applet-{cal[1]}:1360,48,496,256,0;'
    if perfil=='caelestia': put(s,f'{C(d)}[Applets][{clima}][Configuration][General]','colorHex','29,32,51') # letra oscura sobre claro
    n=max_id(s)
    for pl,geo in (('cae.hud','1456,320,416,400,0'),('cae.musica','1440,736,432,192,0'),('cae.corredor','1264,816,160,112,0')):
        n+=1; s.append([f'{C(d)}[Applets][{n}]',['immutability=1',f'plugin={pl}']]); g+=f'Applet-{n}:{geo};'
    b=sec(s,C(d)); b[:]=[x for x in b if not x.startswith('ItemGeometries')]
    for k in ('ItemGeometries-1920x1080','ItemGeometriesHorizontal'): put(s,C(d),k,g)
    wr(f,dump(s))
    # ---- tema
    tema=re.compile(r'\[(Colors:|ColorEffects:|WM\])')
    k=[x for x in parse(rd('kdeglobals')) if not tema.match(x[0])]+[x for x in parse(open(f'{H}/.local/share/color-schemes/{N}.colors').read()) if tema.match(x[0])]
    for h,a,v in (('[General]','ColorScheme',N),('[Icons]','Theme',iconos),('[KDE]','LookAndFeelPackage',N),('[KDE]','contrast','4'),('[WM]','activeFont','Rubik,10,-1,5,500,0,0,0,0,0,0,0,0,0,0,1')): put(k,h,a,v)
    wr('kdeglobals',dump(k))
    for f,h,a,v in (('plasmarc','[Theme]','name',N),('kwinrc','[org.kde.kdecoration2]','library','org.kde.kwin.aurorae.v2'),('kwinrc','[org.kde.kdecoration2]','theme','__aurorae__svg__'+N),
      ('kcminputrc','[Mouse]','cursorTheme',N+'-cursors'),('ksplashrc','[KSplash]','Theme',N),
      ('kscreenlockerrc','[Greeter][Wallpaper][org.kde.image][General]','Image',f'file://{H}/Pictures/Wallpapers/{fondo}.png'),('konsolerc','[Desktop Entry]','DefaultProfile',N+'.profile')):
        k=parse(rd(f)); put(k,h,a,v); wr(f,dump(k))
    json.dump({'titulo':titulo,'descripcion':desc,'acento':acento,'imagen':fondo+'.png'},open(P+'perfil.json','w'),ensure_ascii=False)
    ws=lambda a:json.loads(subprocess.check_output([H+'/.local/bin/wwrs',*a]))
    w={x['name']:x['id'] for x in ws(['list','--json','--search','caelestia']) if x['type']=='video'}
    open(P+'fondos','w').write(''.join(f"{x['key']} {w[fondo]}\n" for x in ws(['displays','--json'])))
    print('perfil',perfil,'creado')
crear('caelestia','Caelestia','Caelestia','Cristal claro','#4b5bd6','Tela-circle-black-light','caelestia-cristal')
crear('caelestia-oscuro','Caelestia-Oscuro','Caelestia oscuro','Cristal negro','#b9b4ff','Tela-circle-black-dark','caelestia-noche')
