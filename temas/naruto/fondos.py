#!/usr/bin/env python3
"""Fondos de Naruto, dibujados en CPU: luna del Tsukuyomi (animada), Konoha al atardecer y Akatsuki."""
import cairo, math, os, random, subprocess, sys
from multiprocessing import Pool
OUT=os.path.expanduser('~/Pictures/Wallpapers/'); TAU=2*math.pi
def hx(h,a=1): return (*[int(h[i:i+2],16)/255 for i in (1,3,5)],a)
def surf(W,H): s=cairo.ImageSurface(cairo.FORMAT_RGB24,W,H); return s,cairo.Context(s)
def grad(c,W,H,stops):
    g=cairo.LinearGradient(0,0,0,H); [g.add_color_stop_rgba(p,*hx(k)) for p,k in stops]; c.set_source(g); c.paint()
def disc(c,x,y,r,col): c.set_source_rgba(*col); c.arc(x,y,r,0,7); c.fill()
def glow(c,x,y,r0,r1,h,a):
    g=cairo.RadialGradient(x,y,r0,x,y,r1); g.add_color_stop_rgba(0,*hx(h,a)); g.add_color_stop_rgba(1,*hx(h,0)); c.set_source(g); c.arc(x,y,r1,0,7); c.fill()
def tomoe(c,x,y,r,rot,col):
    c.save(); c.translate(x,y); c.rotate(rot); c.set_source_rgba(*col); c.arc(0,0,r,0,7); c.fill()
    c.new_path(); c.arc(0,0,r,-math.pi/2,math.pi/2); c.curve_to(-r*1.3,r*1.15,-r*2.1,r*.2,-r*1.9,-r*1.35); c.curve_to(-r*1.5,-r*.35,-r*.9,-r*.6,0,-r); c.close_path(); c.fill(); c.restore()
def ridge(c,W,H,y,amp,seed,col,n=9):
    rnd=random.Random(seed); ph=[(rnd.uniform(1,n),rnd.uniform(0,7),rnd.uniform(.3,1)) for _ in range(6)]
    c.new_path(); c.move_to(0,H)
    for i in range(0,W+9,8): c.line_to(i,y+amp*sum(k*math.sin(i/W*f*TAU/2+p) for f,p,k in ph)/3)
    c.line_to(W,H); c.close_path(); c.set_source_rgba(*col); c.fill()
    return lambda x:y+amp*sum(k*math.sin(x/W*f*TAU/2+p) for f,p,k in ph)/3
def pine(c,x,y,h,col):
    c.set_source_rgba(*col)
    for k in range(5):
        t=k/5; ww=h*.22*(.35+t*.65); yy=y-h+h*t*.85
        c.move_to(x,yy-h*.08); c.line_to(x+ww,yy+h*.2); c.line_to(x-ww,yy+h*.2); c.close_path(); c.fill()
    c.rectangle(x-h*.02,y-h*.1,h*.04,h*.14); c.fill()
def leaf(c,x,y,s,a,col,fl=1):
    c.save(); c.translate(x,y); c.rotate(a); c.scale(s,s*fl); c.set_source_rgba(*col); c.new_path(); c.move_to(-1,0); c.curve_to(-.5,-.75,.5,-.6,1.1,0); c.curve_to(.5,.6,-.5,.75,-1,0); c.close_path(); c.fill()
    c.set_source_rgba(0,0,0,.35); c.set_line_width(.09); c.move_to(-1.35,.05); c.line_to(.9,0); c.stroke(); c.restore()
def torii(c,x,y,s,col):
    c.set_source_rgba(*col); c.new_path(); c.move_to(x-s*.8,y-s*1.3); c.curve_to(x-s*.3,y-s*1.2,x+s*.3,y-s*1.2,x+s*.8,y-s*1.3); c.line_to(x+s*.74,y-s*1.1); c.curve_to(x+s*.3,y-s*1.04,x-s*.3,y-s*1.04,x-s*.74,y-s*1.1); c.close_path(); c.fill()
    c.rectangle(x-s*.62,y-s*.9,s*1.24,s*.1); c.fill(); c.rectangle(x-s*.06,y-s*1.12,s*.12,s*.25); c.fill()
    for sg in (-1,1):
        c.move_to(x+sg*s*.42,y-s*1.12); c.line_to(x+sg*s*.52,y-s*1.12); c.line_to(x+sg*s*.6,y); c.line_to(x+sg*s*.48,y); c.close_path(); c.fill()
def roof(c,x,y,ww,h,col,win):
    """casa de aldea con tejado curvo"""
    c.set_source_rgba(*col); c.rectangle(x-ww*.4,y-h*.62,ww*.8,h); c.fill()
    c.new_path(); c.move_to(x-ww*.6,y-h*.55); c.curve_to(x-ww*.3,y-h*.66,x-ww*.12,y-h*.85,x,y-h); c.curve_to(x+ww*.12,y-h*.85,x+ww*.3,y-h*.66,x+ww*.6,y-h*.55); c.close_path(); c.fill()
    if win: c.set_source_rgba(*win); c.rectangle(x-ww*.16,y-h*.45,ww*.13,h*.16); c.fill(); c.rectangle(x+ww*.06,y-h*.45,ww*.13,h*.16); c.fill()
# -------------------------------------------------- luna
N=360; FW,FH=1920,1080
def static():
    """Lo que no se mueve: cielo y colinas."""
    s,c=surf(FW,FH); grad(c,FW,FH,[(0,'#0a0306'),(.45,'#3b0710'),(.8,'#8a1418'),(1,'#1a0508')]); rnd=random.Random(5)
    for _ in range(240): x,y=rnd.uniform(0,FW),rnd.uniform(0,FH*.6); disc(c,x,y,rnd.uniform(.4,1.5),(1,.85,.8,rnd.uniform(.15,.7)))
    glow(c,FW*.5,FH*.43,300,880,'#ff3020',.55); return s
def hills():
    s=cairo.ImageSurface(cairo.FORMAT_ARGB32,FW,FH); c=cairo.Context(s)
    ridge(c,FW,FH,FH*.80,34,3,hx('#4a0a10')); f=ridge(c,FW,FH,FH*.87,30,8,hx('#23060a')); rnd=random.Random(3)
    for _ in range(46):
        x=rnd.uniform(0,FW)
        if abs(x-FW*.5)>190: pine(c,x,f(x)+10,rnd.uniform(60,150),hx('#23060a'))
    torii(c,FW*.5,f(FW*.5)+12,120,hx('#23060a')); g=ridge(c,FW,FH,FH*.955,16,12,hx('#0a0204'))
    for _ in range(30): x=rnd.uniform(0,FW); pine(c,x,g(x)+10,rnd.uniform(90,210) if abs(x-FW*.5)>420 else 40,hx('#0a0204'))
    return s
_c={}
def frame(i):
    if not _c: _c['a'],_c['b']=static(),hills()
    s,c=surf(FW,FH); t=i/N; c.set_source_surface(_c['a']); c.paint(); x,y,R=FW*.5,FH*.43,330*(1+.006*math.sin(TAU*t*2))
    disc(c,x,y,R+10,hx('#ff6a50',.35)); g=cairo.RadialGradient(x-60,y-80,20,x,y,R); g.add_color_stop_rgba(0,*hx('#ff5a45')); g.add_color_stop_rgba(.7,*hx('#d81f1f')); g.add_color_stop_rgba(1,*hx('#9c0f16')); c.set_source(g); c.arc(x,y,R,0,7); c.fill()
    c.set_source_rgba(*hx('#3a0308',.9)); c.set_line_width(7)
    for k in (.36,.62,.88): c.arc(x,y,R*k,0,7); c.stroke()
    disc(c,x,y,R*.13,hx('#2a0206'))
    for k,n,d,rr in ((.36,3,1,.062),(.62,3,-1,.062),(.88,3,1,.062)):
        for m in range(n): a=d*TAU*t/3*(2 if k==.36 else 1)+m*TAU/n+k*4; tomoe(c,x+R*k*math.cos(a),y+R*k*math.sin(a),R*rr,a+(math.pi if d<0 else 0),hx('#1a0104'))
    rnd=random.Random(11)
    for k in range(7): # nubes que pasan delante
        yy=FH*(.28+.07*k); sp=rnd.choice([1,1,2]); x0=((rnd.random()+t*sp)%1.0)*(FW+1300)-650
        for m in range(6): c.save(); c.translate(x0+m*95-240,yy+6*math.sin(m*2+k)); c.scale(1,.11); g=cairo.RadialGradient(0,0,0,0,0,150); g.add_color_stop_rgba(0,*hx('#2a0509',.42)); g.add_color_stop_rgba(1,*hx('#2a0509',0)); c.set_source(g); c.arc(0,0,150,0,7); c.fill(); c.restore()
    c.set_source_surface(_c['b']); c.paint()
    for k in range(34): # hojas
        u,vv,z,sp=rnd.random(),rnd.random(),rnd.uniform(5,17),rnd.choice([1,1,2]); p=(vv+t*sp)%1
        leaf(c,(u*1.2-.1)*FW+70*math.sin(TAU*(t*sp+u))-p*180,p*(FH+160)-80,z,TAU*(t*rnd.choice([1,2,-1])+u),hx(rnd.choice(['#ff8a2a','#e0401c','#ffb347']),.9),.35+.65*abs(math.cos(TAU*(t*2+vv))))
    return bytes(s.get_data())
def luna():
    cmd=['ffmpeg','-y','-loglevel','error','-f','rawvideo','-pix_fmt','bgr0','-s',f'{FW}x{FH}','-r','30','-i','-','-c:v','libx264','-threads','8','-crf','19','-pix_fmt','yuv420p','-movflags','+faststart',OUT+'naruto-luna.mp4']
    p=subprocess.Popen(cmd,stdin=subprocess.PIPE)
    with Pool(10) as P:
        for b in P.imap(frame,range(N),chunksize=4): p.stdin.write(b)
    p.stdin.close(); print('ffmpeg',p.wait())
# -------------------------------------------------- Konoha
def konoha():
    W,H=2560,1440; s,c=surf(W,H); grad(c,W,H,[(0,'#2b2a55'),(.3,'#c4504a'),(.55,'#ff8a2a'),(.8,'#ffcf6a'),(1,'#ffcf6a')]); x,y,R=W*.62,H*.45,330
    glow(c,x,y,200,900,'#fff0b0',.7)
    for k in range(28): # rayos
        a=k*TAU/28; c.set_source_rgba(1,.95,.7,.07); c.move_to(x,y); c.line_to(x+2600*math.cos(a-.05),y+2600*math.sin(a-.05)); c.line_to(x+2600*math.cos(a+.05),y+2600*math.sin(a+.05)); c.fill()
    disc(c,x,y,R,hx('#fff3cf')); c.set_source_rgba(*hx('#e2431e')); c.set_line_width(44); c.set_line_cap(cairo.LINE_CAP_ROUND)
    for i in range(601): a=i/600*TAU*3.2-.6; q=(R-46)*i/600; c.line_to(x+q*math.cos(a),y+q*math.sin(a))
    c.stroke(); rnd=random.Random(4)
    for k in range(9): # nubes en franjas, estilo grabado
        yy,x0,L=rnd.uniform(.08,.5)*H,rnd.uniform(0,W),rnd.uniform(300,760)
        for m,(dx,dy,f) in enumerate(((0,0,1),(.18,30,.7),(-.12,-28,.55))):
            c.set_source_rgba(1,.93,.8,.5 if m else .62); c.set_line_width(26); c.move_to(x0+dx*L-L*f/2,yy+dy); c.line_to(x0+dx*L+L*f/2,yy+dy); c.stroke()
    ridge(c,W,H,H*.66,60,2,hx('#b3542f')); 
    # acantilado con cinco rostros insinuados
    c.set_source_rgba(*hx('#7d3723')); c.new_path(); c.move_to(W*.02,H); c.line_to(W*.05,H*.55); c.line_to(W*.09,H*.46); c.line_to(W*.5,H*.45); c.line_to(W*.53,H*.56); c.line_to(W*.57,H); c.close_path(); c.fill()
    for k in range(5):
        fx,fy=W*(.115+k*.083),H*.585; hh=[0,1,2,3,4][k]
        c.set_source_rgba(*hx('#95462c')); c.save(); c.translate(fx,fy); c.scale(82,118); c.arc(0,0,1,0,7); c.restore(); c.fill()
        c.set_source_rgba(*hx('#5c2416')); n=[7,9,5,11,6][hh]; c.new_path(); c.move_to(fx-92,fy-10)
        for m in range(n+1): u=m/n; c.line_to(fx-92+184*u,fy-70-[70,46,34,78,52][hh]*(1 if m%2 else .35)-40*math.sin(u*math.pi)); 
        c.line_to(fx+92,fy-10); c.line_to(fx+66,fy-52); c.line_to(fx-66,fy-52); c.close_path(); c.fill()
        for sg in (-1,1): c.move_to(fx+sg*14,fy-12); c.line_to(fx+sg*54,fy-24); c.line_to(fx+sg*50,fy-6); c.close_path(); c.fill()
        c.set_line_width(7); c.move_to(fx,fy-5); c.line_to(fx+10,fy+34); c.line_to(fx-8,fy+36); c.stroke(); c.move_to(fx-26,fy+66); c.line_to(fx+26,fy+64); c.stroke()
    f=ridge(c,W,H,H*.79,26,7,hx('#54261d')); rnd=random.Random(9)
    for lay,(yy,col,mn,mx,n) in enumerate(((H*.80,'#6b2f22',60,130,34),(H*.88,'#45201c',80,170,28),(H*.97,'#261414',110,230,22))):
        for _ in range(n): roof(c,rnd.uniform(0,W),yy+rnd.uniform(0,50),rnd.uniform(mn,mx)*1.5,rnd.uniform(mn,mx),hx(col),hx('#ffcf6a',.9) if rnd.random()<.7 else None)
        c.set_source_rgba(*hx(col)); c.rectangle(0,yy+20,W,H); c.fill()
    # torre del Hokage
    c.set_source_rgba(*hx('#b3271e')); c.save(); c.translate(W*.545,H*.80); c.scale(120,150); c.arc(0,0,1,math.pi,0); c.restore(); c.fill(); roof(c,W*.545,H*.70,250,110,hx('#8e1c16'),None); c.set_font_size(90); c.select_font_face('Yuji Boku'); c.set_source_rgba(*hx('#fff3cf')); c.move_to(W*.545-45,H*.785); c.show_text('火')
    for _ in range(46): leaf(c,rnd.uniform(0,W),rnd.uniform(0,H),rnd.uniform(8,26),rnd.uniform(0,7),hx(rnd.choice(['#5f8f3e','#86b04a','#3f6b2c']),.92),rnd.uniform(.4,1))
    s.write_to_png(OUT+'naruto-konoha.png')
def akatsuki():
    W,H=2560,1440; s,c=surf(W,H); c.set_source_rgb(*hx('#0b0a0d')[:3]); c.paint(); rnd=random.Random(8)
    def cloud(x,y,z):
        P=[(0,0,.5),(.55,.1,.42),(-.55,.12,.4),(.2,-.36,.4),(-.25,-.3,.36),(.95,.2,.26),(-.98,.22,.26)]
        for grow,col in ((.085,'#f4ece0'),(0,'#c4121f')):
            c.set_source_rgba(*hx(col)); [(c.arc(x+a*z,y+b*z,(r+grow)*z,0,7),c.fill()) for a,b,r in P]; c.rectangle(x-1.1*z,y+(.2)*z,2.2*z,(.26+grow)*z); c.fill()
        c.set_source_rgba(*hx('#f4ece0')); c.set_line_width(.055*z); c.set_line_cap(cairo.LINE_CAP_ROUND)
        for a,b,sg in ((.2,-.1,1),(-.5,.14,-1)):
            for i in range(61): q=.2*z*i/60; an=sg*i/60*TAU*1.5; c.line_to(x+a*z+q*math.cos(an),y+b*z+q*math.sin(an))
            c.stroke()
    for x,y,z in ((.16,.26,210),(.78,.2,260),(.5,.62,300),(.1,.82,190),(.92,.76,220)): cloud(x*W,y*H,z)
    s.write_to_png(OUT+'naruto-akatsuki.png')
if __name__=='__main__':
    konoha(); akatsuki()
    if 'novideo' not in sys.argv: luna()
    else:
        im=cairo.ImageSurface.create_for_data(bytearray(frame(40)),cairo.FORMAT_RGB24,FW,FH); im.write_to_png(sys.argv[2])
