#!/usr/bin/env python3
"""Botones de la barra de título de tessel-wc (labwc) para cada escritorio.

Escribe en ~/.local/share/themes/Escritorio-<p>/tessel-wc/ las imágenes SVG con los nombres que lee labwc:
  close, max, max_toggled, iconify, menu  +  _hover  +  -active / -inactive   (p. ej. max_toggled_hover-active.svg)
y añade al final de su themerc un bloque propio, delimitado, con el tamaño de los botones y el relleno de la barra.
Hay que ejecutarlo después de perfiles.py (que reescribe themerc entero); se puede repetir sin duplicar nada.
Uso: botones.py [perfil ...]   (sin argumentos: todos los Escritorio-* que tengan themerc)"""
import os, sys, math, re
H=os.path.expanduser('~'); TEMAS=H+'/.local/share/themes/'
INI='# >>> botones.py (no editar: se regenera)'; FIN='# <<< botones.py'
NOMBRES=('close','max','max_toggled','iconify','menu')

def pt(cx,cy,R,a): return cx+R*math.cos(a),cy+R*math.sin(a)
def poli(P): return ' '.join('%.2f,%.2f'%p for p in P)
def estrella(cx,cy,R,r,rot=-90,n=5):
    return poli(pt(cx,cy,R if k%2==0 else r,math.radians(rot+180/n*k)) for k in range(2*n))

# ------------------------------------------------------------------ Persona 5: placas sesgadas negro/rojo/blanco
RED,BLK,WHT='#e60012','#0b0b0b','#f6f4ef'
P5_GLIFO={
 'close':lambda f:f'<path d="M9.5,5.5 L12.5,5 L15.2,9.6 L19.4,4.8 L21.4,6.2 L16.8,11.8 L20.2,17.6 L17.2,18.6 L14.6,14.2 L9.8,19.2 L8,17.6 L13,11.8 Z" fill="{f}"/>',
 'max':lambda f:f'<polygon points="{estrella(15,12.4,8,3.3)}" fill="{f}"/>',
 'max_toggled':lambda f:f'<polygon points="{estrella(15,11.6,6.4,4.4,90)}" fill="{f}"/>',
 'iconify':lambda f:'<polygon points="8.5,13 21.5,11.4 20.6,15.6 7.6,16.6" fill="%s"/>'%f,
 'menu':lambda f:''.join(f'<polygon points="{9+d},{y} {21+d},{y-1} {20.6+d},{y+1.6} {8.6+d},{y+2.6}" fill="{f}"/>' for d,y in ((0,6.6),(-.8,11),(-1.6,15.4))),
}
def persona5(nombre,estado):
    canto,placa,glifo,sombra={'active':(WHT,BLK,WHT,RED),'inactive':('#5a5652','#141414','#777777','#3a3a3a'),
                              'hover':(WHT,RED,WHT,BLK)}[estado]
    if nombre=='close' and estado=='active': glifo,sombra=RED,WHT   # el cierre siempre grita
    g=P5_GLIFO[nombre]
    return (f'<polygon points="6,1 30,1 24,23 0,23" fill="{canto}"/><polygon points="7.6,2.6 28,2.6 22.8,21.4 2,21.4" fill="{placa}"/>'
            f'<g transform="translate(1.2,1.2)">{g(sombra)}</g>{g(glifo)}')

# ------------------------------------------------------------------ Persona 3: esfera de reloj azul y luna
CYA,NAV,P3W,MOON,P3R='#1e9bff','#06102a','#eaf6ff','#fff0a0','#ff5470'
def luna(cx,cy,r,f):
    return (f'<path fill-rule="evenodd" fill="{f}" d="M{cx},{cy-r} a{r},{r} 0 1,0 0.01,0 Z '
            f'M{cx+r*.45:.2f},{cy-r-.6:.2f} a{r*.86:.2f},{r*.86:.2f} 0 1,1 -0.01,0 Z"/>')
def manecillas(cx,cy,f,a1,l1,a2,l2,w=1.7):
    x1,y1=pt(cx,cy,l1,math.radians(a1)); x2,y2=pt(cx,cy,l2,math.radians(a2))
    return f'<path d="M{x1:.2f},{y1:.2f} L{cx},{cy} L{x2:.2f},{y2:.2f}" fill="none" stroke="{f}" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round"/>'
P3_GLIFO={
 'close':lambda f,cx,cy:manecillas(cx,cy,f,-135,5,45,5)+manecillas(cx,cy,f,-45,5,135,5),
 'max':lambda f,cx,cy:luna(cx,cy,5.6,f),
 'max_toggled':lambda f,cx,cy:luna(cx,cy,4,f)+f'<circle cx="{cx}" cy="{cy}" r="6.6" fill="none" stroke="{f}" stroke-width="1" stroke-dasharray="1.2 1.6"/>',
 'iconify':lambda f,cx,cy:manecillas(cx,cy,f,90,5,180,3.4),          # las seis y media
 'menu':lambda f,cx,cy:manecillas(cx,cy,f,-90,5,0,3.6),              # las tres
}
def persona3(nombre,estado):
    cx,cy,R=13,12,10.4
    anillo,fondo,glifo={'active':(CYA,NAV,P3W),'inactive':('#3d5688','#0a1634','#6d7fa6'),'hover':('#5ce1ff','#0a4fa8','#ffffff')}[estado]
    if nombre=='max' and estado!='inactive': glifo=MOON
    if nombre=='close' and estado=='hover': anillo,fondo=P3R,'#7a1030'
    marcas=''.join('<rect x="%.2f" y="%.2f" width="1.4" height="1.4" fill="%s" transform="rotate(%d %.2f %.2f)"/>'%(cx-.7,cy-R+1.2,anillo,a,cx,cy) for a in (0,90,180,270))
    return (f'<circle cx="{cx}" cy="{cy}" r="{R}" fill="{fondo}"/><circle cx="{cx}" cy="{cy}" r="{R-.7}" fill="none" stroke="{anillo}" stroke-width="1.4"/>'
            f'{marcas}{P3_GLIFO[nombre](glifo,cx,cy)}')

# ------------------------------------------------------------------ Naruto: placa de acero, shuriken, espiral, kunai
ORG,INK,STEEL,NRED,LEAF='#ff7a00','#241a12','#c3cad0','#c8202f','#5f8f3e'
def shuriken(f,c=13,R=8.4,r=2.9):
    P=poli(pt(c,c,R if i%2==0 else r,math.pi/4+i*math.pi/4) for i in range(8))
    return f'<path fill-rule="evenodd" fill="{f}" d="M{P} Z M{c+1.7},{c} a1.7,1.7 0 1,0 -3.4,0 a1.7,1.7 0 1,0 3.4,0 Z"/>'
def espiral(f,R=7,vueltas=2.2,c=13):
    P=poli(pt(c,c,R*i/60,i/60*vueltas*2*math.pi) for i in range(61))
    return f'<path d="M{P}" fill="none" stroke="{f}" stroke-width="2" stroke-linecap="round"/>'
def kunai(f):  # de pie, con la punta hacia abajo
    return (f'<circle cx="13" cy="5.4" r="1.9" fill="none" stroke="{f}" stroke-width="1.3"/>'
            f'<rect x="12" y="7.2" width="2" height="5" fill="{f}"/><polygon points="13,22 9.2,15 13,12 16.8,15" fill="{f}"/>')
N_GLIFO={'close':shuriken,'max':espiral,'max_toggled':lambda f:espiral(f,5.4,1.6),'iconify':kunai,
         'menu':lambda f:espiral(f,4.6,1.4)+f'<path d="M13,13 m4.6,0 L21,19.5 L15.2,17.4" fill="{f}"/>'}   # remolino de la Hoja
N_CALIENTE={'close':NRED,'max':ORG,'max_toggled':ORG,'iconify':LEAF,'menu':ORG}
def naruto(nombre,estado):
    placa,glifo={'active':(STEEL,INK),'inactive':('#5d564d','#2b2520'),'hover':(N_CALIENTE[nombre],'#fff8e8')}[estado]
    return (f'<rect x="1" y="1" width="24" height="24" rx="5" fill="#0d1726"/><rect x="2" y="2" width="22" height="22" rx="4" fill="{placa}"/>'
            f'<rect x="3" y="3" width="20" height="9" rx="3" fill="#fff" fill-opacity=".22"/>'
            + ''.join(f'<circle cx="{x}" cy="{y}" r=".8" fill="#0d1726" fill-opacity=".45"/>' for x in (4.6,21.4) for y in (4.6,21.4))  # remaches
            + N_GLIFO[nombre](glifo))

# ------------------------------------------------------------------ Caelestia: gotas de cristal (cerrar rosa, maximizar cian, minimizar lila)
CAEL={'caelestia':dict(rosa='#c2558f',cian='#157f9c',lila='#7d6fe0',acento='#4b5bd6',texto='#1d2033',signo='#ffffff'),
      'caelestia-oscuro':dict(rosa='#f3a6cf',cian='#84dcec',lila='#b9b4ff',acento='#b9b4ff',texto='#ece9f4',signo='#101018')}
C_SIGNO={'close':'M7.4,7.4 L12.6,12.6 M12.6,7.4 L7.4,12.6','max':'M7.4,12.2 L10,7.8 L12.6,12.2 Z','max_toggled':'M7.4,7.8 L10,12.2 L12.6,7.8 Z',
         'iconify':'M7,10 L13,10','menu':'M6.8,10 L6.9,10 M10,10 L10.1,10 M13.1,10 L13.2,10'}
def mezcla(a,b,t): return '#%02x%02x%02x'%tuple(round(int(a[i:i+2],16)*(1-t)+int(b[i:i+2],16)*t) for i in (1,3,5))
def caelestia(p):
    pal=CAEL[p]; col={'close':pal['rosa'],'max':pal['cian'],'max_toggled':pal['cian'],'iconify':pal['lila'],'menu':pal['acento']}
    def dibujo(nombre,estado):
        c=col[nombre]
        if estado=='inactive': c,op=pal['texto'],.24
        else: op=1 if estado=='hover' else .92
        claro,hondo=mezcla(c,'#ffffff',.55),mezcla(c,'#000000',.22)
        s=(f'<defs><radialGradient id="g" cx=".38" cy=".3" r=".78"><stop offset="0" stop-color="{claro}"/><stop offset=".55" stop-color="{c}"/>'
           f'<stop offset="1" stop-color="{hondo}"/></radialGradient></defs>'
           f'<circle cx="10" cy="10.4" r="7.4" fill="#000" fill-opacity="{.10 if estado!="inactive" else 0}"/>'        # sombra blanda
           f'<circle cx="10" cy="10" r="7" fill="url(#g)" fill-opacity="{op}"/>'
           f'<circle cx="10" cy="10" r="6.5" fill="none" stroke="#fff" stroke-opacity="{.45 if estado!="inactive" else .2}" stroke-width=".9"/>'
           f'<ellipse cx="9" cy="6.2" rx="3.6" ry="1.7" fill="#fff" fill-opacity="{.55 if estado!="inactive" else .18}"/>')  # brillo de cristal
        if estado=='hover':
            s+=f'<path d="{C_SIGNO[nombre]}" fill="none" stroke="{pal["signo"]}" stroke-width="{2.2 if nombre=="menu" else 1.5}" stroke-linecap="round" stroke-linejoin="round"/>'
        return s
    return dibujo

# ------------------------------------------------------------------ Original: nórdico, trazo fino
NORD=dict(texto='#d3dae3',apagado='#7b8394',acento='#8fbcbb',placa='#434c5e',rojo='#bf616a')
O_GLIFO={'close':'M8,7 L16,15 M16,7 L8,15','max':'M7.5,6.5 h9 v9 h-9 Z','max_toggled':'M7,9 h7 v7 h-7 Z M10,9 v-3 h7 v7 h-3',
         'iconify':'M7.5,11 L16.5,11','menu':'M7,7.5 L17,7.5 M7,11 L17,11 M7,14.5 L17,14.5'}
def original(nombre,estado):
    if estado=='hover':
        fondo,f=(NORD['rojo'],'#eceff4') if nombre=='close' else (NORD['placa'],NORD['acento'])
        bg=f'<rect x="1" y="1" width="22" height="20" rx="5" fill="{fondo}"/>'
    else: bg,f='',NORD['texto'] if estado=='active' else NORD['apagado']
    return bg+f'<path d="{O_GLIFO[nombre]}" fill="none" stroke="{f}" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>'

# ------------------------------------------------------------------ medidas por tema (claves que entiende tessel-wc)
# (dibujo, ancho, alto, separación, relleno horizontal, relleno vertical)
TEMA={'persona5':(persona5,30,24,1,6,4),'persona3':(persona3,26,24,4,6,4),'naruto':(naruto,26,26,5,8,4),
      'caelestia':(caelestia('caelestia'),20,20,7,12,7),'caelestia-oscuro':(caelestia('caelestia-oscuro'),20,20,7,12,7),
      'original':(original,24,22,3,8,4)}

def svg(w,h,cuerpo): return f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">{cuerpo}</svg>\n'

def bloque(w,h,sep,pw,ph):
    return (f'{INI}\nwindow.button.width: {w}\nwindow.button.height: {h}\nwindow.button.spacing: {sep}\n'
            f'window.titlebar.padding.width: {pw}\nwindow.titlebar.padding.height: {ph}\n'
            f'window.button.hover.bg.color: #00000000\n{FIN}\n')   # las imágenes _hover ya traen su efecto

def themerc(ruta,txt):
    """Quita el bloque anterior (si lo hay) y pone el nuevo al final: en labwc gana la última asignación."""
    t=open(ruta).read() if os.path.exists(ruta) else ''
    t=re.sub(rf'\n?{re.escape(INI)}.*?{re.escape(FIN)}\n?','\n',t,flags=re.S).rstrip('\n')
    tmp=ruta+'.nuevo'; open(tmp,'w').write(t+'\n'+txt); os.replace(tmp,ruta)

def perfil(p):
    D=TEMAS+f'Escritorio-{p}/tessel-wc/'
    if p not in TEMA: return print(f'{p}: sin diseño de botones')
    if not os.path.exists(D+'themerc'): return print(f'{p}: falta {D}themerc (ejecuta antes perfiles.py)')
    dib,w,h,sep,pw,ph=TEMA[p]; n=0
    for nombre in NOMBRES:
        for hover in ('','_hover'):
            for foco in ('active','inactive'):
                estado='hover' if hover else foco
                if hover and foco=='inactive': estado='hover'   # labwc también resalta en ventanas sin foco
                base=f'{nombre}{hover}-{foco}'
                for ext in ('.png','.xbm'):            # que no quede una imagen vieja con más prioridad
                    if os.path.exists(D+base+ext): os.remove(D+base+ext)
                open(D+base+'.svg','w').write(svg(w,h,dib(nombre,estado))); n+=1
    themerc(D+'themerc',bloque(w,h,sep,pw,ph))
    print(f'{p}: {n} botones {w}x{h} en {D}')

if __name__=='__main__':
    for p in sys.argv[1:] or sorted(x[len('Escritorio-'):] for x in os.listdir(TEMAS) if x.startswith('Escritorio-')): perfil(p)
