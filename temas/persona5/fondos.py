#!/usr/bin/env python3
"""Fondos Persona 5 (2560x1440) y un bucle animado (1080p30), renderizados solo con CPU."""
import cairo, math, random, os, sys, subprocess
from multiprocessing import Pool
OUT=os.path.expanduser('~/Pictures/Wallpapers/'); R=(.902,0,.07); K=(.043,.043,.043); W_=(.965,.957,.937); DK=(.56,0,.047)
def poly(c,P,col,a=1): c.set_source_rgba(*col,a); c.new_path(); [c.line_to(*p) for p in P]; c.close_path(); c.fill()
def star(cx,cy,r,rot=0,k=.42): return [(cx+(r if i%2==0 else r*k)*math.cos(rot-math.pi/2+i*math.pi/5),cy+(r if i%2==0 else r*k)*math.sin(rot-math.pi/2+i*math.pi/5)) for i in range(10)]
def burst(c,cx,cy,n,col,rot,a=1,L=3000):
    for i in range(n):
        t=rot+i*2*math.pi/n; d=math.pi/n/2; poly(c,[(cx,cy),(cx+L*math.cos(t-d),cy+L*math.sin(t-d)),(cx+L*math.cos(t+d),cy+L*math.sin(t+d))],col,a)
def dots(c,x0,y0,x1,y1,step,fn,col,a=1,ox=0):
    c.set_source_rgba(*col,a); j=0; y=y0
    while y<y1:
        x=x0+(step/2 if j%2 else 0)-ox
        while x<x1:
            r=fn(x,y)
            if r>.4: c.new_sub_path(); c.arc(x,y,r,0,2*math.pi)
            x+=step
        y+=step*.5; j+=1
    c.fill()
def ransom(c,txt,x,y,size,seed=5,rot=-.1):
    rnd=random.Random(seed); c.save(); c.translate(x,y); c.rotate(rot); px=0
    for ch in txt:
        if ch==' ': px+=size*.35; continue
        s=size*rnd.uniform(.85,1.2); c.select_font_face(rnd.choice(['Anton','Bebas Neue','Anton']),cairo.FONT_SLANT_NORMAL,cairo.FONT_WEIGHT_NORMAL); c.set_font_size(s)
        e=c.text_extents(ch); bg,fg=rnd.choice([(W_,K),(K,W_),(R,W_),(W_,R)]); p=s*.13
        c.save(); c.translate(px+e.width/2+p,-s*.4); c.rotate(rnd.uniform(-.12,.12)); hw,hh=e.width/2+p,e.height/2+p; j=lambda:rnd.uniform(-p*.5,p*.5)
        Q=[(-hw+j(),-hh+j()),(hw+j(),-hh+j()),(hw+j(),hh+j()),(-hw+j(),hh+j())]
        poly(c,[(a+size*.06,b+size*.06) for a,b in Q],(0,0,0),.8); poly(c,[(a*1.07,b*1.07) for a,b in Q],W_ if bg!=W_ else K); poly(c,Q,bg)
        c.set_source_rgb(*fg); c.move_to(-e.width/2-e.x_bearing,-e.height/2-e.y_bearing); c.show_text(ch); c.restore(); px+=e.width+2*p+size*.04
    c.restore()
def mask(c,cx,cy,s,rot=0):
    """antifaz de ladrón"""
    def shape():
        c.new_path(); c.move_to(0,-.18); c.curve_to(.25,-.42,.7,-.5,1.25,-.62); c.curve_to(1.12,-.2,1.05,.1,.8,.3); c.curve_to(.55,.46,.25,.34,.1,.08); c.line_to(0,.3)
        c.line_to(-.1,.08); c.curve_to(-.25,.34,-.55,.46,-.8,.3); c.curve_to(-1.05,.1,-1.12,-.2,-1.25,-.62); c.curve_to(-.7,-.5,-.25,-.42,0,-.18); c.close_path()
    c.save(); c.translate(cx,cy); c.rotate(rot); c.scale(s,s); c.set_line_join(cairo.LINE_JOIN_MITER)
    shape(); c.set_source_rgb(*K); c.set_line_width(.16); c.stroke(); shape(); c.set_source_rgb(*W_); c.fill()
    for sg in (1,-1):
        c.new_path(); c.move_to(sg*.2,-.04); c.curve_to(sg*.35,-.25,sg*.6,-.25,sg*.85,-.28); c.curve_to(sg*.75,0,sg*.45,.16,sg*.2,-.04); c.close_path(); c.set_source_rgb(*K); c.fill()
        poly(c,[(sg*.98,-.46),(sg*1.14,-.53),(sg*.9,.14),(sg*.8,.2)],R)
    c.restore()
def skyline(c,W,H,base,seed,col,a=1,mx=.3):
    rnd=random.Random(seed); x=-20
    while x<W:
        w=rnd.randint(60,170); h=H*rnd.uniform(.06,mx); sl=rnd.uniform(-18,18); poly(c,[(x,H),(x,base-h),(x+w,base-h+sl),(x+w,H)],col,a); x+=w-rnd.randint(0,25)
def base(W=2560,H=1440):
    s=cairo.ImageSurface(cairo.FORMAT_RGB24,W,H); c=cairo.Context(s); return s,c,W,H
def w1():
    s,c,W,H=base(); poly(c,[(0,0),(W,0),(W,H),(0,H)],R); burst(c,W*.68,H*.5,18,DK,.1,.75)
    dots(c,0,0,W,H,30,lambda x,y:max(0,11*(1-(x/W*.9+y/H*.5))),K,.55)
    P=star(W*.7,H*.48,620,.22); poly(c,[(a+26,b+30) for a,b in P],DK); poly(c,P,W_); poly(c,star(W*.7,H*.48,560,.22),K); poly(c,star(W*.7,H*.48,430,.22),R); poly(c,star(W*.7,H*.48,385,.22),K)
    mask(c,W*.7,H*.5,300,-.14)
    poly(c,[(0,H*.8),(W,H*.63),(W,H*.67),(0,H*.85)],W_); poly(c,[(0,H*.82),(W,H*.655),(W,H),(0,H)],K)
    dots(c,0,H*.7,W,H,26,lambda x,y:max(0,9*(y/H-.78)*3.2) if y>H*.82-(x/W)*H*.165+14 else 0,R,.8)
    ransom(c,'TAKE YOUR HEART',150,H*.9,150,3,-.114); s.write_to_png(OUT+'persona5-take-your-heart.png')
def w2():
    s,c,W,H=base(); poly(c,[(0,0),(W,0),(W,H),(0,H)],K); burst(c,W*.5,H*.95,26,R,0,1); burst(c,W*.5,H*.95,26,K,.06,.55)
    c.set_source_rgb(*W_); c.arc(W*.5,H*.46,400,0,7); c.fill(); c.set_source_rgb(*R); c.arc(W*.5,H*.46,376,0,7); c.fill(); dots(c,W*.3,H*.15,W*.7,H*.8,24,lambda x,y:(9*max(0,(y-H*.3)/(H*.45)) if math.hypot(x-W*.5,y-H*.46)<370 else 0),K,.8)
    mask(c,W*.5,H*.44,330,.0)
    skyline(c,W,H,H*.86,4,DK,1,.3); skyline(c,W,H,H*.93,9,K,1,.26); s.write_to_png(OUT+'persona5-phantom-city.png')
def w3():
    s,c,W,H=base(); poly(c,[(0,0),(W,0),(W,H),(0,H)],K); dots(c,0,0,W,H,34,lambda x,y:10*max(0,x/W-.35),R,.7)
    for i,(x,col) in enumerate([(0.0,R),(.36,W_),(.385,R),(.46,W_)]):
        ww=[.34,.012,.06,.006][i]*W; poly(c,[(x*W+260,0),(x*W+ww+260,0),(x*W+ww-260,H),(x*W-260 if i else -300,H)] if i else [(0,0),(ww+260,0),(ww-260,H),(0,H)],col)
    rnd=random.Random(2)
    for _ in range(26):
        x,y,r=rnd.uniform(.5,1)*W,rnd.uniform(0,1)*H,rnd.uniform(14,90); t=rnd.uniform(0,6); poly(c,star(x,y,r*1.25,t),W_); poly(c,star(x,y,r,t),rnd.choice([R,K]))
    ransom(c,'PHANTOM THIEVES',W*.1,H*.62,170,11,-.1); s.write_to_png(OUT+'persona5-calling-card.png')
N=240
def frame(i):
    W,H=1920,1080; s,c,_,_=base(W,H); t=i/N; poly(c,[(0,0),(W,0),(W,H),(0,H)],R); burst(c,W*.5,H*.95,24,DK,t*2*math.pi/24*2,.8)
    dots(c,0,0,W+40,H,28,lambda x,y:max(0,9.5*(1-y/H*1.5)),K,.5,ox=-(t*28*4%28)+28)
    rnd=random.Random(7)
    for _ in range(22):
        x0,y0,r,sp,ro=rnd.random(),rnd.random(),rnd.uniform(14,70),rnd.choice([1,1,2]),rnd.choice([-1,1])
        y=((y0-t*sp)%1)*(H+240)-120; x=x0*W+40*math.sin(2*math.pi*(t+x0)); a=ro*2*math.pi/5*t*2+x0*6
        poly(c,star(x,y,r*1.3,a),W_); poly(c,star(x,y,r,a),K)
    poly(c,[(0,H*.78),(W,H*.66),(W,H*.685),(0,H*.82)],W_); skyline(c,W,H,H*.83,4,DK,1,.22); skyline(c,W,H,H*.9,9,K,1,.2)
    mask(c,W*.5,H*.42+12*math.sin(2*math.pi*t),250,.05*math.sin(2*math.pi*t)); return bytes(s.get_data())
def video():
    p=subprocess.Popen(['ffmpeg','-y','-loglevel','error','-f','rawvideo','-pix_fmt','bgr0','-s','1920x1080','-r','30','-i','-','-c:v','libx264','-threads','8','-crf','19','-pix_fmt','yuv420p','-movflags','+faststart',OUT+'persona5-animado.mp4'],stdin=subprocess.PIPE)
    with Pool(10) as P:
        for b in P.imap(frame,range(N),chunksize=4): p.stdin.write(b)
    p.stdin.close(); print('ffmpeg',p.wait())
if __name__=='__main__': w1(); w2(); w3(); video() if 'novideo' not in sys.argv else None
