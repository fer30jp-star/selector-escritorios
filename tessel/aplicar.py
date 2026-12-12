#!/usr/bin/env python3
"""Aplica en Tessel un escritorio convertido por perfiles.py.
Uso: aplicar.py <perfil>       (tessel-original = lo que había antes)"""
import os, sys, json, re, shutil, subprocess
H=os.path.expanduser('~'); R=H+'/.local/share/escritorios/'; C=H+'/.config/'
run=lambda *a:subprocess.run(a,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL).returncode==0
def escribe(p,t):
    os.makedirs(os.path.dirname(p),exist_ok=True); open(p+'.nuevo','w').write(t); os.replace(p+'.nuevo',p)
GS='org.gnome.desktop.interface'
ORIG=R+'tessel-original/'
def guardar_original():
    """Una sola vez: lo que tenía Tessel antes, para poder volver."""
    if os.path.exists(ORIG+'listo'): return
    os.makedirs(ORIG,exist_ok=True)
    for f in ('tessel/dock/config.json','tessel-wc/rc.xml','gtk-3.0/colors.css','gtk-4.0/colors.css'):
        if os.path.exists(C+f): os.makedirs(os.path.dirname(ORIG+f),exist_ok=True); shutil.copy2(C+f,ORIG+f)
    g={k:subprocess.run(['gsettings','get',GS,k],capture_output=True,text=True).stdout.strip() for k in ('color-scheme','icon-theme','cursor-theme','cursor-size','font-name')}
    json.dump(g,open(ORIG+'gsettings.json','w')); open(ORIG+'listo','w').write('1')
def tema_ventanas(nombre,radio,letra=None):
    p=C+'tessel-wc/rc.xml'; t=open(p).read()
    m=re.search(r'<theme>(.*?)</theme>',t,re.S)
    if not m: return
    cuerpo=re.sub(r'\s*<name>[^<]*</name>(?=\s*<cornerRadius>|\s*<font|\s*<dropShadows|\s*$)','',m.group(1),count=1) if False else m.group(1)
    cuerpo=re.sub(r'^\s*<name>[^<]*</name>','',cuerpo)  # el <name> propio del tema va el primero
    if nombre: cuerpo=f'\n    <name>{nombre}</name>'+cuerpo
    if radio is not None: cuerpo=re.sub(r'<cornerRadius>\d+</cornerRadius>',f'<cornerRadius>{radio}</cornerRadius>',cuerpo)
    if letra:  # la letra del tema solo en los títulos: en las apps se queda la de siempre
        cuerpo=re.sub(r'(<font place="(?:Active|Inactive)Window">\s*<name>)[^<]*(</name>)',lambda x:x.group(1)+letra+x.group(2),cuerpo)
    escribe(p,t[:m.start(1)]+cuerpo+t[m.end(1):])
def aplicar(p):
    guardar_original()
    dock=C+'tessel/dock/config.json'; d=json.load(open(dock))
    if p=='tessel-original':
        for f in ('tessel/dock/config.json','tessel-wc/rc.xml','gtk-3.0/colors.css','gtk-4.0/colors.css'):
            if os.path.exists(ORIG+f): shutil.copy2(ORIG+f,C+f)
        for k,v in json.load(open(ORIG+'gsettings.json')).items(): run('gsettings','set',GS,k,v.strip("'").replace('uint32 ',''))
    else:
        T=R+p+'/tessel/'
        if not os.path.exists(T+'apariencia.json'): sys.exit(f'«{p}» no está convertido: ejecuta perfiles.py {p}')
        a=json.load(open(T+'apariencia.json')); d.update(json.load(open(T+'dock.json')))
        escribe(dock,json.dumps(d,indent=2,ensure_ascii=False)+'\n')
        css=open(T+'gtk/colors.css').read()
        for g in ('gtk-3.0','gtk-4.0'): escribe(C+g+'/colors.css',css)
        for k,v in (('color-scheme','prefer-dark' if a['oscuro'] else 'prefer-light'),('icon-theme',a['iconos']),('cursor-theme',a['cursor']),('cursor-size',str(a['cursor_tam']))): run('gsettings','set',GS,k,v)
        tema_ventanas(a['ventanas'],a['radio'],a['letra'])
    run(sys.executable,os.path.join(os.path.dirname(os.path.abspath(__file__)),'qt.py'),p)  # colores de las apps KDE
    run(sys.executable,os.path.join(os.path.dirname(os.path.abspath(__file__)),'bloqueo.py'),p)  # bloqueo, avisos y OSD
    run('tessel-wc','-r')
    run('systemctl','--user','restart','tessel-dock.service')
    # fondos de Waywallen del perfil
    f=R+p+'/fondos'
    if os.path.exists(f):
        ds=json.loads(subprocess.run([H+'/.local/bin/wwrs','displays','--json'],capture_output=True,text=True).stdout or '[]')
        quiero=dict(l.split(' ',1) for l in open(f).read().split('\n') if ' ' in l)
        ids=list(quiero.values())
        for i,x in enumerate(ds):  # las claves de KDE no valen aquí: si no coinciden, por orden
            w=quiero.get(x['key']) or (ids[i%len(ids)] if ids else None)
            if w: run(H+'/.local/bin/wwrs','apply',w.strip(),'-d',str(x['id']))
    escribe(R+'actual-tessel',p+'\n')
    # Widgets, menú y tablero siguen solos a actual-tessel; aquí solo se aseguran de estar en marcha.
    for orden in (['anfitrion-widgets'],['menu-escritorio','--residente'],['tablero-escritorio']):
        b=H+'/.local/bin/'+orden[0]
        if os.path.exists(b): run('systemd-run','--user','--collect','--quiet','-p','ExitType=cgroup','--',b,*orden[1:])
    print(f'«{p}» aplicado en Tessel')
aplicar(sys.argv[1] if len(sys.argv)>1 else sys.exit(__doc__))
