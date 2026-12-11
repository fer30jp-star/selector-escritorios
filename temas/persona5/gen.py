#!/usr/bin/env python3
"""Genera e instala el tema Persona 5: colores, tema Plasma, ventanas, cursor, splash, Konsole."""
import os, re, gzip, struct, json, math, cairo
H=os.path.expanduser('~'); S=H+'/.local/share'
RED,BLK,WHT,GLD='#e60012','#0b0b0b','#f6f4ef','#ffcf3f'
def w(p,t):
    os.makedirs(os.path.dirname(p),exist_ok=True)
    open(p,'w').write(t)

# ---------------------------------------------------------------- colores
def rgb(h): return ','.join(str(int(h[i:i+2],16)) for i in (1,3,5))
def cs(bg,alt,fg=WHT,ina='#9a9590',act='#ff4a58',link='#ff5a66'):
    d=dict(BackgroundNormal=bg,BackgroundAlternate=alt,DecorationFocus=RED,DecorationHover='#ff1f3d',ForegroundNormal=fg,
      ForegroundInactive=ina,ForegroundActive=act,ForegroundLink=link,ForegroundVisited='#c98a8f',ForegroundNegative='#ff4a58',
      ForegroundNeutral=GLD,ForegroundPositive='#7bd88f')
    return '\n'.join(f'{k}={rgb(v)}' for k,v in d.items())
sel=cs(RED,'#b3000f',WHT,'#ffd0d4',WHT,WHT)
groups={'Window':cs('#101010','#191919'),'View':cs(BLK,'#151515'),'Button':cs('#1d1d1d','#2a2a2a'),'Selection':sel,
 'Tooltip':cs(BLK,'#191919'),'Complementary':cs(BLK,'#191919'),'Header':cs('#0d0d0d','#151515')}
c='''[ColorEffects:Disabled]
Color=56,56,56
ColorAmount=0
ColorEffect=0
ContrastAmount=0.65
ContrastEffect=1
IntensityAmount=0.1
IntensityEffect=2

[ColorEffects:Inactive]
ChangeSelectionColor=false
Enable=false

'''
for k,v in groups.items(): c+=f'[Colors:{k}]\n{v}\n\n'
c+=f'[General]\nColorScheme=Persona5\nName=Persona 5\nshadeSortColumn=true\n\n[KDE]\ncontrast=6\n\n[WM]\nactiveBackground={rgb(BLK)}\nactiveBlend={rgb(RED)}\nactiveForeground={rgb(WHT)}\ninactiveBackground=20,20,20\ninactiveBlend=20,20,20\ninactiveForeground=140,135,130\n'
w(S+'/color-schemes/Persona5.colors',c)

# ---------------------------------------------------------------- SVG en 9 piezas
def clip(poly,x0,y0,x1,y1):
    def cut(p,inside,inter):
        o=[]
        for i in range(len(p)):
            a,b=p[i-1],p[i]
            if inside(b):
                if not inside(a): o.append(inter(a,b))
                o.append(b)
            elif inside(a): o.append(inter(a,b))
        return o
    ix=lambda X:lambda a,b:(X,a[1]+(b[1]-a[1])*(X-a[0])/(b[0]-a[0]))
    iy=lambda Y:lambda a,b:(a[0]+(b[0]-a[0])*(Y-a[1])/(b[1]-a[1]),Y)
    for f,g in ((lambda p:p[0]>=x0,ix(x0)),(lambda p:p[0]<=x1,ix(x1)),(lambda p:p[1]>=y0,iy(y0)),(lambda p:p[1]<=y1,iy(y1))):
        if not poly: break
        poly=cut(poly,f,g)
    return poly
class Svg:
    def __init__(s): s.b=[]; s.y=0
    def frame(s,prefix,layers,b,W=120,Hh=60,margins=None):
        """layers: (color, opacidad, [TL,TR,BR,BL]) con desplazamientos hacia dentro."""
        l,t,r,bo=b; pre=prefix+'-' if prefix else ''
        xs=[0,l,W-r,W]; ys=[0,t,Hh-bo,Hh]
        nm=[['topleft','top','topright'],['left','center','right'],['bottomleft','bottom','bottomright']]
        for j in range(3):
            for i in range(3):
                x0,x1,y0,y1=xs[i],xs[i+1],ys[j],ys[j+1]
                if x1<=x0 or y1<=y0: continue
                g=f'<g id="{pre}{nm[j][i]}" transform="translate(0,{s.y})"><rect x="{x0}" y="{y0}" width="{x1-x0}" height="{y1-y0}" fill="#000" fill-opacity="0"/>'
                for col,op,(tl,tr,br,bl) in layers:
                    P=clip([(tl[0],tl[1]),(W-tr[0],tr[1]),(W-br[0],Hh-br[1]),(bl[0],Hh-bl[1])],x0,y0,x1,y1)
                    if len(P)>2: g+=f'<path d="M'+' L'.join(f'{x:.3f},{y:.3f}' for x,y in P)+f' Z" fill="{col}" fill-opacity="{op}"/>'
                s.b.append(g+'</g>')
        if margins:
            for n,m in zip(('left','top','right','bottom'),margins):
                s.b.append(f'<rect id="{pre}hint-{n}-margin" x="{W+20}" y="{s.y}" width="{m}" height="{m}" fill="#f0f"/>')
        s.y+=Hh+20
    def raw(s,x,h): s.b.append(f'<g transform="translate(0,{s.y})">{x}</g>'); s.y+=h+20
    def save(s,*paths):
        s.b+=[f'<rect id="{p}hint-stretch-borders" x="180" y="{6*i}" width="4" height="4" fill="#f0f"/>' for i,p in enumerate(['']+sorted({m+'-' for m in re.findall(r'id="([^"]+)-center"',''.join(s.b))}))]
        t=f'<svg xmlns="http://www.w3.org/2000/svg" width="200" height="{s.y}" viewBox="0 0 200 {s.y}">'+''.join(s.b)+'</svg>'
        for p in paths:
            os.makedirs(os.path.dirname(p),exist_ok=True); gzip.open(p,'wt').write(t)
D=S+'/plasma/desktoptheme/Persona5/'
q=lambda *v:[(v[0],v[1]),(v[2],v[3]),(v[4],v[5]),(v[6],v[7])]
w(D+'metadata.json',json.dumps({"KPlugin":{"Id":"Persona5","Name":"Persona 5","Authors":[{"Name":"fernandoj"}],"License":"GPL","Version":"1.0"},"X-Plasma-API":"5.0"}))
w(D+'colors',c)
# diálogos y popups: marco blanco inclinado, filo rojo, negro dentro
dlg=[(WHT,1,q(2,7, 0,0, 5,0, 0,5)),(RED,1,q(4,10, 3,3, 8,3, 3,8)),(BLK,1,q(7,11, 5,6, 9,5, 5,10))]
s=Svg(); s.frame('',dlg,(14,14,14,14),margins=(14,14,14,14)); s.save(*[D+x+'dialogs/background.svgz' for x in ('','solid/','translucent/')])
s=Svg(); s.frame('',dlg,(14,14,14,14),margins=(14,14,14,14)); s.save(*[D+x+'widgets/background.svgz' for x in ('','solid/','translucent/')],D+'widgets/translucentbackground.svgz')
s=Svg(); s.frame('',[(WHT,1,q(3,0,0,3,4,0,0,2)),(BLK,1,q(5,2,2,5,6,2,2,4))],(9,9,9,9),margins=(10,9,10,9)); s.save(*[D+x+'widgets/tooltip.svgz' for x in ('','solid/','translucent/')])
# paneles: lámina negra con filo rojo y borde blanco, bordes en diagonal
s=Svg(); m=(16,4,16,4)
top=[(RED,1,q(0,0,0,0,16,0,9,0)),(WHT,1,q(4,0,4,0,19,2,12,3)),(BLK,1,q(6,0,6,0,20,4,13,5))]
bot=[(RED,1,q(9,0,16,0,0,0,0,0)),(WHT,1,q(12,3,19,2,4,0,4,0)),(BLK,1,q(13,5,20,4,6,0,6,0))]
s.frame('',bot,(24,8,24,8),margins=m); s.frame('north',top,(24,8,24,8),margins=m); s.frame('south',bot,(24,8,24,8),margins=m)
s.save(*[D+x+'widgets/panel-background.svgz' for x in ('','solid/','translucent/')])
# tareas
B=(9,3,9,3); M=(5,3,5,3)
s=Svg()
s.frame('normal',[],B,margins=M); s.frame('minimized',[],B,margins=M)
s.frame('hover',[(WHT,.95,q(7,1,0,1,7,1,0,1)),(BLK,1,q(8,3,2,3,8,3,2,3))],B,margins=M)
s.frame('focus',[(WHT,1,q(7,0,0,0,7,0,0,0)),(RED,1,q(8,2,2,2,8,2,2,2))],B,margins=M)
s.frame('attention',[(GLD,1,q(7,0,0,0,7,0,0,0)),(BLK,1,q(8,2,2,2,8,2,2,2))],B,margins=M)
s.frame('progress',[(RED,.55,q(7,1,0,1,7,1,0,1))],B,margins=M)
s.save(D+'widgets/tasks.svgz')
# elementos seleccionados
s=Svg(); V=(10,4,10,4)
for n,lay in (('normal',[]),('hover',[(RED,.75,q(6,1,0,0,6,0,0,1))]),('selected',[(WHT,1,q(6,0,0,1,6,0,0,1)),(RED,1,q(7,2,2,2,8,2,2,2))]),
  ('selected+hover',[(WHT,1,q(6,0,0,1,6,0,0,1)),('#ff1f3d',1,q(7,2,2,2,8,2,2,2))])):
    s.frame(n,lay,V,margins=(6,4,6,4))
s.save(D+'widgets/viewitem.svgz')
s=Svg()
for n,lay in (('normal',[]),('hover',[(RED,.75,q(6,1,0,0,6,0,0,1))]),('pressed',[(RED,1,q(6,1,0,0,6,0,0,1))]),('section',[(RED,.4,q(6,1,0,0,6,0,0,1))]),('active',[(RED,1,q(6,1,0,0,6,0,0,1))])):
    s.frame(n,lay,V,margins=(6,4,6,4))
s.save(D+'widgets/listitem.svgz')
s=Svg(); s.frame('normal',[('#5a5652',1,q(5,0,0,0,5,0,0,0)),('#1d1d1d',1,q(6,1.5,1.5,1.5,6,1.5,1.5,1.5))],V,margins=(8,4,8,4))
s.frame('pressed',[(WHT,1,q(5,0,0,0,5,0,0,0)),('#8f000c',1,q(6,1.5,1.5,1.5,6,1.5,1.5,1.5))],V,margins=(8,4,8,4))
for n in ('hover','focus'): s.frame(n,[(WHT,1,q(5,0,0,0,5,0,0,0)),(RED,1,q(6,1.5,1.5,1.5,6,1.5,1.5,1.5))],V)
s.frame('toolbutton-hover',[(RED,.85,q(5,0,0,0,5,0,0,0))],V,margins=(6,4,6,4)); s.frame('toolbutton-pressed',[(RED,1,q(5,0,0,0,5,0,0,0))],V,margins=(6,4,6,4)); s.frame('toolbutton-focus',[(WHT,.9,q(5,0,0,0,5,0,0,0)),(RED,1,q(6,1,1,1,6,1,1,1))],V)
s.save(D+'widgets/button.svgz')
s=Svg(); s.frame('base',[('#5a5652',1,q(0,0,0,0,0,0,0,0)),(BLK,1,q(1,1,1,1,1,1,1,1))],(6,6,6,6),margins=(6,6,6,6))
s.frame('hover',[(WHT,1,q(0,0,0,0,0,0,0,0)),(BLK,1,q(1,1,1,1,1,1,1,1))],(6,6,6,6)); s.frame('focus',[(RED,1,q(0,0,0,0,0,0,0,0)),(BLK,1,q(2,2,2,2,2,2,2,2))],(6,6,6,6))
s.save(D+'widgets/lineedit.svgz')
s=Svg(); s.frame('header',[(RED,1,q(0,0,0,0,0,0,0,7)),],(8,8,8,8),margins=(6,6,6,8)); s.frame('footer',[('#1a1a1a',1,q(0,7,0,0,0,0,0,0))],(8,8,8,8),margins=(6,8,6,6)); s.save(D+'widgets/plasmoidheading.svgz')

# ---------------------------------------------------------------- ventanas (Aurorae)
A=S+'/aurorae/themes/Persona5/'
def star(cx,cy,R,r,rot=-90): return ' '.join(f'{cx+(R if k%2==0 else r)*math.cos(math.radians(rot+36*k)):.2f},{cy+(R if k%2==0 else r)*math.sin(math.radians(rot+36*k)):.2f}' for k in range(10))
W,HH,T=400,200,34
def deco(pre,act):
    edge=RED if act else '#3a3a3a'; x=[]
    def cell(n,x0,y0,ww,h,body): x.append(f'<g id="{pre}-{n}"><rect x="{x0}" y="{y0}" width="{ww}" height="{h}" fill="{BLK}"/>{body}</g>')
    # la esquina izquierda lleva la diagonal roja y el canto blanco
    cut=f'<polygon points="0,0 190,0 160,{T} 0,{T}" fill="{edge}"/><polygon points="190,0 199,0 169,{T} 160,{T}" fill="{WHT if act else "#777"}"/>'
    dots=''.join(f'<circle cx="{6+7*i+(3.5 if j%2 else 0):.1f}" cy="{4+5*j}" r="{max(.3,2.2-.085*i):.2f}" fill="#000" fill-opacity=".35"/>' for i in range(22) for j in range(6))
    line=lambda x0,ww:f'<rect x="{x0}" y="{T-3}" width="{ww}" height="3" fill="{edge}"/>'
    cell('topleft',0,0,2,T,f'<rect width="2" height="{T}" fill="{edge}"/>')
    cell('top',200,0,100,T,f'<polygon points="200,0 234,0 231.500,{T} 200,{T}" fill="{edge}"/><polygon points="234,0 235,0 232.500,{T} 231.500,{T}" fill="{WHT if act else "#777777"}"/>'+line(200,100)); cell('topright',398,0,2,T,f'<rect x="398" width="2" height="{T}" fill="{edge}"/>')
    cell('left',0,T,2,100,f'<rect x="0" y="{T}" width="2" height="100" fill="{edge}"/>'); cell('right',398,T,2,100,f'<rect x="398" y="{T}" width="2" height="100" fill="{edge}"/>')
    cell('center',200,T,100,100,'')
    for n,x0,ww in (('bottomleft',0,2),('bottom',200,100),('bottomright',398,2)): cell(n,x0,T+100,ww,3,f'<rect x="{x0}" y="{T+100}" width="{ww}" height="3" fill="{edge}"/>')
    return ''.join(x)
t='<svg xmlns="http://www.w3.org/2000/svg" width="400" height="500" viewBox="0 0 400 500">'+deco('decoration',1)+f'<g transform="translate(0,160)">{deco("decoration-inactive",0)}</g>'
for k,pre in enumerate(('decoration-maximized','decoration-maximized-inactive')):
    e=RED if k==0 else '#3a3a3a'
    t+=f'<g id="{pre}-center" transform="translate(0,{330+k*60})"><rect width="400" height="{T}" fill="{BLK}"/><polygon points="0,0 130,0 122,{T} 0,{T}" fill="{e}"/><polygon points="130,0 134,0 126,{T} 122,{T}" fill="{WHT if k==0 else "#777777"}"/><rect y="{T-2}" width="400" height="2" fill="{e}"/></g>'
t+=''.join(f'<rect id="{p}hint-stretch-borders" x="{420+i*9}" width="4" height="4" fill="#f0f"/>' for i,p in enumerate(('','decoration-','decoration-inactive-','decoration-maximized-','decoration-maximized-inactive-')))
w(A+'decoration.svg',t+'</svg>')
def button(name,glyph):
    t='<svg xmlns="http://www.w3.org/2000/svg" width="200" height="50" viewBox="0 0 200 50">'
    for k,(st,bg,fg) in enumerate((('active',BLK,WHT),('inactive',BLK,'#777777'),('hover',RED,WHT),('pressed',WHT,BLK),('deactivated',BLK,'#444444'))):
        t+=f'<g id="{st}-center" transform="translate({k*30},0)"><rect width="24" height="24" fill="#000" fill-opacity="0"/><polygon points="5,1 24,1 19,23 0,23" fill="{fg}"/><polygon points="6.6,2.6 22.2,2.6 17.7,21.4 1.8,21.4" fill="{bg}"/>{glyph(fg)}</g>'
    w(A+name+'.svg',t+'</svg>')
button('close',lambda f:f'<path d="M7.5,6.5 L10,6 L12.4,10 L16,6 L17.5,7 L13.6,12 L16.6,17 L14,18 L11.8,14 L7.6,18.2 L6.2,17 L10.6,12 Z" fill="{f}"/>')
button('maximize',lambda f:f'<polygon points="{star(12,12.4,7.6,3.2)}" fill="{f}"/>')
button('restore',lambda f:f'<polygon points="{star(12,12.4,6,4.2,90)}" fill="{f}"/>')
button('minimize',lambda f:f'<polygon points="6.5,13 18.5,11.6 17.6,15.6 5.6,16.4" fill="{f}"/>')
button('keepabove',lambda f:f'<polygon points="12.6,6 17.6,16 6,16" fill="{f}"/>'); button('keepbelow',lambda f:f'<polygon points="11.4,18 18,8 6.8,8" fill="{f}"/>')
button('alldesktops',lambda f:f'<circle cx="12" cy="12" r="4" fill="{f}"/>')
w(A+'metadata.desktop','[Desktop Entry]\nName=Persona 5\nX-KDE-PluginInfo-Name=Persona5\nX-KDE-PluginInfo-Version=1.0\nX-KDE-PluginInfo-License=GPL\n')
w(A+'metadata.json',json.dumps({"KPlugin":{"Id":"Persona5","Name":"Persona 5","License":"GPL"}}))
w(A+'Persona5rc',f'''[General]
ActiveTextColor=246,244,239,255
InactiveTextColor=140,135,130,255
UseTextShadow=false
TitleAlignment=Center
TitleVerticalAlignment=Center
Animation=0
Shadow=false
LeftButtons=M
RightButtons=IAX

[Layout]
BorderLeft=2
BorderRight=2
BorderBottom=3
ButtonWidth=24
ButtonHeight=24
ButtonSpacing=2
ButtonMarginTop=0
ExplicitButtonSpacer=8
PaddingTop=0
PaddingBottom=0
PaddingLeft=0
PaddingRight=0
TitleBorderLeft=8
TitleBorderRight=8
TitleEdgeTop=4
TitleEdgeBottom=6
TitleEdgeLeft=8
TitleEdgeRight=10
TitleEdgeTopMaximized=4
TitleEdgeBottomMaximized=6
TitleEdgeLeftMaximized=8
TitleEdgeRightMaximized=10
TitleHeight=24
''')

# ---------------------------------------------------------------- cursor
CUR=S+'/icons/Persona5-cursors/'; BASE=H+'/.icons/Nordic-cursors/cursors/'
ARROW=[(2,1),(27,17),(16.5,18.5),(21,29),(15.5,31),(11.5,20.5),(4,27)]
HAND=[(1,3),(23,10),(19,13),(30,20),(22,20.5),(27,31),(18,23.5),(12,30),(11,19),(3,17.5),(8.5,13)]
def cursor_img(poly,size,fill):
    su=cairo.ImageSurface(cairo.FORMAT_ARGB32,size,size); x=cairo.Context(su); x.scale(size/34,size/34); x.set_line_join(cairo.LINE_JOIN_MITER)
    def path(dx=0,dy=0):
        x.new_path(); [x.line_to(a+dx,b+dy) for a,b in poly]; x.close_path()
    col=lambda h:x.set_source_rgb(*[int(h[i:i+2],16)/255 for i in (1,3,5)])
    path(2,1.5); col(BLK if fill==RED else RED); x.fill()
    path(); col(BLK); x.set_line_width(3.4); x.stroke_preserve(); col(WHT); x.set_line_width(1.7); x.stroke_preserve(); col(fill); x.fill()
    su.flush(); return bytes(su.get_data())
def xcursor(poly,fill,hot):
    sizes=(24,32,36,48,64,72,96); n=len(sizes); toc=b''; body=b''; off=16+12*n
    for z in sizes:
        px=cursor_img(poly,z,fill); hx,hy=[int(v*z/34) for v in hot]
        ch=struct.pack('<9I',36,0xfffd0002,z,1,z,z,hx,hy,0)+px
        toc+=struct.pack('<3I',0xfffd0002,z,off+len(body)); body+=ch
    return b'Xcur'+struct.pack('<3I',16,0x10000,n)+toc+body
os.makedirs(CUR+'cursors',exist_ok=True)
for main,data in (('left_ptr',xcursor(ARROW,BLK,(2,1))),('pointer',xcursor(HAND,RED,(1,3)))):
    tgt=os.path.realpath(BASE+main)
    open(CUR+'cursors/'+main,'wb').write(data)
    for n in os.listdir(BASE):
        if n!=main and os.path.realpath(BASE+n)==tgt:
            p=CUR+'cursors/'+n
            if os.path.lexists(p): os.remove(p)
            os.symlink(main,p)
for n,m in (('default','left_ptr'),('arrow','left_ptr'),('hand1','pointer'),('hand2','pointer'),('pointing_hand','pointer')):
    p=CUR+'cursors/'+n
    if not os.path.lexists(p): os.symlink(m,p)
w(CUR+'index.theme','[Icon Theme]\nName=Persona 5\nComment=Cursor Persona 5\nInherits=Nordic-cursors\n')
l=H+'/.icons/Persona5-cursors'
if not os.path.lexists(l): os.symlink(CUR.rstrip('/'),l)

# ---------------------------------------------------------------- Konsole
def sec(n,h): return f'[{n}]\nColor={rgb(h)}\n\n'
pal=['#0b0b0b','#e60012','#b9b4ab','#ffcf3f','#8f000c','#ff4a6a','#d8d2c6','#f6f4ef']; inten=['#4a4744','#ff1f3d','#ffffff','#ffe08a','#c9303c','#ff8a9a','#f0ece2','#ffffff']
k=sec('Background',BLK)+sec('BackgroundIntense','#1a1a1a')+sec('Foreground',WHT)+sec('ForegroundIntense','#ffffff')
for i in range(8): k+=sec(f'Color{i}',pal[i])+sec(f'Color{i}Intense',inten[i])
w(S+'/konsole/Persona5.colorscheme',k+'[General]\nDescription=Persona 5\nOpacity=0.92\nBlur=true\n')
w(S+'/konsole/Persona5.profile','[Appearance]\nColorScheme=Persona5\n\n[General]\nName=Persona 5\nParent=FALLBACK/\n')

# ---------------------------------------------------------------- splash
L=S+'/plasma/look-and-feel/Persona5/'
w(L+'metadata.json',json.dumps({"KPackageStructure":"Plasma/LookAndFeel","KPlugin":{"Id":"Persona5","Name":"Persona 5","Authors":[{"Name":"fernandoj"}],"License":"GPL","Version":"1.0"},"X-Plasma-APIVersion":"2"}))
w(L+'contents/defaults','[kdeglobals][General]\nColorScheme=Persona5\n\n[kdeglobals][Icons]\nTheme=Tela-circle-black-light\n\n[plasmarc][Theme]\nname=Persona5\n\n[kcminputrc][Mouse]\ncursorTheme=Persona5-cursors\n\n[kwinrc][org.kde.kdecoration2]\nlibrary=org.kde.kwin.aurorae.v2\ntheme=__aurorae__svg__Persona5\n\n[KSplash]\nTheme=Persona5\n')
w(L+'contents/splash/Splash.qml','''import QtQuick
Rectangle {
    id: root
    property int stage
    color: "#e60012"
    Rectangle { width: parent.width*1.6; height: parent.height*0.34; anchors.centerIn: parent; rotation: -12; color: "#0b0b0b"; border.color: "#f6f4ef"; border.width: 8 }
    Text { id: t; anchors.centerIn: parent; rotation: -12; text: "TAKE YOUR TIME"; color: "#f6f4ef"; font.family: "Anton"; font.pixelSize: root.height*0.13 }
    Rectangle { anchors.horizontalCenter: t.horizontalCenter; anchors.top: t.bottom; anchors.topMargin: root.height*0.12; rotation: -12; width: root.width*0.4; height: 18; color: "#0b0b0b"; border.color: "#f6f4ef"; border.width: 3
        Rectangle { x: 3; y: 3; height: 12; color: "#f6f4ef"; width: (parent.width-6)*Math.min(1,root.stage/6); Behavior on width { NumberAnimation { duration: 300 } } } }
}
''')
print('tema ok')
