#!/usr/bin/env python3
"""Genera e instala el tema Naruto: pergamino, ventanas, cursor kunai, Konsole, splash."""
import os, sys, math, json
sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'..'))
from comun import *
ORG,INK,PAP,PAP2,NAVY,STEEL,WOOD,RED,LEAF,CRM='#ff7a00','#241a12','#efe0bd','#dcc896','#1d3557','#c3cad0','#6b3a1e','#c8202f','#5f8f3e','#f7ecd2'

# ---------------------------------------------------------------- colores
def cs(bg,alt,fg,ina,act=ORG,link='#e8862a',pos='#7fb35a'):
    d=dict(BackgroundNormal=bg,BackgroundAlternate=alt,DecorationFocus=ORG,DecorationHover='#ff9a3c',ForegroundNormal=fg,ForegroundInactive=ina,
      ForegroundActive=act,ForegroundLink=link,ForegroundVisited='#b08968',ForegroundNegative='#e5484d',ForegroundNeutral='#f2b632',ForegroundPositive=pos)
    return '\n'.join(f'{k}={rgb(v)}' for k,v in d.items())
EFFECTS='[ColorEffects:Disabled]\nColor=56,56,56\nColorAmount=0\nColorEffect=0\nContrastAmount=0.65\nContrastEffect=1\nIntensityAmount=0.1\nIntensityEffect=2\n\n[ColorEffects:Inactive]\nChangeSelectionColor=false\nEnable=false\n\n'
def scheme(groups,wm): return EFFECTS+''.join(f'[Colors:{k}]\n{v}\n\n' for k,v in groups.items())+f'[General]\nColorScheme=Naruto\nName=Naruto\nshadeSortColumn=true\n\n[KDE]\ncontrast=6\n\n[WM]\n{wm}\n'
sel=cs('#d85f00','#b54f00','#fff6e4','#ffe0bd','#ffffff','#ffffff')
WM=f'activeBackground={rgb(NAVY)}\nactiveBlend={rgb(ORG)}\nactiveForeground={rgb(CRM)}\ninactiveBackground=38,32,27\ninactiveBlend=38,32,27\ninactiveForeground=150,138,120'
# aplicaciones: tinta oscura y naranja
d=lambda a,b:cs(a,b,CRM,'#a5967c')
w(S+'/color-schemes/Naruto.colors',scheme({'Window':d('#211a15','#2b221b'),'View':d('#181310','#211a15'),'Button':d('#332820','#423329'),'Selection':sel,'Tooltip':d('#181310','#2b221b'),'Complementary':d('#181310','#211a15'),'Header':d('#1a2a42','#22334d')},WM))
# Plasma: pergamino con letra de tinta
l=lambda a,b:cs(a,b,INK,'#7a6448','#b54f00','#a8480a','#3f7a2a')
D=S+'/plasma/desktoptheme/Naruto/'
w(D+'colors',scheme({'Window':l(PAP,PAP2),'View':l(CRM,PAP),'Button':l(PAP2,'#cdb880'),'Selection':sel,'Tooltip':l(CRM,PAP),'Complementary':d('#211a15','#2b221b'),'Header':l(PAP,PAP2)},WM))
w(D+'metadata.json',json.dumps({"KPlugin":{"Id":"Naruto","Name":"Naruto","Authors":[{"Name":"Selector de escritorios"}],"License":"GPL","Version":"1.0"},"X-Plasma-API":"5.0"}))
r=lambda a,b=None,c=None,e=None:(lambda t,ri,bo,le:q(le,t,ri,t,ri,bo,le,bo))(a,a if b is None else b,a if c is None else c,a if e is None else e) # margen arriba, derecha, abajo, izquierda
Hh,W=80,160
# pergamino: varillas de madera arriba y abajo, papel en medio
def scroll(rod=12,over=0):
    k=rod; L=[]
    for y0 in (0,Hh-k):
        for col,a,b in (('#3a1d0e',0,k),(WOOD,1,k-1),('#8f5430',2.5,k*.5),('#a9683e',3.5,k*.34)): L.append((col,1,q(0,y0+a,0,y0+a,0,Hh-y0-b,0,Hh-y0-b)))
        for x in (0,W-7):   # remates de las varillas
            L.append(('#b8862f',1,q(x,y0,W-x-7,y0,W-x-7,Hh-y0-k,x,Hh-y0-k))); L.append(('#e3b75a',1,q(x+2,y0+2,W-x-5,y0+2,W-x-5,Hh-y0-k+4,x+2,Hh-y0-k+4)))
    body=[('#4a2a14',1,q(3,k-1,3,k-1,3,k-1,3,k-1)),(PAP2,1,q(4,k-1,4,k-1,4,k-1,4,k-1)),(PAP,1,q(7,k+2,7,k+2,7,k+2,7,k+2))]
    return body+L
def scroll_h(rod=14):
    """Pergamino desenrollado en horizontal: varillas a izquierda y derecha."""
    k=rod; L=[(PAP2,1,q(k-1,2,k-1,2,k-1,2,k-1,2)),(PAP,1,q(k-1,4,k-1,4,k-1,4,k-1,4)),('#4a2a14',1,q(k-1,2,k-1,2,k-1,Hh-3,k-1,Hh-3)),('#4a2a14',1,q(k-1,Hh-3,k-1,Hh-3,k-1,2,k-1,2))]
    for x0 in (0,W-k):
        for col,a,b in (('#3a1d0e',0,k),(WOOD,1,k-1),('#8f5430',2.5,k*.6),('#a9683e',4,k*.4)): L.append((col,1,q(x0+a,0,W-x0-b,0,W-x0-b,0,x0+a,0)))
        for y in (0,Hh-6): L.append(('#d9a441',1,q(x0+1,y,W-x0-k+1,y,W-x0-k+1,Hh-y-6,x0+1,Hh-y-6)))
    return L
fr=lambda s,p,lay,b,m=None:s.frame(p,lay,b,W=W,Hh=Hh,margins=m)
V3=('','solid/','translucent/')
for f in ('dialogs/background','widgets/background'):
    s=Svg(); fr(s,'',scroll(),(16,18,16,18),(18,22,18,22)); s.save(*[D+x+f+'.svgz' for x in V3])
# en los globos el papel deja ver un poco lo de detrás
s=Svg(); fr(s,'',[(c,.86 if c in (PAP,PAP2) else a,qq) for c,a,qq in scroll()],(16,18,16,18),(18,22,18,22)); s.save(*[D+x+'dialogs/background.svgz' for x in ('','translucent/')])
s=Svg(); fr(s,'',scroll(),(16,18,16,18),(18,22,18,22)); s.save(D+'widgets/translucentbackground.svgz')
s=Svg(); fr(s,'',[('#4a2a14',1,r(0)),(CRM,1,r(2)),(PAP2,1,r(3)),(CRM,1,r(4))],(8,8,8,8),(10,8,10,8)); s.save(*[D+x+'widgets/tooltip.svgz' for x in V3])
# paneles: el papel corre en horizontal (arriba/abajo) o en vertical (lados)
s=Svg(); hz,vt=scroll_h(),scroll(14)
for p in ('','north','south'): fr(s,p,hz,(20,8,20,8),(20,4,20,4))
for p in ('west','east'): fr(s,p,vt,(16,20,16,20),(6,20,6,20))
s.save(*[D+x+'widgets/panel-background.svgz' for x in V3])
B=(6,6,6,6); M=(4,4,4,4); s=Svg()
for n,lay in (('normal',[]),('minimized',[]),('hover',[(ORG,.30,r(1))]),('focus',[('#b54f00',1,r(1)),('#ff9a3c',1,r(3))]),('attention',[(RED,.8,r(1))]),('progress',[(LEAF,.5,r(1))])): fr(s,n,lay,B,M)
for e in ('north','south','east','west'):
    for n,lay in (('normal',[]),('minimized',[]),('hover',[(ORG,.30,r(1))]),('focus',[('#b54f00',1,r(1)),('#ff9a3c',1,r(3))]),('attention',[(RED,.8,r(1))])): fr(s,e+'-'+n,lay,B,M)
s.save(D+'widgets/tasks.svgz')
s=Svg()
for n,lay in (('normal',[]),('hover',[(ORG,.28,r(0))]),('selected',[('#b54f00',.9,r(0)),('#ffb066',1,r(1.5))]),('selected+hover',[('#b54f00',1,r(0)),('#ffc080',1,r(1.5))])): fr(s,n,lay,B,(6,4,6,4))
s.save(D+'widgets/viewitem.svgz')
s=Svg()
for n,lay in (('normal',[]),('hover',[(ORG,.25,r(0))]),('pressed',[(ORG,.5,r(0))]),('section',[(WOOD,.18,r(0))]),('active',[(ORG,.4,r(0))])): fr(s,n,lay,B,(6,4,6,4))
s.save(D+'widgets/listitem.svgz')
s=Svg()
for n,lay in (('normal',[(WOOD,1,r(0)),(CRM,1,r(1.5))]),('pressed',[(WOOD,1,r(0)),('#ffb066',1,r(1.5))]),('hover',[('#b54f00',1,r(0)),('#ffd9a8',1,r(2))]),('focus',[('#b54f00',1,r(0)),(CRM,1,r(2))]),('toolbutton-hover',[(ORG,.35,r(0))]),('toolbutton-pressed',[(ORG,.6,r(0))]),('toolbutton-focus',[('#b54f00',.8,r(0)),(CRM,1,r(1.5))])): fr(s,n,lay,B,(8,4,8,4))
s.save(D+'widgets/button.svgz')
s=Svg()
for n,c in (('base',WOOD),('hover','#b54f00'),('focus',ORG)): fr(s,n,[(c,1,r(0)),(CRM,1,r(1.5))],B,(6,6,6,6))
s.save(D+'widgets/lineedit.svgz')
s=Svg(); fr(s,'header',[(WOOD,.5,q(0,Hh-2,0,Hh-2,0,0,0,0))],B,(6,6,6,8)); fr(s,'footer',[(WOOD,.5,q(0,0,0,0,0,Hh-2,0,Hh-2))],B,(6,8,6,6)); s.save(D+'widgets/plasmoidheading.svgz')

# ---------------------------------------------------------------- ventanas: cinta de la banda ninja
A=S+'/aurorae/themes/Naruto/'; T=34
def deco(pre,act):
    cloth,line=(NAVY,ORG) if act else ('#2b2520','#5a4c3c'); x=[]
    def cell(n,x0,y0,ww,h,body): x.append(f'<g id="{pre}-{n}"><rect x="{x0}" y="{y0}" width="{ww}" height="{h}" fill="{cloth}"/>{body}</g>')
    bar=lambda x0,ww:f'<rect x="{x0}" y="0" width="{ww}" height="5" fill="#fff" fill-opacity=".07"/><rect x="{x0}" y="{T-7}" width="{ww}" height="1" fill="#000" fill-opacity=".3"/><rect x="{x0}" y="{T-3}" width="{ww}" height="3" fill="{line}"/>'
    cell('topleft',0,0,2,T,bar(0,2)); cell('top',200,0,100,T,bar(200,100)); cell('topright',398,0,2,T,bar(398,2))
    for n,x0 in (('left',0),('right',398)): cell(n,x0,T,2,100,f'<rect x="{x0}" y="{T}" width="2" height="100" fill="{line}"/>')
    cell('center',200,T,100,100,'')
    for n,x0,ww in (('bottomleft',0,2),('bottom',200,100),('bottomright',398,2)): cell(n,x0,T+100,ww,3,f'<rect x="{x0}" y="{T+100}" width="{ww}" height="3" fill="{line}"/>')
    return ''.join(x)
t='<svg xmlns="http://www.w3.org/2000/svg" width="400" height="500" viewBox="0 0 400 500">'+deco('decoration',1)+f'<g transform="translate(0,160)">{deco("decoration-inactive",0)}</g>'
for k,(pre,c,e) in enumerate((('decoration-maximized',NAVY,ORG),('decoration-maximized-inactive','#2b2520','#5a4c3c'))):
    t+=f'<g id="{pre}-center" transform="translate(0,{330+k*60})"><rect width="400" height="{T}" fill="{c}"/><rect y="{T-2}" width="400" height="2" fill="{e}"/></g>'
t+=''.join(f'<rect id="{p}hint-stretch-borders" x="{420+i*9}" width="4" height="4" fill="#f0f"/>' for i,p in enumerate(('','decoration-','decoration-inactive-','decoration-maximized-','decoration-maximized-inactive-')))
w(A+'decoration.svg',t+'</svg>')
def button(name,glyph,hot):
    """Placa de acero con remaches, como la de la banda."""
    t='<svg xmlns="http://www.w3.org/2000/svg" width="200" height="50" viewBox="0 0 200 50">'
    for k,(st,bg,fg) in enumerate((('active',STEEL,INK),('inactive','#5d564d','#2b2520'),('hover',hot,'#fff8e8'),('pressed',INK,hot),('deactivated','#443d35','#2b2520'))):
        t+=f'<g id="{st}-center" transform="translate({k*30},0)"><rect width="24" height="24" fill="#000" fill-opacity="0"/><rect x="1" y="1" width="22" height="22" rx="5" fill="#0d1726"/><rect x="2" y="2" width="20" height="20" rx="4" fill="{bg}"/><rect x="3" y="3" width="18" height="8" rx="3" fill="#fff" fill-opacity=".22"/>{glyph(fg)}</g>'
    w(A+name+'.svg',t+'</svg>')
pt=lambda R,a:(12+R*math.cos(a),12+R*math.sin(a))
def shuriken(f):
    P=' '.join('%.2f,%.2f'%pt(8.6 if i%2==0 else 3,math.pi/4+i*math.pi/4) for i in range(8))
    return f'<path fill-rule="evenodd" fill="{f}" d="M{P} Z M13.8,12 a1.8,1.8 0 1,0 -3.6,0 a1.8,1.8 0 1,0 3.6,0 Z"/>'
def spiral(f,R=7,turns=2.2):
    P=' '.join('%.2f,%.2f'%pt(R*i/60,i/60*turns*2*math.pi) for i in range(61))
    return f'<path d="M{P}" fill="none" stroke="{f}" stroke-width="2" stroke-linecap="round"/>'
button('close',shuriken,RED); button('maximize',spiral,ORG); button('restore',lambda f:spiral(f,5.5,1.6),ORG)
button('minimize',lambda f:f'<polygon points="4,12 11,8.500 13,11 13,13 11,15.500" fill="{f}"/><rect x="13" y="11.200" width="4" height="1.600" fill="{f}"/><circle cx="18.500" cy="12" r="1.600" fill="none" stroke="{f}" stroke-width="1.200"/>',LEAF)
button('keepabove',lambda f:f'<polygon points="12,6 18,17 6,17" fill="{f}"/>',ORG); button('keepbelow',lambda f:f'<polygon points="12,18 18,7 6,7" fill="{f}"/>',ORG); button('alldesktops',lambda f:f'<circle cx="12" cy="12" r="4" fill="{f}"/>',ORG)
w(A+'metadata.desktop','[Desktop Entry]\nName=Naruto\nX-KDE-PluginInfo-Name=Naruto\nX-KDE-PluginInfo-Version=1.0\nX-KDE-PluginInfo-License=GPL\n')
w(A+'metadata.json',json.dumps({"KPlugin":{"Id":"Naruto","Name":"Naruto","License":"GPL"}}))
rc=open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'../persona5/gen.py')).read().split("w(A+'Persona5rc',f'''")[1].split("''')")[0]
w(A+'Narutorc',rc.replace('246,244,239,255','247,236,210,255').replace('140,135,130,255','150,138,120,255'))

# ---------------------------------------------------------------- cursor: kunai
def col(x,h): x.set_source_rgb(*[int(h[i:i+2],16)/255 for i in (1,3,5)])
def kunai(c1,c2,edge):
    def f(x):
        x.set_line_join(cairo.LINE_JOIN_ROUND); x.set_line_cap(cairo.LINE_CAP_ROUND)
        def blade(): x.new_path(); [x.line_to(a,b) for a,b in ((1.5,1.5),(16,7.5),(15,15),(7.5,16))]; x.close_path()
        def full(): x.move_to(14.5,14.5); x.line_to(23,23)
        for c,lw in ((edge,6.4),('#f4ead2',3.6)): full(); col(x,c); x.set_line_width(lw); x.stroke()
        x.set_line_width(.9); col(x,'#8a6b3f')
        for k in range(4): a=16.5+k*2; x.move_to(a-1.6,a+1.2); x.line_to(a+1.2,a-1.6); x.stroke()
        for c,lw in ((edge,4.6),(c2,2)): x.new_path(); x.arc(27,27,3.6,0,7); col(x,c); x.set_line_width(lw); x.stroke()
        blade(); col(x,edge); x.set_line_width(2.6); x.stroke_preserve(); col(x,c2); x.fill()
        x.new_path(); [x.line_to(a,b) for a,b in ((1.5,1.5),(16,7.5),(12,12))]; x.close_path(); col(x,c1); x.fill()
    return f
cursor_theme('Naruto-cursors','Naruto',xcursor(kunai('#5c6670','#2c3238','#fff4dc'),(2,2)),xcursor(kunai('#ff9a3c','#e05e00','#241a12'),(2,2)))

# ---------------------------------------------------------------- Konsole y splash
sec=lambda n,h:f'[{n}]\nColor={rgb(h)}\n\n'
pal=['#1b1512','#d7393e','#7fb35a','#f2b632','#4f86c6','#a978c9','#4fb0a5','#f0e2c0']; inten=['#6a5a48','#ff5a5f','#9fd37a','#ffcf5c','#78aeea','#c79be3','#74d1c5','#fff6e0']
k=sec('Background','#16110e')+sec('BackgroundIntense','#211a15')+sec('Foreground','#f0e2c0')+sec('ForegroundIntense',ORG)
for i in range(8): k+=sec(f'Color{i}',pal[i])+sec(f'Color{i}Intense',inten[i])
w(S+'/konsole/Naruto.colorscheme',k+'[General]\nDescription=Naruto\nOpacity=0.92\nBlur=true\n')
w(S+'/konsole/Naruto.profile','[Appearance]\nColorScheme=Naruto\n\n[General]\nName=Naruto\nParent=FALLBACK/\n')
L=S+'/plasma/look-and-feel/Naruto/'
w(L+'metadata.json',json.dumps({"KPackageStructure":"Plasma/LookAndFeel","KPlugin":{"Id":"Naruto","Name":"Naruto","Authors":[{"Name":"Selector de escritorios"}],"License":"GPL","Version":"1.0"},"X-Plasma-APIVersion":"2"}))
w(L+'contents/defaults','[kdeglobals][General]\nColorScheme=Naruto\n\n[plasmarc][Theme]\nname=Naruto\n\n[kcminputrc][Mouse]\ncursorTheme=Naruto-cursors\n\n[kwinrc][org.kde.kdecoration2]\nlibrary=org.kde.kwin.aurorae.v2\ntheme=__aurorae__svg__Naruto\n\n[KSplash]\nTheme=Naruto\n')
w(L+'contents/splash/Splash.qml','''import QtQuick
Rectangle {
    id: root
    property int stage
    color: "#ff7a00"
    Canvas {
        id: c
        anchors.centerIn: parent; width: root.height*0.6; height: width
        onPaint: {
            const g = getContext("2d"), r = width/2; g.reset(); g.lineCap = "round"
            g.fillStyle = "#f7ecd2"; g.beginPath(); g.arc(r, r, r, 0, 7); g.fill()
            g.strokeStyle = "#c8202f"; g.lineWidth = r*0.13; g.beginPath()
            for (let i = 0; i <= 300; i++) { const a = i/300*Math.PI*7, q = r*0.86*i/300; g.lineTo(r+q*Math.cos(a), r+q*Math.sin(a)) }
            g.stroke()
        }
        RotationAnimator on rotation { from: 0; to: 360; duration: 2600; loops: Animation.Infinite }
    }
    Text { anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: root.height*0.05 } text: ["忍", "忍", "忍法", "忍法", "忍法 起動", "忍法 起動", "準備完了"][Math.min(6, root.stage)]; font.family: "Yuji Boku"; font.pixelSize: root.height*0.07; color: "#241a12" }
}
''')
print('tema Naruto ok')
