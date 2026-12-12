#!/usr/bin/env python3
"""Convierte cada escritorio guardado (KDE) en su versión para Tessel.

Para cada perfil de ~/.local/share/escritorios/<p>/ escribe <p>/tessel/:
  apariencia.json  esquema claro/oscuro, iconos, cursor, letra y tema de ventanas
  dock.json        cambios sobre ~/.config/tessel/dock/config.json (colores, forma, posición)
  gtk/colors.css   colores de GTK sacados del esquema de KDE
y el tema de ventanas de tessel-wc en ~/.local/share/themes/Escritorio-<p>/tessel-wc/themerc.
Uso: perfiles.py [perfil ...]   (sin argumentos: todos)"""
import os, sys, json, re
H=os.path.expanduser('~'); R=H+'/.local/share/escritorios/'

def ini(t):
    d={}; s=None
    for l in t.splitlines():
        l=l.strip()
        if l.startswith('['): s=l; d.setdefault(s,{})
        elif '=' in l and s: k,v=l.split('=',1); d[s][k]=v
    return d
def lee(p): return open(p).read() if os.path.exists(p) else ''
def hexa(v,defecto='#808080'):
    try: r,g,b=[int(x) for x in v.split(',')[:3]]; return '#%02x%02x%02x'%(r,g,b)
    except Exception: return defecto
def luz(h): r,g,b=[int(h[i:i+2],16) for i in (1,3,5)]; return (0.299*r+0.587*g+0.114*b)/255
def lum(h):
    f=lambda v:v/12.92 if v<=.03928 else ((v+.055)/1.055)**2.4
    r,g,b=[f(int(h[i:i+2],16)/255) for i in (1,3,5)]; return .2126*r+.7152*g+.0722*b
def contraste(a,b): x,y=sorted((lum(a),lum(b))); return (y+.05)/(x+.05)
def gris(h): r,g,b=[int(h[i:i+2],16) for i in (1,3,5)]; return max(r,g,b)-min(r,g,b)<12
def mezcla(a,b,t): return '#%02x%02x%02x'%tuple(round(int(a[i:i+2],16)*(1-t)+int(b[i:i+2],16)*t) for i in (1,3,5))

# Lo que no sale del esquema de colores: forma del dock y letra de cada estética
ESTILO={
 'persona5':dict(letra='Anton',radio=0,dock=dict(rounded_corners=False,bar_rounded_corners=False,float_mode=False,frosted=False,transparency=8,edge='bottom',mode='bar',bar_height=44)),
 'naruto':dict(letra='Reggae One',radio=6,dock=dict(rounded_corners=True,bar_rounded_corners=True,float_mode=True,frosted=False,transparency=6,edge='top',mode='bar',bar_height=44)),
 'caelestia':dict(letra='Rubik',radio=14,dock=dict(rounded_corners=True,bar_rounded_corners=True,float_mode=False,frosted=True,frost_strength=70,transparency=42,edge='left',mode='bar',bar_height=56,bar_islands=False)),
 'caelestia-oscuro':dict(letra='Rubik',radio=14,dock=dict(rounded_corners=True,bar_rounded_corners=True,float_mode=False,frosted=True,frost_strength=70,transparency=30,edge='left',mode='bar',bar_height=56,bar_islands=False)),
}

def themerc(p,c,radio):
    """Tema de ventanas de labwc/tessel-wc."""
    txt,act,ina=c['wm_fg'],c['wm_bg'],c['wm_inactivo']
    return f"""# Generado por el Selector de escritorios ({p})
border.width: 1
window.active.border.color: {c['acento']}
window.inactive.border.color: {mezcla(ina,txt,.15)}
window.active.title.bg.color: {act}
window.inactive.title.bg.color: {ina}
window.active.label.text.color: {txt}
window.inactive.label.text.color: {mezcla(txt,ina,.5)}
window.label.text.justify: center
window.active.button.unpressed.image.color: {txt}
window.inactive.button.unpressed.image.color: {mezcla(txt,ina,.5)}
window.active.shadow.size: 18
window.inactive.shadow.size: 10
window.active.shadow.color: #00000066
window.inactive.shadow.color: #00000040
menu.items.bg.color: {c['fondo']}
menu.items.text.color: {c['texto']}
menu.items.active.bg.color: {c['acento']}
menu.items.active.text.color: {c['sobre']}
menu.border.color: {c['acento']}
menu.separator.color: {mezcla(c['fondo'],c['texto'],.2)}
osd.bg.color: {c['fondo']}
osd.border.color: {c['acento']}
osd.label.text.color: {c['texto']}
window.switcher.preview.border.color: {c['acento']}
"""

def gtk(c):
    """Colores con nombre de GTK (los que lee Adwaita / adw-gtk3)."""
    k={'accent_color':c['acento'],'accent_bg_color':c['acento'],'accent_fg_color':c['sobre'],
       'window_bg_color':c['fondo'],'window_fg_color':c['texto'],'view_bg_color':c['vista'],'view_fg_color':c['texto'],
       'headerbar_bg_color':c['wm_bg'],'headerbar_fg_color':c['wm_fg'],'card_bg_color':c['boton'],'card_fg_color':c['texto'],
       'popover_bg_color':c['fondo'],'popover_fg_color':c['texto'],'dialog_bg_color':c['fondo'],'dialog_fg_color':c['texto'],
       'sidebar_bg_color':c['wm_bg'],'sidebar_fg_color':c['texto'],'destructive_color':c['rojo'],'destructive_bg_color':c['rojo']}
    return '/* Generado por el Selector de escritorios */\n'+''.join(f'@define-color {a} {b};\n' for a,b in k.items())

def perfil(p):
    A=R+p+'/archivos/'
    if not os.path.isdir(A): return print(f'{p}: no existe')
    kg=ini(lee(A+'kdeglobals')); g=lambda s,k,d='#808080':hexa(kg.get(s,{}).get(k,''),d)
    c=dict(fondo=g('[Colors:Window]','BackgroundNormal','#202020'),texto=g('[Colors:Window]','ForegroundNormal','#eeeeee'),
           vista=g('[Colors:View]','BackgroundNormal','#181818'),boton=g('[Colors:Button]','BackgroundNormal','#303030'),
           acento=g('[Colors:Selection]','BackgroundNormal','#3f8cff'),sobre=g('[Colors:Selection]','ForegroundNormal','#ffffff'),
           rojo=g('[Colors:Window]','ForegroundNegative','#e5484d'),
           wm_bg=g('[WM]','activeBackground','#202020'),wm_fg=g('[WM]','activeForeground','#eeeeee'),wm_inactivo=g('[WM]','inactiveBackground','#2a2a2a'))
    if c['acento']==c['fondo']: c['acento']=g('[Colors:Window]','DecorationFocus','#3f8cff')
    # El acento tiene que verse sobre el fondo (indicadores del dock, bordes): contraste mínimo 3
    hacia='#ffffff' if luz(c['fondo'])<.5 else '#000000'; a0=c['acento']
    for i in range(1,11):
        if contraste(c['acento'],c['fondo'])>=3: break
        c['acento']=mezcla(a0,hacia,i*.06)
    if contraste(c['sobre'],c['acento'])<4.5:
        c['sobre']=max(('#ffffff','#101010'),key=lambda x:contraste(x,c['acento']))
    # Barra inactiva gris con una activa de color (persona3): que siga el color del tema
    if gris(c['wm_inactivo']) and not gris(c['wm_bg']): c['wm_inactivo']=mezcla(c['wm_bg'],c['fondo'],.5)
    e=ESTILO.get(p,dict(letra='Noto Sans',radio=8,dock={}))
    oscuro=luz(c['fondo'])<.5
    cur=ini(lee(A+'kcminputrc')).get('[Mouse]',{})
    tema=f'Escritorio-{p}'
    D=H+f'/.local/share/themes/{tema}/tessel-wc/'; os.makedirs(D,exist_ok=True)
    open(D+'themerc','w').write(themerc(p,c,e['radio']))
    T=R+p+'/tessel/'; os.makedirs(T+'gtk',exist_ok=True)
    open(T+'gtk/colors.css','w').write(gtk(c))
    ap=dict(version=1,oscuro=oscuro,iconos=kg.get('[Icons]',{}).get('Theme','Papirus-Dark' if oscuro else 'Papirus-Light'),
            cursor=cur.get('cursorTheme','breeze_cursors'),cursor_tam=int(cur.get('cursorSize','24') or 24),letra=e['letra'],
            ventanas=tema,radio=e['radio'],colores=c)
    json.dump(ap,open(T+'apariencia.json','w'),indent=1)
    dock=dict(e['dock'],match_wallpaper=False,accent_color=c['acento'],background_color=c['wm_bg'] if p!='naruto' else c['fondo'],
              apps_background_color=c['fondo'],colored_window_buttons=p in ('persona5','naruto','caelestia','caelestia-oscuro'))
    json.dump(dock,open(T+'dock.json','w'),indent=1)
    print(f'{p}: {"oscuro" if oscuro else "claro"}, acento {c["acento"]}, ventanas {tema}')

HECHOS=[p for p in sys.argv[1:] or sorted(x for x in os.listdir(R) if os.path.isdir(R+x+'/archivos')) if perfil(p) is not False]
# perfiles.py reescribe themerc entero: botones.py vuelve a poner sus botones y su bloque
import subprocess; sys.stdout.flush()
subprocess.run([sys.executable,os.path.join(os.path.dirname(os.path.abspath(__file__)),'botones.py'),*sys.argv[1:]],check=False)
# y disposicion.py vuelve a poner las apps fijadas y el orden de la barra que dock.json pierde al reescribirse
subprocess.run([sys.executable,os.path.join(os.path.dirname(os.path.abspath(__file__)),'disposicion.py'),*sys.argv[1:]],check=False)
