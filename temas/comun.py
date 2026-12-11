"""Piezas comunes para generar temas: SVG en 9 piezas, colores y cursores."""
import os, re, gzip, struct, json, math, cairo
H=os.path.expanduser('~'); S=H+'/.local/share'
def w(p,t):
    os.makedirs(os.path.dirname(p),exist_ok=True)
    open(p,'w').write(t)
def rgb(h): return ','.join(str(int(h[i:i+2],16)) for i in (1,3,5))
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
q=lambda *v:[(v[0],v[1]),(v[2],v[3]),(v[4],v[5]),(v[6],v[7])]
def xcursor(draw,hot):
    """draw(contexto) pinta en un lienzo de 34x34; hot es el punto activo."""
    sizes=(24,32,36,48,64,72,96); n=len(sizes); toc=b''; body=b''; off=16+12*n
    for z in sizes:
        su=cairo.ImageSurface(cairo.FORMAT_ARGB32,z,z); x=cairo.Context(su); x.scale(z/34,z/34); draw(x); su.flush()
        hx,hy=[int(v*z/34) for v in hot]
        ch=struct.pack('<9I',36,0xfffd0002,z,1,z,z,hx,hy,0)+bytes(su.get_data())
        toc+=struct.pack('<3I',0xfffd0002,z,off+len(body)); body+=ch
    return b'Xcur'+struct.pack('<3I',16,0x10000,n)+toc+body
def base_cursores(nombre=None):
    """Tema del que se heredan los demás cursores: el de siempre o el de KDE."""
    for n in (nombre,'Nordic-cursors','breeze_cursors'):
        for d in (H+'/.icons',S+'/icons','/usr/share/icons'):
            if n and os.path.isdir(f'{d}/{n}/cursors'): return n,f'{d}/{n}/cursors/'
    return 'breeze_cursors','/nada/'
def cursor_theme(ident,name,left,hand,inherits=None):
    """Instala un cursor: flecha y mano propias, el resto heredado."""
    inherits,BASE=base_cursores(inherits); CUR=f'{S}/icons/{ident}/'; os.makedirs(CUR+'cursors',exist_ok=True)
    def link(p,to):
        if os.path.lexists(p): os.remove(p)
        os.symlink(to,p)
    for main,data,extra in (('left_ptr',left,('default','arrow')),('pointer',hand,('hand1','hand2','pointing_hand'))):
        open(CUR+'cursors/'+main,'wb').write(data); tgt=os.path.realpath(BASE+main)
        same=[n for n in (os.listdir(BASE) if os.path.isdir(BASE) else []) if os.path.realpath(BASE+n)==tgt]
        for n in set(same)|set(extra):
            if n not in ('left_ptr','pointer'): link(CUR+'cursors/'+n,main)
    w(CUR+'index.theme',f'[Icon Theme]\nName={name}\nInherits={inherits}\n')
    l=f'{H}/.icons/{ident}'
    if not os.path.lexists(l): os.symlink(CUR.rstrip('/'),l)
