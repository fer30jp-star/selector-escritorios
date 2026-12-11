#!/usr/bin/env python3
"""Fondos de Caelestia, dibujados en CPU: cristales que flotan, en claro y en negro (imagen y animado)."""
import cairo, math, os, random, subprocess, sys
from multiprocessing import Pool
OUT=os.path.expanduser('~/Pictures/Wallpapers/'); TAU=2*math.pi; N=600; FW,FH=1920,1080
hx=lambda h,a=1:(*[int(h[i:i+2],16)/255 for i in (1,3,5)],a)
MODO={'claro':dict(fondo=('#f4f6ff','#dfe7ff','#f3e6fb'),luces=(('#8fb4ff',.55),('#f2a9d8',.5),('#8fe3ea',.5),('#c2b0ff',.5)),cara=('#ffffff','#a9c0ff','#f3bfe4','#a6e6ee'),a=.34,filo=('#ffffff',.95),sombra=.10),
      'oscuro':dict(fondo=('#020203','#050508','#030305'),luces=(('#4436b8',.5),('#8a2f6e',.36),('#0f6f86',.42),('#3231a0',.46)),cara=('#8d86ff','#3a3478','#b04f8f','#2d8ea3'),a=.22,filo=('#dcd8ff',.75),sombra=.5)}
def cristales():
    r=random.Random(21); L=[]
    for k in range(15):
        z=r.uniform(.25,1); x=(k*.618+.08)%1
        L.append(dict(x=x,y=r.uniform(.1,.9),z=z,h=(70+260*z)*r.uniform(.8,1.15),w=(26+80*z)*r.uniform(.8,1.2),a=r.uniform(-.7,.7),f=r.random(),n=r.choice([5,6,7]),s=r.choice([1,-1]),c=r.randrange(4),j=[r.uniform(.85,1.15) for _ in range(8)]))
    return sorted(L,key=lambda c:c['z'])
CR=cristales()
def mezcla(a,b,t): return tuple(p+(q-p)*t for p,q in zip(a,b))
def cristal(c,m,k,t):
    """Prisma de n caras, con puntas; las caras giran y se aclaran según miran a la luz."""
    M=MODO[m]; g=k['s']*TAU*t/k['n']+k['f']*TAU; n=k['n']; w,h=k['w'],k['h']
    c.save(); c.translate(k['x']*FW+26*k['z']*math.sin(TAU*(t+k['f'])),k['y']*FH+34*k['z']*math.sin(TAU*(t+k['f']*2)+1)); c.rotate(k['a']+.07*math.sin(TAU*(t+k['f']*3)))
    P=[(w*math.sin(g+i*TAU/n),math.cos(g+i*TAU/n)) for i in range(n)]
    for tras in (1,0):
        for i in range(n):
            (x0,z0),(x1,z1)=P[i],P[(i+1)%n]; frente=(z0+z1)>0
            if frente==bool(tras): continue
            luz=max(0,min(1,.5+.5*math.sin(g+(i+.5)*TAU/n+.8))); col=mezcla(hx(M['cara'][(k['c']+(math.cos(g+(i+.5)*TAU/n+2)>0))%4]),hx('#ffffff'),.15+.6*luz**3)
            for poly,ex in (([(x0,-h*.55),(x1,-h*.55),(x1,h*.5),(x0,h*.5)],1),([(0,-h),(x0,-h*.55),(x1,-h*.55)],1.25),([(0,h*.86),(x0,h*.5),(x1,h*.5)],.7)):
                a=M['a']*(.35+.9*luz)*ex*(.35 if tras else 1)*(.45+.55*k['z'])
                G=cairo.LinearGradient(poly[0][0],min(p[1] for p in poly),poly[-1][0],max(p[1] for p in poly)); G.add_color_stop_rgba(0,*col[:3],min(1,a*1.6)); G.add_color_stop_rgba(.55,*col[:3],a*.45); G.add_color_stop_rgba(1,*col[:3],a)
                c.new_path(); [c.line_to(*p) for p in poly]; c.close_path(); c.set_source(G); c.fill_preserve()
                c.set_source_rgba(*hx(M['filo'][0],M['filo'][1]*(.12 if tras else .25+.6*luz)*(.35+.65*k['z']))); c.set_line_width(.8+.9*k['z']); c.stroke()
    c.restore()
def brillo(c,x,y,r,h,a):
    G=cairo.RadialGradient(x,y,0,x,y,r)
    for p in (0,.25,.5,.75,1): G.add_color_stop_rgba(p,*hx(h,a*(1-p)**2))
    c.set_source(G); c.rectangle(x-r,y-r,2*r,2*r); c.fill()
def pinta(c,m,t):
    M=MODO[m]; G=cairo.LinearGradient(0,0,FW,FH)
    for p,h in zip((0,.55,1),M['fondo']): G.add_color_stop_rgba(p,*hx(h))
    c.set_source(G); c.paint()
    for i,(h,a) in enumerate(M['luces']):
        u=i/4; brillo(c,FW*(.5+.42*math.cos(TAU*(u+.1)+.35*math.sin(TAU*t))),FH*(.5+.45*math.sin(TAU*(u+.1)+.3*math.cos(TAU*t))),820,h,a)
    r=random.Random(4)
    for _ in range(90): # polvo de luz
        x,y,z,f=r.random(),r.random(),r.uniform(.6,2.2),r.random(); c.set_source_rgba(*hx('#ffffff',(.12+.5*(.5+.5*math.sin(TAU*(t*r.choice([1,2,3])+f))))*(.9 if m=='claro' else .5))); c.arc(x*FW,((y-t*r.choice([0,1]))%1)*FH,z,0,7); c.fill()
    for k in CR: cristal(c,m,k,t)
    if m=='oscuro': # bordes más negros, para que se lean la barra y los widgets
        G=cairo.RadialGradient(FW/2,FH/2,FH*.35,FW/2,FH/2,FW*.62); G.add_color_stop_rgba(0,0,0,0,0); G.add_color_stop_rgba(1,0,0,0,.6); c.set_source(G); c.paint()
def cuadro(a):
    m,i,esc=a; s=cairo.ImageSurface(cairo.FORMAT_RGB24,int(FW*esc),int(FH*esc)); c=cairo.Context(s); c.scale(esc,esc); pinta(c,m,i/N); return s if esc!=1 else bytes(s.get_data())
def imagen(m): cuadro((m,40,4/3)).write_to_png(OUT+('caelestia-cristal.png' if m=='claro' else 'caelestia-noche.png'))
def animado(m):
    f=OUT+('caelestia-cristal' if m=='claro' else 'caelestia-noche')+'.mp4'
    p=subprocess.Popen(['ffmpeg','-y','-loglevel','error','-f','rawvideo','-pix_fmt','bgr0','-s',f'{FW}x{FH}','-r','30','-i','-','-c:v','libx264','-threads','8','-crf','18','-pix_fmt','yuv420p','-movflags','+faststart',f],stdin=subprocess.PIPE)
    with Pool(10) as P:
        for b in P.imap(cuadro,((m,i,1) for i in range(N)),chunksize=4): p.stdin.write(b)
    p.stdin.close(); print(m,'ffmpeg',p.wait())
if __name__=='__main__':
    for m in MODO:
        imagen(m)
        if 'novideo' not in sys.argv: animado(m)
