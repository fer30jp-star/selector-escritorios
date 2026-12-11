#!/usr/bin/env python3
"""Crea el perfil «persona5» a partir del perfil «original» (ejecutar una sola vez)."""
import os, re, shutil, sys, json, subprocess
H=os.path.expanduser('~'); R=H+'/.local/share/escritorios/'; O=R+'original/'; P=R+'persona5/'
if os.path.exists(P) and '--forzar' not in sys.argv: sys.exit('El perfil persona5 ya existe (usa --forzar para rehacerlo).')
shutil.rmtree(P,ignore_errors=True); shutil.copytree(O,P); F=P+'archivos/'
rd=lambda f:open(F+f).read() if os.path.exists(F+f) else ''
def wr(f,t): open(F+f,'w').write(t)
def parse(t):
    s=[['',[]]]
    for l in t.splitlines():
        if l.startswith('['): s.append([l,[]])
        elif l.strip(): s[-1][1].append(l)
    return s
def dump(s): return '\n\n'.join('\n'.join(([h] if h else [])+b) for h,b in s if b or h)+'\n'
def sec(s,h):
    for x in s:
        if x[0]==h: return x[1]
    s.append([h,[]]); return s[-1][1]
def put(s,h,k,v):
    b=sec(s,h)
    for i,l in enumerate(b):
        if l.split('=')[0]==k: b[i]=f'{k}={v}'; return
    b.append(f'{k}={v}')
# ---- paneles y widgets
f='plasma-org.kde.plasma.desktop-appletsrc'; s=parse(rd(f)); n=max(int(x) for x in re.findall(r'\[(?:Applets|Containments)\]\[(\d+)\]',rd(f)))
drop=[]; panels=[]
for h,b in list(s):
    m=re.fullmatch(r'\[Containments\]\[(\d+)\]\[Applets\]\[(\d+)\]',h)
    if not m: continue
    pl=next((l[7:] for l in b if l.startswith('plugin=')),''); c,a=m.groups()
    if pl=='org.kde.plasma.kickoff': put(s,h,'plugin','p5.menu'); panels.append((c,a))
    elif pl=='luisbocanegra.panel.colorizer': drop.append((c,a))
    elif pl=='com.github.prayag2.modernclock': put(s,h,'plugin','p5.calendario'); cal=(c,a)
    elif pl=='Small.Weather.Plasma6': weather=(c,a)
    elif pl=='org.kde.plasma.digitalclock':
        q=h+'[Configuration][Appearance]'
        for k,v in (('autoFontAndSize','false'),('fontFamily','Bebas Neue'),('fontSize','14'),('boldText','false')): put(s,q,k,v)
for c,a in drop: s=[x for x in s if not x[0].startswith(f'[Containments][{c}][Applets][{a}]')]
for c,menu in panels:
    n+=1; s.append([f'[Containments][{c}][Applets][{n}]',['immutability=1','plugin=p5.waywallen']])
    g=sec(s,f'[Containments][{c}][General]'); i=next(i for i,l in enumerate(g) if l.startswith('AppletOrder='))
    ids=[x for x in g[i][12:].split(';') if (c,x) not in drop]; ids.insert(ids.index(menu)+1,str(n)); g[i]='AppletOrder='+';'.join(ids)
b=sec(s,f'[Containments][{cal[0]}]')
for i,l in enumerate(b):
    if l.startswith('ItemGeometries'):
        l=re.sub(rf'Applet-{cal[1]}:[^;]*',f'Applet-{cal[1]}:16,64,560,288,0',l); b[i]=re.sub(rf'Applet-{weather[1]}:[^;]*',f'Applet-{weather[1]}:80,368,192,64,0',l)
wr(f,dump(s))
s=parse(rd('plasmashellrc'))
for c,_ in panels: put(s,f'[PlasmaViews][Panel {c}][Defaults]','thickness','38')
wr('plasmashellrc',dump(s))
# ---- tema
s=parse(rd('kdeglobals')); s=[x for x in s if not re.match(r'\[(Colors:|ColorEffects:|WM\])',x[0])]
s+=[x for x in parse(open(H+'/.local/share/color-schemes/Persona5.colors').read()) if re.match(r'\[(Colors:|ColorEffects:|WM\])',x[0])]
b=sec(s,'[General]'); b[:]=[l for l in b if not l.startswith(('ColorSchemeHash','AccentColor'))]
put(s,'[General]','ColorScheme','Persona5'); put(s,'[Icons]','Theme','Tela-circle-black-light'); put(s,'[KDE]','LookAndFeelPackage','Persona5'); put(s,'[KDE]','contrast','6')
put(s,'[WM]','activeFont','Bebas Neue,13,-1,5,400,0,0,0,0,0,0,0,0,0,0,1'); wr('kdeglobals',dump(s))
for f,h,k,v in (('plasmarc','[Theme]','name','Persona5'),('kwinrc','[org.kde.kdecoration2]','library','org.kde.kwin.aurorae.v2'),('kwinrc','[org.kde.kdecoration2]','theme','__aurorae__svg__Persona5'),
  ('kcminputrc','[Mouse]','cursorTheme','Persona5-cursors'),('kcminputrc','[Mouse]','cursorSize','48'),('ksplashrc','[KSplash]','Engine','KSplashQML'),('ksplashrc','[KSplash]','Theme','Persona5'),
  ('kscreenlockerrc','[Greeter]','WallpaperPlugin','org.kde.image'),('kscreenlockerrc','[Greeter][Wallpaper][org.kde.image][General]','Image',f'file://{H}/Pictures/Wallpapers/persona5-phantom-city.png'),
  ('konsolerc','[Desktop Entry]','DefaultProfile','Persona5.profile')):
    s=parse(rd(f)); put(s,h,k,v); wr(f,dump(s))
# ---- fondos: animado en el primer monitor, estático en el segundo
w={x['name']:x['id'] for x in json.loads(subprocess.check_output([H+'/.local/bin/wwrs','list','--json','-s','persona5']))}
ds=json.loads(subprocess.check_output([H+'/.local/bin/wwrs','displays','--json']))
open(P+'fondos','w').write(''.join(f"{d['key']} {w[['persona5-animado','persona5-take-your-heart'][i%2]]}\n" for i,d in enumerate(ds)))
print('perfil persona5 creado')
