#!/usr/bin/env python3
"""Genera e instala los temas Caelestia (cristal claro) y Caelestia-Oscuro (cristal negro)."""
import os, sys, json, cairo
sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'..'))
from comun import *

def hx(h): return [int(h[i:i+2],16) for i in (1,3,5)]
def mix(a,b,t): return '#%02x%02x%02x'%tuple(round(x+(y-x)*t) for x,y in zip(hx(a),hx(b)))

# ---------------------------------------------------------------- marcos redondeados en 9 piezas
W,Hh=160,160
class Vidrio(Svg):
    def marco(s,prefix,capas,b,margenes=None):
        """capas: (color, opacidad, hundido, radio, grosor del borde o 0 si es relleno)."""
        pre=prefix+'-' if prefix else ''; c=b
        xs,ys=[0,c,W-c,W],[0,c,Hh-c,Hh]
        nm=[['topleft','top','topright'],['left','center','right'],['bottomleft','bottom','bottomright']]
        giro={(0,0):(1,1),(2,0):(-1,1),(0,2):(1,-1),(2,2):(-1,-1)}
        for j in range(3):
            for i in range(3):
                x0,x1,y0,y1=xs[i],xs[i+1],ys[j],ys[j+1]
                g=f'<g id="{pre}{nm[j][i]}" transform="translate(0,{s.y})"><rect x="{x0}" y="{y0}" width="{x1-x0}" height="{y1-y0}" fill="#000" fill-opacity="0"/>'
                for col,op,n,r,lw in capas:
                    n2=n+lw/2; k=min(r,c-n2)
                    if (i,j) in giro:
                        sx,sy=giro[i,j]; X=lambda v:(v if sx>0 else W-v); Y=lambda v:(v if sy>0 else Hh-v)
                        sw=1 if sx*sy>0 else 0
                        arco=f'L{X(n2)},{Y(n2+k)} A{k},{k} 0 0 {sw} {X(n2+k)},{Y(n2)}'
                        if lw: g+=f'<path d="M{X(n2)},{Y(c)} {arco} L{X(c)},{Y(n2)}" fill="none" stroke="{col}" stroke-opacity="{op}" stroke-width="{lw}"/>'
                        else: g+=f'<path d="M{X(n)},{Y(c)} {arco} L{X(c)},{Y(n)} L{X(c)},{Y(c)} Z" fill="{col}" fill-opacity="{op}"/>'
                    else:
                        a0=x0+(n if i==0 else 0); a1=x1-(n if i==2 else 0); b0=y0+(n if j==0 else 0); b1=y1-(n if j==2 else 0)
                        if lw:
                            if i==0: a1=a0+lw
                            elif i==2: a0=a1-lw
                            elif j==0: b1=b0+lw
                            elif j==2: b0=b1-lw
                            else: continue
                        g+=f'<rect x="{a0}" y="{b0}" width="{a1-a0}" height="{b1-b0}" fill="{col}" fill-opacity="{op}"/>'
                s.b.append(g+'</g>')
        if margenes:
            for n,m in zip(('left','top','right','bottom'),margenes): s.b.append(f'<rect id="{pre}hint-{n}-margin" x="{W+20}" y="{s.y}" width="{m}" height="{m}" fill="#f0f"/>')
        s.y+=Hh+20

EFFECTS='[ColorEffects:Disabled]\nColor=56,56,56\nColorAmount=0\nColorEffect=0\nContrastAmount=0.65\nContrastEffect=1\nIntensityAmount=0.1\nIntensityEffect=2\n\n[ColorEffects:Inactive]\nChangeSelectionColor=false\nEnable=false\n\n'
def tema(N,p):
    ac,tx=p['acento'],p['texto']
    def cs(bg,alt,fg=tx,ina=p['suave']):
        d=dict(BackgroundNormal=bg,BackgroundAlternate=alt,DecorationFocus=ac,DecorationHover=mix(ac,tx,.2),ForegroundNormal=fg,ForegroundInactive=ina,ForegroundActive=ac,
          ForegroundLink=p['cian'],ForegroundVisited=p['rosa'],ForegroundNegative=p['rojo'],ForegroundNeutral=p['ambar'],ForegroundPositive=p['verde'])
        return '\n'.join(f'{k}={rgb(v)}' for k,v in d.items())
    G={'Window':cs(p['f1'],p['f2']),'View':cs(p['f0'],p['f1']),'Button':cs(p['f2'],p['f3']),'Selection':cs(p['sel'],p['sel'],p['sobresel'],p['sobresel']),
       'Tooltip':cs(p['f0'],p['f1']),'Complementary':cs('#0b0b0f','#141419','#e9e6f2','#9794a6'),'Header':cs(p['f1'],p['f2'])}
    WM=f"activeBackground={rgb(p['f1'])}\nactiveBlend={rgb(ac)}\nactiveForeground={rgb(tx)}\ninactiveBackground={rgb(p['f1'])}\ninactiveBlend={rgb(p['f1'])}\ninactiveForeground={rgb(p['suave'])}"
    w(S+f'/color-schemes/{N}.colors',EFFECTS+''.join(f'[Colors:{k}]\n{v}\n\n' for k,v in G.items())+f'[General]\nColorScheme={N}\nName={p["nombre"]}\nshadeSortColumn=true\n\n[KDE]\ncontrast=4\n\n[WM]\n{WM}\n')
    # ------------------------------------------------ Plasma (toma los colores del esquema)
    D=S+f'/plasma/desktoptheme/{N}/'
    w(D+'metadata.json',json.dumps({"KPlugin":{"Id":N,"Name":p['nombre'],"Authors":[{"Name":"Selector de escritorios"}],"License":"GPL","Version":"1.0"},"X-Plasma-API":"5.0"}))
    w(D+'plasmarc',f'[AdaptiveTransparency]\nenabled=true\n\n[BlurBehindEffect]\nenabled=true\n\n[ContrastEffect]\nenabled=true\ncontrast={p["contraste"]}\nintensity={p["intensidad"]}\nsaturation=1.6\n')
    V,R,A=p['vidrio'],p['canto'],p['alfa']
    cuerpo=lambda a,r:[(V,a,0,r,0),(R,p['brillo'],0,r,1),(R,p['brillo']*.35,1,r-1,1)]
    def guarda(f,hace):
        for x,a in (('',A),('solid/',.97),('translucent/',A)): s=Vidrio(); hace(s,a); s.save(D+x+f+'.svgz')
    guarda('dialogs/background',lambda s,a:s.marco('',cuerpo(a,22),26,(14,14,14,14)))
    guarda('widgets/background',lambda s,a:s.marco('',cuerpo(a,22),26,(14,14,14,14)))
    guarda('widgets/tooltip',lambda s,a:s.marco('',cuerpo(max(a,.8),14),18,(10,8,10,8)))
    s=Vidrio(); s.marco('',cuerpo(A*.8,22),26,(14,14,14,14)); s.save(D+'widgets/translucentbackground.svgz')
    def panel(s,a):
        for q_ in ('','north','south'): s.marco(q_,cuerpo(a,22),26,(8,5,8,5))
        for q_ in ('west','east'): s.marco(q_,[(V,a,0,22,0)],26,(5,8,5,8)) # sin borde: se funde con el marco de la pantalla
    guarda('widgets/panel-background',panel)
    capa=lambda c,a,r=10,n=0:(c,a,n,r,0)
    def juego(f,lista,b=14,m=(6,5,6,5),prefijos=('',)):
        s=Vidrio()
        for e in prefijos:
            for n,l in lista: s.marco(e+n,l,b,m)
        s.save(D+f+'.svgz')
    tareas=[('normal',[]),('minimized',[]),('hover',[capa(tx,.12,12,3)]),('focus',[capa(ac,.34,12,3)]),('attention',[capa(p['rosa'],.45,12,3)]),('progress',[capa(p['cian'],.4,12,3)])]
    juego('widgets/tasks',tareas,16,(5,5,5,5),('','north-','south-','east-','west-'))
    juego('widgets/viewitem',[('normal',[]),('hover',[capa(tx,.1)]),('selected',[capa(ac,.3),(ac,.55,0,10,1)]),('selected+hover',[capa(ac,.4),(ac,.7,0,10,1)])])
    juego('widgets/listitem',[('normal',[]),('hover',[capa(tx,.1)]),('pressed',[capa(ac,.4)]),('section',[capa(tx,.06)]),('active',[capa(ac,.28)])])
    juego('widgets/button',[('normal',[capa(tx,.09),(R,p['brillo']*.6,0,10,1)]),('pressed',[capa(ac,.45)]),('hover',[capa(tx,.16),(ac,.7,0,10,1)]),('focus',[(ac,.9,0,10,1.5)]),
      ('toolbutton-hover',[capa(tx,.12)]),('toolbutton-pressed',[capa(ac,.4)]),('toolbutton-focus',[(ac,.8,0,10,1.5)])],14,(8,5,8,5))
    juego('widgets/lineedit',[('base',[capa(tx,.07),(R,p['brillo']*.6,0,10,1)]),('hover',[(ac,.6,0,10,1)]),('focus',[(ac,.95,0,10,1.5)])],14,(8,6,8,6))
    juego('widgets/plasmoidheading',[('header',[]),('footer',[])],14,(6,6,6,6))
    # ------------------------------------------------ ventanas
    AU=S+f'/aurorae/themes/{N}/'; T,rd=32,14
    def deco(pre,a,linea):
        c,x=p['barra'],[]
        cel=lambda n,x0,y0,ww,h,body:x.append(f'<g id="{pre}-{n}"><rect x="{x0}" y="{y0}" width="{ww}" height="{h}" fill="#000" fill-opacity="0"/>{body}</g>')
        cel('topleft',0,0,rd,T,f'<path d="M0,{T} L0,{rd} A{rd},{rd} 0 0 1 {rd},0 L{rd},{T} Z" fill="{c}" fill-opacity="{a}"/><path d="M.5,{T} L.5,{rd} A{rd-.5},{rd-.5} 0 0 1 {rd},.5" fill="none" stroke="{R}" stroke-opacity="{linea}"/>')
        cel('top',100,0,100,T,f'<rect x="100" width="100" height="{T}" fill="{c}" fill-opacity="{a}"/><rect x="100" width="100" height="1" fill="{R}" fill-opacity="{linea}"/>')
        q0=300; cel('topright',q0,0,rd,T,f'<path d="M{q0+rd},{T} L{q0+rd},{rd} A{rd},{rd} 0 0 0 {q0},0 L{q0},{T} Z" fill="{c}" fill-opacity="{a}"/><path d="M{q0+rd-.5},{T} L{q0+rd-.5},{rd} A{rd-.5},{rd-.5} 0 0 0 {q0},.5" fill="none" stroke="{R}" stroke-opacity="{linea}"/>')
        for n,x0 in (('left',0),('right',q0+rd-1)): cel(n,x0,T,1,100,f'<rect x="{x0}" y="{T}" width="1" height="100" fill="{R}" fill-opacity="{linea}"/>')
        cel('center',100,T,100,100,'')
        for n,x0,ww in (('bottomleft',0,1),('bottom',100,100),('bottomright',q0+rd-1,1)): cel(n,x0,T+100,ww,1,f'<rect x="{x0}" y="{T+100}" width="{ww}" height="1" fill="{R}" fill-opacity="{linea}"/>')
        return ''.join(x)
    t='<svg xmlns="http://www.w3.org/2000/svg" width="500" height="500" viewBox="0 0 500 500">'+deco('decoration',p['abarra'],p['brillo'])+f'<g transform="translate(0,160)">{deco("decoration-inactive",p["abarra"]*.8,p["brillo"]*.5)}</g>'
    for k,pre in enumerate(('decoration-maximized','decoration-maximized-inactive')): t+=f'<g id="{pre}-center" transform="translate(0,{330+k*60})"><rect width="400" height="{T}" fill="{p["barra"]}" fill-opacity="{p["abarra"]}"/></g>'
    t+=''.join(f'<rect id="{q_}hint-stretch-borders" x="{420+i*9}" width="4" height="4" fill="#f0f"/>' for i,q_ in enumerate(('','decoration-','decoration-inactive-','decoration-maximized-','decoration-maximized-inactive-')))
    w(AU+'decoration.svg',t+'</svg>')
    def boton(nombre,col,signo):
        t='<svg xmlns="http://www.w3.org/2000/svg" width="200" height="50" viewBox="0 0 200 50">'
        for k,(st,c,a,g) in enumerate((('active',col,.95,0),('inactive',tx,.22,0),('hover',col,1,1),('pressed',mix(col,'#000000',.25),1,1),('deactivated',tx,.1,0))):
            t+=f'<g id="{st}-center" transform="translate({k*30},0)"><rect width="24" height="24" fill="#000" fill-opacity="0"/><circle cx="12" cy="12" r="7" fill="{c}" fill-opacity="{a}"/><circle cx="12" cy="12" r="6.500" fill="none" stroke="#fff" stroke-opacity=".28"/>'+(f'<path d="{signo}" fill="none" stroke="#101018" stroke-width="1.500" stroke-linecap="round" stroke-linejoin="round"/>' if g else '')+'</g>'
        w(AU+nombre+'.svg',t+'</svg>')
    boton('close',p['rosa'],'M9.500,9.500 L14.500,14.500 M14.500,9.500 L9.500,14.500'); boton('maximize',p['cian'],'M9.500,14 L12,10 L14.500,14 Z'); boton('restore',p['cian'],'M9.500,10 L12,14 L14.500,10 Z'); boton('minimize',p['lila'],'M9,12 L15,12')
    boton('keepabove',p['verde'],'M9,13.500 L12,10 L15,13.500'); boton('keepbelow',p['verde'],'M9,10.500 L12,14 L15,10.500'); boton('alldesktops',p['ambar'],'M12,11 L12,13')
    w(AU+'metadata.desktop',f'[Desktop Entry]\nName={p["nombre"]}\nX-KDE-PluginInfo-Name={N}\nX-KDE-PluginInfo-Version=1.0\nX-KDE-PluginInfo-License=GPL\n')
    w(AU+'metadata.json',json.dumps({"KPlugin":{"Id":N,"Name":p['nombre'],"License":"GPL"}}))
    rc=open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'../persona5/gen.py')).read().split("w(A+'Persona5rc',f'''")[1].split("''')")[0]
    for a,b in (('246,244,239,255',rgb(tx)+',255'),('140,135,130,255',rgb(p['suave'])+',255'),('BorderLeft=2','BorderLeft=1'),('BorderRight=2','BorderRight=1'),('BorderBottom=3','BorderBottom=1')): rc=rc.replace(a,b)
    w(AU+N+'rc',rc.replace('TitleEdgeBottom=6','TitleEdgeBottom=4').replace('TitleEdgeBottomMaximized=6','TitleEdgeBottomMaximized=4'))
    # ------------------------------------------------ cursor: flecha de cristal redondeada
    def flecha(c1,c2,borde):
        def f(x):
            P=((3,3),(3,24.5),(9,19),(19.5,18.5)); col=lambda h,a=1:x.set_source_rgba(*[v/255 for v in hx(h)],a)
            def ruta(): x.new_path(); [x.line_to(*q_) for q_ in P]; x.close_path()
            x.set_line_join(cairo.LINE_JOIN_ROUND); ruta(); col('#000000',.3); x.set_line_width(5.4); x.stroke_preserve(); x.fill()
            ruta(); col(borde); x.set_line_width(4); x.stroke()
            g=cairo.LinearGradient(3,3,16,24); g.add_color_stop_rgb(0,*[v/255 for v in hx(c1)]); g.add_color_stop_rgb(1,*[v/255 for v in hx(c2)])
            ruta(); x.set_source(g); x.set_line_width(1.8); x.stroke_preserve(); x.fill()
        return f
    cursor_theme(N+'-cursors',p['nombre'],xcursor(flecha(*p['cursor']),(2,2)),xcursor(flecha(p['lila'],p['cian'],p['cursor'][2]),(2,2)))
    # ------------------------------------------------ Konsole y pantalla de carga
    sec=lambda n,h:f'[{n}]\nColor={rgb(h)}\n\n'
    k=sec('Background',p['consola'])+sec('BackgroundIntense',p['f2'])+sec('Foreground',tx)+sec('ForegroundIntense',ac)
    for i,h in enumerate((p['ansi0'],p['rojo'],p['verde'],p['ambar'],p['lila'],p['rosa'],p['cian'],p['ansi7'])): k+=sec(f'Color{i}',h)+sec(f'Color{i}Intense',mix(h,tx,.28))
    w(S+f'/konsole/{N}.colorscheme',k+f'[General]\nDescription={p["nombre"]}\nOpacity={p["aconsola"]}\nBlur=true\n')
    w(S+f'/konsole/{N}.profile',f'[Appearance]\nColorScheme={N}\n\n[General]\nName={N}\nParent=FALLBACK/\n')
    L=S+f'/plasma/look-and-feel/{N}/'
    w(L+'metadata.json',json.dumps({"KPackageStructure":"Plasma/LookAndFeel","KPlugin":{"Id":N,"Name":p['nombre'],"Authors":[{"Name":"Selector de escritorios"}],"License":"GPL","Version":"1.0"},"X-Plasma-APIVersion":"2"}))
    w(L+'contents/defaults',f'[kdeglobals][General]\nColorScheme={N}\n\n[plasmarc][Theme]\nname={N}\n\n[kcminputrc][Mouse]\ncursorTheme={N}-cursors\n\n[kwinrc][org.kde.kdecoration2]\nlibrary=org.kde.kwin.aurorae.v2\ntheme=__aurorae__svg__{N}\n\n[KSplash]\nTheme={N}\n')
    w(L+'contents/splash/Splash.qml','''import QtQuick
Rectangle {
    id: root
    property int stage
    gradient: Gradient { GradientStop { position: 0; color: "%s" } GradientStop { position: 1; color: "%s" } }
    Item { anchors.centerIn: parent; width: root.height*0.2; height: width
        Repeater { model: 3
            Rectangle { id: c; required property int index; anchors.centerIn: parent; width: parent.width*(0.5+index*0.22); height: width; radius: width*0.3; color: "transparent"; border.width: 3; border.color: ["%s", "%s", "%s"][index]; opacity: 0.85
                RotationAnimator on rotation { from: c.index%%2 ? 360 : 0; to: c.index%%2 ? 0 : 360; duration: 5200+c.index*1800; loops: Animation.Infinite } } } }
    Rectangle { anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: root.height*0.14 } width: root.width*0.16; height: 6; radius: 3; color: "#30808090"
        Rectangle { height: 6; radius: 3; color: "%s"; width: parent.width*Math.min(1, root.stage/6); Behavior on width { NumberAnimation { duration: 400; easing.type: Easing.OutCubic } } } }
}
'''%(p['f0'],p['f2'],p['lila'],p['cian'],p['rosa'],ac))
    print('tema',N,'ok')

tema('Caelestia',dict(nombre='Caelestia',texto='#1d2033',suave='#5d6380',acento='#4b5bd6',cian='#157f9c',rosa='#c2558f',lila='#7d6fe0',rojo='#cf3b52',ambar='#a86a00',verde='#26865a',
  f0='#fafbff',f1='#eef1fc',f2='#e1e6f7',f3='#d3daf0',sel='#4b5bd6',sobresel='#ffffff',vidrio='#eef2ff',canto='#ffffff',alfa=.58,brillo=.75,contraste=.25,intensidad=1.15,
  barra='#eef2ff',abarra=.86,cursor=('#ffffff','#dfe6ff','#39406b'),consola='#f2f5ff',aconsola=.8,ansi0='#2a2e45',ansi7='#8087a5'))
tema('Caelestia-Oscuro',dict(nombre='Caelestia oscuro',texto='#ece9f4',suave='#8f8c9e',acento='#b9b4ff',cian='#84dcec',rosa='#f3a6cf',lila='#b9b4ff',rojo='#ff7a8c',ambar='#f5cf86',verde='#8fe0b0',
  f0='#060608',f1='#0c0c10',f2='#17171d',f3='#24242d',sel='#4a4590',sobresel='#ffffff',vidrio='#050507',canto='#ffffff',alfa=.66,brillo=.16,contraste=.2,intensidad=.8,
  barra='#08080b',abarra=.88,cursor=('#23232c','#050507','#f2f0fa'),consola='#050507',aconsola=.72,ansi0='#1b1b22',ansi7='#d8d5e2'))
