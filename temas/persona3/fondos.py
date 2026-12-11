#!/usr/bin/env python3
"""Fondos Persona 3 (2560x1440) y un bucle animado (1080p30): luna, mar, burbujas y la Hora Oscura. Solo CPU."""
import cairo, math, random, os, sys, subprocess
from multiprocessing import Pool
OUT = os.path.expanduser('~/Pictures/Wallpapers/')
NAV, DEEP, BLU, CYA, WHT, MOON, GRN = (.024, .063, .165), (.008, .03, .09), (.118, .608, 1), (.36, .88, 1), (.918, .965, 1), (1, .95, .72), (.24, 1, .64)


def base(W=2560, H=1440):
    s = cairo.ImageSurface(cairo.FORMAT_RGB24, W, H)
    return s, cairo.Context(s), W, H


def cielo(c, W, H, top=DEEP, mid=(.04, .16, .42), bot=NAV, verde=0):
    g = cairo.LinearGradient(0, 0, 0, H)
    g.add_color_stop_rgb(0, *top); g.add_color_stop_rgb(.6, *mid); g.add_color_stop_rgb(1, *bot)
    c.set_source(g); c.paint()
    if verde:  # la Hora Oscura tiñe el cielo de verde
        c.set_source_rgba(*GRN, verde); c.paint()


def luna(c, x, y, r, halo=.35):
    for k in range(10, 0, -1):
        c.set_source_rgba(*MOON, halo * .05 * (11 - k) / 10); c.arc(x, y, r * (1 + k * .12), 0, 7); c.fill()
    g = cairo.RadialGradient(x - r * .3, y - r * .3, r * .1, x, y, r)
    g.add_color_stop_rgb(0, 1, .98, .86); g.add_color_stop_rgb(1, *MOON)
    c.set_source(g); c.arc(x, y, r, 0, 7); c.fill()
    rnd = random.Random(3)  # mares de la luna, apenas marcados
    for _ in range(9):
        a, d, rr = rnd.uniform(0, 6.3), rnd.uniform(0, r * .6), rnd.uniform(r * .07, r * .2)
        c.set_source_rgba(.85, .78, .55, .25); c.arc(x + d * math.cos(a), y + d * math.sin(a), rr, 0, 7); c.fill()


def ciudad(c, W, base_y, seed, col, a=1, alto=.22, H=1440, torre=None):
    rnd = random.Random(seed); x = -20
    while x < W:
        w = rnd.randint(50, 150); h = H * rnd.uniform(.03, alto)
        c.set_source_rgba(*col, a); c.rectangle(x, base_y - h, w, h + 4); c.fill()
        if rnd.random() < .5:  # ventanas encendidas
            c.set_source_rgba(*MOON, .35 * a)
            for wy in range(int(base_y - h + 10), int(base_y - 8), 18):
                for wx in range(int(x + 8), int(x + w - 8), 16):
                    if rnd.random() < .18: c.rectangle(wx, wy, 6, 8); c.fill()
        x += w + rnd.randint(-10, 6)
    if torre:  # torre retorcida que nace de la ciudad
        tx, th = torre
        c.set_source_rgba(*col, a); c.new_path(); n = 40
        for i in range(n + 1):
            t = i / n; ww = 260 * (1 - t) ** 1.2 + 8; x0 = tx + 40 * math.sin(t * 9)
            c.line_to(x0 - ww / 2, base_y - t * th)
        for i in range(n, -1, -1):
            t = i / n; ww = 260 * (1 - t) ** 1.2 + 8; x0 = tx + 40 * math.sin(t * 9)
            c.line_to(x0 + ww / 2, base_y - t * th)
        c.close_path(); c.fill()


def mar(c, W, H, y0, mx, mr, t=0):
    g = cairo.LinearGradient(0, y0, 0, H)
    g.add_color_stop_rgb(0, .03, .12, .33); g.add_color_stop_rgb(1, .01, .04, .12)
    c.set_source(g); c.rectangle(0, y0, W, H - y0); c.fill()
    rnd = random.Random(11)
    for i in range(46):  # reflejo de la luna en franjas que se mueven
        y = y0 + 6 + i * (H - y0) / 46; k = i / 46
        w = mr * (1.6 - k * .9) * (0.6 + .4 * math.sin(i * 1.7 + t * 6.283 * 2))
        c.set_source_rgba(*MOON, .55 * (1 - k)); c.rectangle(mx - w / 2 + rnd.uniform(-20, 20), y, w, 3 + k * 5); c.fill()
    c.set_source_rgba(*CYA, .6); c.rectangle(0, y0, W, 2); c.fill()


def burbujas(c, W, H, n, seed, t=0, a=.5, rmax=34):
    rnd = random.Random(seed)
    for _ in range(n):
        x0, y0, r, sp = rnd.random(), rnd.random(), rnd.uniform(4, rmax), rnd.uniform(.5, 1.6)
        y = ((y0 - t * sp) % 1) * (H + 100) - 50; x = x0 * W + 18 * math.sin(6.283 * (t * 2 + x0))
        c.set_source_rgba(*CYA, a); c.set_line_width(max(1.2, r * .08)); c.arc(x, y, r, 0, 7); c.stroke()
        c.set_source_rgba(*WHT, a * .9); c.arc(x - r * .35, y - r * .35, r * .18, 0, 7); c.fill()


def cristales(c, W, H, seed, n=14):
    rnd = random.Random(seed)
    for _ in range(n):
        x, y, s, a = rnd.uniform(0, W), rnd.uniform(0, H), rnd.uniform(40, 220), rnd.uniform(0, 6.3)
        P = [(x + s * math.cos(a + k * 2.1 + rnd.uniform(-.4, .4)), y + s * math.sin(a + k * 2.1 + rnd.uniform(-.4, .4))) for k in range(3)]
        c.new_path(); [c.line_to(*p) for p in P]; c.close_path()
        c.set_source_rgba(*CYA, .08); c.fill_preserve(); c.set_source_rgba(*WHT, .35); c.set_line_width(2); c.stroke()


def reloj(c, x, y, r, h=0, m=0, a=.5, col=WHT):
    c.set_line_width(6); c.set_source_rgba(*col, a); c.arc(x, y, r, 0, 7); c.stroke()
    for i in range(12):
        t = i * math.pi / 6; k = .86 if i % 3 else .78
        c.move_to(x + r * k * math.sin(t), y - r * k * math.cos(t)); c.line_to(x + r * .95 * math.sin(t), y - r * .95 * math.cos(t)); c.stroke()
    for ang, L, lw in ((h / 12 * 6.283, .55, 9), (m / 60 * 6.283, .8, 5)):
        c.set_line_width(lw); c.move_to(x, y); c.line_to(x + r * L * math.sin(ang), y - r * L * math.cos(ang)); c.stroke()


def titulo(c, txt, x, y, size, rot=0):
    c.save(); c.translate(x, y); c.rotate(rot)
    c.select_font_face('Barlow Condensed', cairo.FONT_SLANT_ITALIC, cairo.FONT_WEIGHT_BOLD); c.set_font_size(size)
    c.set_source_rgb(*BLU); c.move_to(size * .06, size * .06); c.show_text(txt)
    c.set_source_rgb(*WHT); c.move_to(0, 0); c.show_text(txt); c.restore()


def w1():  # luna llena sobre el mar y la ciudad
    s, c, W, H = base(); cielo(c, W, H)
    luna(c, W * .68, H * .3, 300)
    ciudad(c, W, H * .7, 4, (.03, .08, .2), 1, .2, H, torre=(W * .3, H * .62))
    ciudad(c, W, H * .72, 9, (.015, .04, .1), 1, .12, H)
    mar(c, W, H, H * .72, W * .68, 300)
    burbujas(c, W, H, 30, 5, a=.3)
    titulo(c, 'MEMENTO MORI', 140, H * .92, 170); s.write_to_png(OUT + 'persona3-luna.png')


def w2():  # la Hora Oscura: cielo verde, luna gigante, reloj parado a medianoche
    s, c, W, H = base(); cielo(c, W, H, (.01, .05, .04), (.05, .2, .15), (.01, .05, .06), verde=.05)
    luna(c, W * .5, H * .42, 470, .6)
    reloj(c, W * .5, H * .42, 380, 0, 0, .55, (.05, .12, .1))
    ciudad(c, W, H * .88, 2, (.01, .04, .03), 1, .3, H, torre=(W * .82, H * .8))
    c.set_source_rgba(.5, 0, 0, .25); c.rectangle(0, H * .88, W, H * .12); c.fill()  # charcos rojizos
    titulo(c, 'HORA OSCURA', W * .07, H * .2, 150, -.06); s.write_to_png(OUT + 'persona3-hora-oscura.png')


def w3():  # bajo el agua: cristales y burbujas
    s, c, W, H = base(); cielo(c, W, H, (.05, .3, .65), (.03, .15, .4), DEEP)
    rnd = random.Random(8)
    for i in range(14):  # rayos de luz desde la superficie
        x = rnd.uniform(0, W); w = rnd.uniform(60, 220)
        g = cairo.LinearGradient(0, 0, 0, H); g.add_color_stop_rgba(0, *WHT, .18); g.add_color_stop_rgba(1, *WHT, 0)
        c.set_source(g); c.new_path(); c.move_to(x, 0); c.line_to(x + w, 0); c.line_to(x + w * 2.5 + 200, H); c.line_to(x + 200, H); c.close_path(); c.fill()
    cristales(c, W, H, 3, 18); burbujas(c, W, H, 70, 2, a=.55, rmax=60)
    titulo(c, 'BAJO LA SUPERFICIE', W * .4, H * .87, 160, -.05); s.write_to_png(OUT + 'persona3-agua.png')


N = 240


def frame(i):
    W, H = 1920, 1080; s, c, _, _ = base(W, H); t = i / N
    cielo(c, W, H); luna(c, W * .7, H * .3, 210)
    ciudad(c, W, H * .7, 4, (.03, .08, .2), 1, .2, H, torre=(W * .28, H * .6))
    mar(c, W, H, H * .72, W * .7, 210, t)
    burbujas(c, W, H, 40, 5, t, .4)
    return bytes(s.get_data())


def video():
    p = subprocess.Popen(['ffmpeg', '-y', '-loglevel', 'error', '-f', 'rawvideo', '-pix_fmt', 'bgr0', '-s', '1920x1080', '-r', '30', '-i', '-', '-c:v', 'libx264', '-threads', '8',
                          '-crf', '19', '-pix_fmt', 'yuv420p', '-movflags', '+faststart', OUT + 'persona3-animado.mp4'], stdin=subprocess.PIPE)
    with Pool(10) as P:
        for b in P.imap(frame, range(N), chunksize=4): p.stdin.write(b)
    p.stdin.close(); print('ffmpeg', p.wait())


if __name__ == '__main__':
    w1(); w2(); w3()
    if 'novideo' not in sys.argv: video()
