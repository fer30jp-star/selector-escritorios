#!/usr/bin/env python3
"""Crea el perfil «naruto» a partir de «persona5» (una vez; --forzar lo rehace)."""
import os, re, shutil, sys, json, subprocess
sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../herramientas'))
from editar_paneles import *
H=os.path.expanduser('~'); R=H+'/.local/share/escritorios/'; O=R+'persona5/'; P=R+'naruto/'
if os.path.exists(P) and '--forzar' not in sys.argv: sys.exit('El perfil naruto ya existe (usa --forzar para rehacerlo).')
if open(R+'actual').read().strip()=='naruto': sys.exit('Sal primero del escritorio naruto.')
shutil.rmtree(P,ignore_errors=True); shutil.copytree(O,P); F=P+'archivos/'
for x in ('vista.png','perfil.json','fondos'):
    if os.path.exists(P+x): os.remove(P+x)
rd=lambda f:open(F+f).read() if os.path.exists(F+f) else ''
def wr(f,t): open(F+f,'w').write(t)
f='plasma-org.kde.plasma.desktop-appletsrc'; s=parse(rd(f))
C=lambda c:f'[Containments][{c}]'
# ---- paneles: barra-pergamino arriba y muelle vertical a la izquierda
keep={'org.kde.kdeconnect','KdeControlStation','org.kde.plasma.volume','org.kde.plasma.battery','org.kde.plasma.notifications','org.kde.plasma.devicenotifier','org.kde.plasma.shutdownorswitch'}
panels={c for c,a,p in applets(s) if p=='p5.menu'}; docks={c for c,a,p in applets(s) if p=='org.kde.plasma.icontasks'}
sh=parse(rd('plasmashellrc'))
def icon_of(c,a): return get(s,f'{C(c)}[Applets][{a}][Configuration]','url') or ''
for c in panels:
    put(s,C(c),'location','3'); by={}; extra=[]; spac=[]
    for cc,a,p in list(applets(s)):
        if cc!=c: continue
        if p.startswith('p5.'): put(s,f'{C(c)}[Applets][{a}]','plugin','nar.'+p[3:]); by[p[3:]]=a
        elif p=='org.kde.plasma.panelspacer': spac.append(a)
        elif p in keep: extra.append(a)
        elif p=='org.kde.plasma.icon' and re.search('easyeffects|systemmonitor|konsole|listenmoe',icon_of(c,a)): extra.insert(0,a)
        else: drop(s,c,a)
    put(s,C(c)+'[General]','AppletOrder',';'.join([by['menu'],by['juegos'],by['launchers'],by['waywallen'],spac[0],by['reloj'],spac[1],*extra]))
    put(sh,f'[PlasmaViews][Panel {c}]','floating','1'); put(sh,f'[PlasmaViews][Panel {c}][Defaults]','thickness','44')
for c in docks:
    # en el monitor principal va abajo: un panel en el borde entre dos monitores no se puede ocultar
    abajo=get(s,C(c),'lastScreen')=='0'; put(s,C(c),'location','4' if abajo else '5'); put(s,C(c),'formfactor','2' if abajo else '3')
    v=f'[PlasmaViews][Panel {c}]'; put(sh,v,'panelVisibility','1'); put(sh,v,'floating','1'); put(sh,v,'alignment','132'); put(sh,v,'panelLengthMode','1'); put(sh,v+'[Defaults]','thickness','52')
wr('plasmashellrc',dump(sh))
# ---- escritorio principal
cal=next((c,a) for c,a,p in applets(s) if p=='p5.calendario'); d=cal[0]
put(s,f'{C(d)}[Applets][{cal[1]}]','plugin','nar.kakejiku')
pos={cal[1]:'1680,80,208,464,0'}
for c,a,p in list(applets(s)):
    if c==d and 'catwalk' in p: drop(s,c,a)  # su sitio lo ocupa el Sharingan
    if c==d and 'Weather' in p: pos[a]='1520,560,256,64,0'
g=''.join(f'Applet-{a}:{x};' for a,x in pos.items())
n=max_id(s)
for k,(pl,geo) in enumerate((('nar.chakra','96,80,400,192,0'),('nar.misiones','96,288,400,448,0'))):
    n+=1; s.append([f'{C(d)}[Applets][{n}]',['immutability=1',f'plugin={pl}']]); g+=f'Applet-{n}:{geo};'
b=sec(s,C(d)); b[:]=[x for x in b if not x.startswith('ItemGeometries')]
put(s,C(d),'ItemGeometries-1920x1080',g); put(s,C(d),'ItemGeometriesHorizontal',g)
wr(f,dump(s))
# ---- tema
k=parse(rd('kdeglobals')); k=[x for x in k if not re.match(r'\[(Colors:|ColorEffects:|WM\])',x[0])]
k+=[x for x in parse(open(H+'/.local/share/color-schemes/Naruto.colors').read()) if re.match(r'\[(Colors:|ColorEffects:|WM\])',x[0])]
for h,a,v in (('[General]','ColorScheme','Naruto'),('[Icons]','Theme','Tela-circle-black-light'),('[KDE]','LookAndFeelPackage','Naruto'),('[KDE]','contrast','6'),('[WM]','activeFont','Reggae One,11,-1,5,400,0,0,0,0,0,0,0,0,0,0,1')): put(k,h,a,v)
wr('kdeglobals',dump(k))
for f,h,a,v in (('plasmarc','[Theme]','name','Naruto'),('kwinrc','[org.kde.kdecoration2]','library','org.kde.kwin.aurorae.v2'),('kwinrc','[org.kde.kdecoration2]','theme','__aurorae__svg__Naruto'),
  ('kcminputrc','[Mouse]','cursorTheme','Naruto-cursors'),('ksplashrc','[KSplash]','Theme','Naruto'),
  ('kscreenlockerrc','[Greeter][Wallpaper][org.kde.image][General]','Image',f'file://{H}/Pictures/Wallpapers/naruto-konoha.png'),('konsolerc','[Desktop Entry]','DefaultProfile','Naruto.profile')):
    k=parse(rd(f)); put(k,h,a,v); wr(f,dump(k))
json.dump({'titulo':'Naruto','descripcion':'La voluntad de fuego','acento':'#ff7a00'},open(P+'perfil.json','w'))
# ---- fondos
ws=lambda a:json.loads(subprocess.check_output([H+'/.local/bin/wwrs',*a]))
w={x['name']:x['id'] for x in ws(['list','--json','-s','naruto'])}; ds=ws(['displays','--json'])
open(P+'fondos','w').write(''.join(f"{x['key']} {w[['naruto-luna','naruto-konoha'][i%2]]}\n" for i,x in enumerate(ds)))
print('perfil naruto creado')
