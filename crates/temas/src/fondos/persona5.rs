//! Fondos Persona 5 (2560x1440) y un bucle animado (1080p30).

use std::f64::consts::PI;

use anyhow::Result;
use cairo::{Context, FontSlant, FontWeight, LineJoin};

use super::*;
use crate::azar::Azar;

const ROJO: Rgb = [0.902, 0.0, 0.07];
const NEGRO: Rgb = [0.043, 0.043, 0.043];
const BLANCO: Rgb = [0.965, 0.957, 0.937];
const VINO: Rgb = [0.56, 0.0, 0.047];
const CUADROS: usize = 240;

pub fn imagenes() -> Result<()> {
    corazon()?;
    ciudad_fantasma()?;
    tarjeta()
}

pub fn animado() -> Result<()> {
    println!("ffmpeg {}", video("persona5-animado.mp4", CUADROS, "19", cuadro)?);
    Ok(())
}

fn estrella(cx: f64, cy: f64, r: f64, giro: f64) -> Vec<P> {
    (0..10)
        .map(|i| {
            let (d, a) = (if i % 2 == 0 { r } else { r * 0.42 }, giro - PI / 2.0 + f64::from(i) * PI / 5.0);
            (cx + d * a.cos(), cy + d * a.sin())
        })
        .collect()
}

fn rayos(c: &Context, (cx, cy): P, n: i32, col: Rgb, giro: f64, a: f64) -> Result<()> {
    const L: f64 = 3000.0;
    let n_ = f64::from(n);
    for i in 0..n {
        let t = giro + f64::from(i) * 2.0 * PI / n_;
        let d = PI / n_ / 2.0;
        poligono(c, &[(cx, cy), (cx + L * (t - d).cos(), cy + L * (t - d).sin()), (cx + L * (t + d).cos(), cy + L * (t + d).sin())], col, a)?;
    }
    Ok(())
}

/// Trama de puntos: `radio` da el tamaño de cada uno según su sitio.
fn puntos(c: &Context, [x0, y0, x1, y1]: [f64; 4], paso: f64, radio: impl Fn(f64, f64) -> f64, col: Rgb, a: f64, ox: f64) -> Result<()> {
    color(c, col, a);
    let (mut j, mut y) = (0, y0);
    while y < y1 {
        let mut x = x0 + if j % 2 == 1 { paso / 2.0 } else { 0.0 } - ox;
        while x < x1 {
            let r = radio(x, y);
            if r > 0.4 {
                c.new_sub_path();
                c.arc(x, y, r, 0.0, 2.0 * PI);
            }
            x += paso;
        }
        y += paso * 0.5;
        j += 1;
    }
    c.fill()?;
    Ok(())
}

/// Texto de nota de rescate: cada letra recortada de una revista distinta.
fn rescate(c: &Context, txt: &str, (x, y): P, tam: f64, semilla: u32, giro: f64) -> Result<()> {
    let mut rnd = Azar::new(semilla);
    c.save()?;
    c.translate(x, y);
    c.rotate(giro);
    let mut px = 0.0;
    for ch in txt.chars() {
        if ch == ' ' {
            px += tam * 0.35;
            continue;
        }
        let ch = ch.to_string();
        let s = tam * rnd.entre(0.85, 1.2);
        c.select_font_face(rnd.uno(&["Anton", "Bebas Neue", "Anton"]), FontSlant::Normal, FontWeight::Normal);
        c.set_font_size(s);
        let e = c.text_extents(&ch)?;
        let (fondo, letra) = rnd.uno(&[(BLANCO, NEGRO), (NEGRO, BLANCO), (ROJO, BLANCO), (BLANCO, ROJO)]);
        let p = s * 0.13;
        c.save()?;
        c.translate(px + e.width() / 2.0 + p, -s * 0.4);
        c.rotate(rnd.entre(-0.12, 0.12));
        let (hw, hh) = (e.width() / 2.0 + p, e.height() / 2.0 + p);
        let mut j = || rnd.entre(-p * 0.5, p * 0.5);
        let papel = [(-hw + j(), -hh + j()), (hw + j(), -hh + j()), (hw + j(), hh + j()), (-hw + j(), hh + j())];
        poligono(c, &papel.map(|(a, b)| (a + tam * 0.06, b + tam * 0.06)), [0.0; 3], 0.8)?;
        poligono(c, &papel.map(|(a, b)| (a * 1.07, b * 1.07)), if fondo != BLANCO { BLANCO } else { NEGRO }, 1.0)?;
        poligono(c, &papel, fondo, 1.0)?;
        color(c, letra, 1.0);
        c.move_to(-e.width() / 2.0 - e.x_bearing(), -e.height() / 2.0 - e.y_bearing());
        c.show_text(&ch)?;
        c.restore()?;
        px += e.width() + 2.0 * p + tam * 0.04;
    }
    c.restore()?;
    Ok(())
}

/// Antifaz de ladrón.
fn antifaz(c: &Context, cx: f64, cy: f64, s: f64, giro: f64) -> Result<()> {
    let forma = || {
        c.new_path();
        c.move_to(0., -0.18);
        c.curve_to(0.25, -0.42, 0.7, -0.5, 1.25, -0.62);
        c.curve_to(1.12, -0.2, 1.05, 0.1, 0.8, 0.3);
        c.curve_to(0.55, 0.46, 0.25, 0.34, 0.1, 0.08);
        c.line_to(0., 0.3);
        c.line_to(-0.1, 0.08);
        c.curve_to(-0.25, 0.34, -0.55, 0.46, -0.8, 0.3);
        c.curve_to(-1.05, 0.1, -1.12, -0.2, -1.25, -0.62);
        c.curve_to(-0.7, -0.5, -0.25, -0.42, 0., -0.18);
        c.close_path();
    };
    c.save()?;
    c.translate(cx, cy);
    c.rotate(giro);
    c.scale(s, s);
    c.set_line_join(LineJoin::Miter);
    forma();
    color(c, NEGRO, 1.0);
    c.set_line_width(0.16);
    c.stroke()?;
    forma();
    color(c, BLANCO, 1.0);
    c.fill()?;
    for g in [1.0, -1.0] {
        c.new_path();
        c.move_to(g * 0.2, -0.04);
        c.curve_to(g * 0.35, -0.25, g * 0.6, -0.25, g * 0.85, -0.28);
        c.curve_to(g * 0.75, 0., g * 0.45, 0.16, g * 0.2, -0.04);
        c.close_path();
        color(c, NEGRO, 1.0);
        c.fill()?;
        poligono(c, &[(g * 0.98, -0.46), (g * 1.14, -0.53), (g * 0.9, 0.14), (g * 0.8, 0.2)], ROJO, 1.0)?;
    }
    c.restore()?;
    Ok(())
}

fn edificios(c: &Context, (w, h): P, base: f64, semilla: u32, col: Rgb, alto: f64) -> Result<()> {
    let mut rnd = Azar::new(semilla);
    let mut x = -20.0;
    while x < w {
        let an = rnd.entero(60, 170);
        let al = h * rnd.entre(0.06, alto);
        let d = rnd.entre(-18.0, 18.0);
        poligono(c, &[(x, h), (x, base - al), (x + an, base - al + d), (x + an, h)], col, 1.0)?;
        x += an - rnd.entero(0, 25);
    }
    Ok(())
}

const W: f64 = 2560.0;
const H: f64 = 1440.0;

fn corazon() -> Result<()> {
    let l = Lienzo::new(2560, 1440)?;
    let c = &l.c;
    poligono(c, &[(0., 0.), (W, 0.), (W, H), (0., H)], ROJO, 1.0)?;
    rayos(c, (W * 0.68, H * 0.5), 18, VINO, 0.1, 0.75)?;
    puntos(c, [0., 0., W, H], 30.0, |x, y| (11.0 * (1.0 - (x / W * 0.9 + y / H * 0.5))).max(0.0), NEGRO, 0.55, 0.0)?;
    let p = estrella(W * 0.7, H * 0.48, 620.0, 0.22);
    poligono(c, &p.iter().map(|(a, b)| (a + 26.0, b + 30.0)).collect::<Vec<_>>(), VINO, 1.0)?;
    poligono(c, &p, BLANCO, 1.0)?;
    for (r, col) in [(560.0, NEGRO), (430.0, ROJO), (385.0, NEGRO)] {
        poligono(c, &estrella(W * 0.7, H * 0.48, r, 0.22), col, 1.0)?;
    }
    antifaz(c, W * 0.7, H * 0.5, 300.0, -0.14)?;
    poligono(c, &[(0., H * 0.8), (W, H * 0.63), (W, H * 0.67), (0., H * 0.85)], BLANCO, 1.0)?;
    poligono(c, &[(0., H * 0.82), (W, H * 0.655), (W, H), (0., H)], NEGRO, 1.0)?;
    let pie = |x: f64, y: f64| if y > H * 0.82 - (x / W) * H * 0.165 + 14.0 { (9.0 * (y / H - 0.78) * 3.2).max(0.0) } else { 0.0 };
    puntos(c, [0., H * 0.7, W, H], 26.0, pie, ROJO, 0.8, 0.0)?;
    rescate(c, "TAKE YOUR HEART", (150.0, H * 0.9), 150.0, 3, -0.114)?;
    l.png(salida("persona5-take-your-heart.png")?)
}

fn ciudad_fantasma() -> Result<()> {
    let l = Lienzo::new(2560, 1440)?;
    let c = &l.c;
    poligono(c, &[(0., 0.), (W, 0.), (W, H), (0., H)], NEGRO, 1.0)?;
    rayos(c, (W * 0.5, H * 0.95), 26, ROJO, 0.0, 1.0)?;
    rayos(c, (W * 0.5, H * 0.95), 26, NEGRO, 0.06, 0.55)?;
    for (r, [a, b, d]) in [(400.0, BLANCO), (376.0, ROJO)] {
        disco(c, W * 0.5, H * 0.46, r, [a, b, d, 1.0])?;
    }
    let trama = |x: f64, y: f64| if (x - W * 0.5).hypot(y - H * 0.46) < 370.0 { 9.0 * ((y - H * 0.3) / (H * 0.45)).max(0.0) } else { 0.0 };
    puntos(c, [W * 0.3, H * 0.15, W * 0.7, H * 0.8], 24.0, trama, NEGRO, 0.8, 0.0)?;
    antifaz(c, W * 0.5, H * 0.44, 330.0, 0.0)?;
    edificios(c, (W, H), H * 0.86, 4, VINO, 0.3)?;
    edificios(c, (W, H), H * 0.93, 9, NEGRO, 0.26)?;
    l.png(salida("persona5-phantom-city.png")?)
}

fn tarjeta() -> Result<()> {
    let l = Lienzo::new(2560, 1440)?;
    let c = &l.c;
    poligono(c, &[(0., 0.), (W, 0.), (W, H), (0., H)], NEGRO, 1.0)?;
    puntos(c, [0., 0., W, H], 34.0, |x, _| 10.0 * (x / W - 0.35).max(0.0), ROJO, 0.7, 0.0)?;
    let ww = 0.34 * W;
    poligono(c, &[(0., 0.), (ww + 260., 0.), (ww - 260., H), (0., H)], ROJO, 1.0)?;
    for (x, an, col) in [(0.36, 0.012, BLANCO), (0.385, 0.06, ROJO), (0.46, 0.006, BLANCO)] {
        let ww = an * W;
        poligono(c, &[(x * W + 260., 0.), (x * W + ww + 260., 0.), (x * W + ww - 260., H), (x * W - 260., H)], col, 1.0)?;
    }
    let mut rnd = Azar::new(2);
    for _ in 0..26 {
        let (x, y, r) = (rnd.entre(0.5, 1.0) * W, rnd.entre(0.0, 1.0) * H, rnd.entre(14.0, 90.0));
        let t = rnd.entre(0.0, 6.0);
        poligono(c, &estrella(x, y, r * 1.25, t), BLANCO, 1.0)?;
        poligono(c, &estrella(x, y, r, t), rnd.uno(&[ROJO, NEGRO]), 1.0)?;
    }
    rescate(c, "PHANTOM THIEVES", (W * 0.1, H * 0.62), 170.0, 11, -0.1)?;
    l.png(salida("persona5-calling-card.png")?)
}

pub fn cuadro(i: usize) -> Result<Vec<u8>> {
    let (w, h) = (f64::from(AN), f64::from(AL));
    let l = Lienzo::new(AN, AL)?;
    let c = &l.c;
    let t = i as f64 / CUADROS as f64;
    poligono(c, &[(0., 0.), (w, 0.), (w, h), (0., h)], ROJO, 1.0)?;
    rayos(c, (w * 0.5, h * 0.95), 24, VINO, t * 2.0 * PI / 24.0 * 2.0, 0.8)?;
    puntos(c, [0., 0., w + 40., h], 28.0, |_, y| (9.5 * (1.0 - y / h * 1.5)).max(0.0), NEGRO, 0.5, -(t * 28.0 * 4.0 % 28.0) + 28.0)?;
    let mut rnd = Azar::new(7);
    for _ in 0..22 {
        let (x0, y0, r) = (rnd.real(), rnd.real(), rnd.entre(14.0, 70.0));
        let (sp, ro) = (rnd.uno(&[1.0, 1.0, 2.0]), rnd.uno(&[-1.0, 1.0]));
        let y = vuelta(y0 - t * sp) * (h + 240.0) - 120.0;
        let x = x0 * w + 40.0 * (2.0 * PI * (t + x0)).sin();
        let a = ro * 2.0 * PI / 5.0 * t * 2.0 + x0 * 6.0;
        poligono(c, &estrella(x, y, r * 1.3, a), BLANCO, 1.0)?;
        poligono(c, &estrella(x, y, r, a), NEGRO, 1.0)?;
    }
    poligono(c, &[(0., h * 0.78), (w, h * 0.66), (w, h * 0.685), (0., h * 0.82)], BLANCO, 1.0)?;
    edificios(c, (w, h), h * 0.83, 4, VINO, 0.22)?;
    edificios(c, (w, h), h * 0.9, 9, NEGRO, 0.2)?;
    antifaz(c, w * 0.5, h * 0.42 + 12.0 * (2.0 * PI * t).sin(), 250.0, 0.05 * (2.0 * PI * t).sin())?;
    l.datos()
}
