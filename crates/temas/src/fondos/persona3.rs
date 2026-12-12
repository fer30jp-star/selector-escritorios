//! Fondos Persona 3 (2560x1440) y un bucle animado (1080p30): luna, mar, burbujas y la Hora Oscura.

use std::f64::consts::PI;

use anyhow::Result;
use cairo::{Context, FontSlant, FontWeight, LinearGradient, RadialGradient};

use super::*;
use crate::azar::Azar;

const NOCHE: Rgb = [0.024, 0.063, 0.165];
const HONDO: Rgb = [0.008, 0.03, 0.09];
const AZUL: Rgb = [0.118, 0.608, 1.0];
const CIAN: Rgb = [0.36, 0.88, 1.0];
const BLANCO: Rgb = [0.918, 0.965, 1.0];
const LUNA: Rgb = [1.0, 0.95, 0.72];
const VERDE: Rgb = [0.24, 1.0, 0.64];
const CUADROS: usize = 240;
/// Vuelta completa con los decimales del dibujo original; con todos, los fondos cambiarían un poco.
#[expect(clippy::approx_constant, reason = "el original usa 6.283")]
const VUELTA: f64 = 6.283;
const W: f64 = 2560.0;
const H: f64 = 1440.0;

pub fn imagenes() -> Result<()> {
    luna_llena()?;
    hora_oscura()?;
    agua()
}

pub fn animado() -> Result<()> {
    println!("ffmpeg {}", video("persona3-animado.mp4", CUADROS, "19", cuadro)?);
    Ok(())
}

/// Degradado de arriba abajo.
fn caida(y0: f64, h: f64, paradas: &[(f64, Rgb)]) -> LinearGradient {
    let g = LinearGradient::new(0.0, y0, 0.0, h);
    for &(t, [r, v, a]) in paradas {
        g.add_color_stop_rgb(t, r, v, a);
    }
    g
}

fn cielo(c: &Context, h: f64, [arriba, medio, abajo]: [Rgb; 3], verde: f64) -> Result<()> {
    c.set_source(caida(0.0, h, &[(0.0, arriba), (0.6, medio), (1.0, abajo)]))?;
    c.paint()?;
    if verde != 0.0 {
        // la Hora Oscura tiñe el cielo de verde
        color(c, VERDE, verde);
        c.paint()?;
    }
    Ok(())
}

const CIELO: [Rgb; 3] = [HONDO, [0.04, 0.16, 0.42], NOCHE];

fn luna(c: &Context, x: f64, y: f64, r: f64, halo: f64) -> Result<()> {
    for k in (1..=10).rev().map(f64::from) {
        color(c, LUNA, halo * 0.05 * (11.0 - k) / 10.0);
        c.arc(x, y, r * (1.0 + k * 0.12), 0.0, 7.0);
        c.fill()?;
    }
    let g = RadialGradient::new(x - r * 0.3, y - r * 0.3, r * 0.1, x, y, r);
    g.add_color_stop_rgb(0.0, 1.0, 0.98, 0.86);
    g.add_color_stop_rgb(1.0, LUNA[0], LUNA[1], LUNA[2]);
    c.set_source(&g)?;
    c.arc(x, y, r, 0.0, 7.0);
    c.fill()?;
    // mares de la luna, apenas marcados
    let mut rnd = Azar::new(3);
    for _ in 0..9 {
        let (a, d, rr) = (rnd.entre(0.0, 6.3), rnd.entre(0.0, r * 0.6), rnd.entre(r * 0.07, r * 0.2));
        disco(c, x + d * a.cos(), y + d * a.sin(), rr, [0.85, 0.78, 0.55, 0.25])?;
    }
    Ok(())
}

/// `torre`: sitio y alto de la torre retorcida que nace de la ciudad.
fn ciudad(c: &Context, (w, h): P, base: f64, semilla: u32, col: Rgb, alto: f64, torre: Option<P>) -> Result<()> {
    let mut rnd = Azar::new(semilla);
    let mut x = -20.0;
    while x < w {
        let an = rnd.entero(50, 150);
        let al = h * rnd.entre(0.03, alto);
        color(c, col, 1.0);
        caja(c, x, base - al, an, al + 4.0)?;
        if rnd.real() < 0.5 {
            // ventanas encendidas
            color(c, LUNA, 0.35);
            for wy in ((base - al + 10.0) as i32..(base - 8.0) as i32).step_by(18) {
                for wx in ((x + 8.0) as i32..(x + an - 8.0) as i32).step_by(16) {
                    if rnd.real() < 0.18 {
                        caja(c, f64::from(wx), f64::from(wy), 6.0, 8.0)?;
                    }
                }
            }
        }
        x += an + rnd.entero(-10, 6);
    }
    if let Some((tx, th)) = torre {
        color(c, col, 1.0);
        c.new_path();
        let punto = |i: i32, lado: f64| {
            let t = f64::from(i) / 40.0;
            let ww = 260.0 * (1.0 - t).powf(1.2) + 8.0;
            let x0 = tx + 40.0 * (t * 9.0).sin();
            c.line_to(x0 + lado * (ww / 2.0), base - t * th);
        };
        (0..=40).for_each(|i| punto(i, -1.0));
        (0..=40).rev().for_each(|i| punto(i, 1.0));
        c.close_path();
        c.fill()?;
    }
    Ok(())
}

fn mar(c: &Context, (w, h): P, y0: f64, mx: f64, mr: f64, t: f64) -> Result<()> {
    c.set_source(caida(y0, h, &[(0.0, [0.03, 0.12, 0.33]), (1.0, [0.01, 0.04, 0.12])]))?;
    caja(c, 0.0, y0, w, h - y0)?;
    // reflejo de la luna en franjas que se mueven
    let mut rnd = Azar::new(11);
    for i in (0..46).map(f64::from) {
        let y = y0 + 6.0 + i * (h - y0) / 46.0;
        let k = i / 46.0;
        let an = mr * (1.6 - k * 0.9) * (0.6 + 0.4 * (i * 1.7 + t * VUELTA * 2.0).sin());
        color(c, LUNA, 0.55 * (1.0 - k));
        caja(c, mx - an / 2.0 + rnd.entre(-20.0, 20.0), y, an, 3.0 + k * 5.0)?;
    }
    color(c, CIAN, 0.6);
    caja(c, 0.0, y0, w, 2.0)
}

fn burbujas(c: &Context, (w, h): P, n: usize, semilla: u32, t: f64, a: f64, rmax: f64) -> Result<()> {
    let mut rnd = Azar::new(semilla);
    for _ in 0..n {
        let (x0, y0, r, sp) = (rnd.real(), rnd.real(), rnd.entre(4.0, rmax), rnd.entre(0.5, 1.6));
        let y = vuelta(y0 - t * sp) * (h + 100.0) - 50.0;
        let x = x0 * w + 18.0 * (VUELTA * (t * 2.0 + x0)).sin();
        color(c, CIAN, a);
        c.set_line_width((r * 0.08).max(1.2));
        c.arc(x, y, r, 0.0, 7.0);
        c.stroke()?;
        let [r1, g1, b1] = BLANCO;
        disco(c, x - r * 0.35, y - r * 0.35, r * 0.18, [r1, g1, b1, a * 0.9])?;
    }
    Ok(())
}

fn cristales(c: &Context, semilla: u32, n: usize) -> Result<()> {
    let mut rnd = Azar::new(semilla);
    for _ in 0..n {
        let (x, y, s, a) = (rnd.entre(0.0, W), rnd.entre(0.0, H), rnd.entre(40.0, 220.0), rnd.entre(0.0, 6.3));
        let p: Vec<P> = (0..3)
            .map(f64::from)
            .map(|k| (x + s * (a + k * 2.1 + rnd.entre(-0.4, 0.4)).cos(), y + s * (a + k * 2.1 + rnd.entre(-0.4, 0.4)).sin()))
            .collect();
        crate::comun::ruta(c, &p);
        color(c, CIAN, 0.08);
        c.fill_preserve()?;
        color(c, BLANCO, 0.35);
        c.set_line_width(2.0);
        c.stroke()?;
    }
    Ok(())
}

/// Reloj parado a medianoche.
fn reloj(c: &Context, x: f64, y: f64, r: f64, col: Rgb, a: f64) -> Result<()> {
    c.set_line_width(6.0);
    color(c, col, a);
    c.arc(x, y, r, 0.0, 7.0);
    c.stroke()?;
    for i in 0..12 {
        let t = f64::from(i) * PI / 6.0;
        let k = if i % 3 != 0 { 0.86 } else { 0.78 };
        c.move_to(x + r * k * t.sin(), y - r * k * t.cos());
        c.line_to(x + r * 0.95 * t.sin(), y - r * 0.95 * t.cos());
        c.stroke()?;
    }
    for (largo, grosor) in [(0.55, 9.0), (0.8, 5.0)] {
        c.set_line_width(grosor);
        c.move_to(x, y);
        c.line_to(x, y - r * largo);
        c.stroke()?;
    }
    Ok(())
}

fn titulo(c: &Context, txt: &str, x: f64, y: f64, tam: f64, giro: f64) -> Result<()> {
    c.save()?;
    c.translate(x, y);
    c.rotate(giro);
    c.select_font_face("Barlow Condensed", FontSlant::Italic, FontWeight::Bold);
    c.set_font_size(tam);
    for (col, d) in [(AZUL, tam * 0.06), (BLANCO, 0.0)] {
        color(c, col, 1.0);
        c.move_to(d, d);
        c.show_text(txt)?;
    }
    c.restore()?;
    Ok(())
}

/// Luna llena sobre el mar y la ciudad.
fn luna_llena() -> Result<()> {
    let l = Lienzo::new(2560, 1440)?;
    let c = &l.c;
    cielo(c, H, CIELO, 0.0)?;
    luna(c, W * 0.68, H * 0.3, 300.0, 0.35)?;
    ciudad(c, (W, H), H * 0.7, 4, [0.03, 0.08, 0.2], 0.2, Some((W * 0.3, H * 0.62)))?;
    ciudad(c, (W, H), H * 0.72, 9, [0.015, 0.04, 0.1], 0.12, None)?;
    mar(c, (W, H), H * 0.72, W * 0.68, 300.0, 0.0)?;
    burbujas(c, (W, H), 30, 5, 0.0, 0.3, 34.0)?;
    titulo(c, "MEMENTO MORI", 140.0, H * 0.92, 170.0, 0.0)?;
    l.png(salida("persona3-luna.png")?)
}

/// La Hora Oscura: cielo verde, luna gigante, reloj parado a medianoche.
fn hora_oscura() -> Result<()> {
    let l = Lienzo::new(2560, 1440)?;
    let c = &l.c;
    cielo(c, H, [[0.01, 0.05, 0.04], [0.05, 0.2, 0.15], [0.01, 0.05, 0.06]], 0.05)?;
    luna(c, W * 0.5, H * 0.42, 470.0, 0.6)?;
    reloj(c, W * 0.5, H * 0.42, 380.0, [0.05, 0.12, 0.1], 0.55)?;
    ciudad(c, (W, H), H * 0.88, 2, [0.01, 0.04, 0.03], 0.3, Some((W * 0.82, H * 0.8)))?;
    c.set_source_rgba(0.5, 0.0, 0.0, 0.25); // charcos rojizos
    caja(c, 0.0, H * 0.88, W, H * 0.12)?;
    titulo(c, "HORA OSCURA", W * 0.07, H * 0.2, 150.0, -0.06)?;
    l.png(salida("persona3-hora-oscura.png")?)
}

/// Bajo el agua: cristales y burbujas.
fn agua() -> Result<()> {
    let l = Lienzo::new(2560, 1440)?;
    let c = &l.c;
    cielo(c, H, [[0.05, 0.3, 0.65], [0.03, 0.15, 0.4], HONDO], 0.0)?;
    let mut rnd = Azar::new(8);
    let [r, g, b] = BLANCO;
    for _ in 0..14 {
        // rayos de luz desde la superficie
        let (x, w) = (rnd.entre(0.0, W), rnd.entre(60.0, 220.0));
        let luz = LinearGradient::new(0.0, 0.0, 0.0, H);
        luz.add_color_stop_rgba(0.0, r, g, b, 0.18);
        luz.add_color_stop_rgba(1.0, r, g, b, 0.0);
        c.set_source(&luz)?;
        c.new_path();
        c.move_to(x, 0.0);
        c.line_to(x + w, 0.0);
        c.line_to(x + w * 2.5 + 200.0, H);
        c.line_to(x + 200.0, H);
        c.close_path();
        c.fill()?;
    }
    cristales(c, 3, 18)?;
    burbujas(c, (W, H), 70, 2, 0.0, 0.55, 60.0)?;
    titulo(c, "BAJO LA SUPERFICIE", W * 0.4, H * 0.87, 160.0, -0.05)?;
    l.png(salida("persona3-agua.png")?)
}

pub fn cuadro(i: usize) -> Result<Vec<u8>> {
    let d @ (w, h) = (f64::from(AN), f64::from(AL));
    let l = Lienzo::new(AN, AL)?;
    let c = &l.c;
    let t = i as f64 / CUADROS as f64;
    cielo(c, h, CIELO, 0.0)?;
    luna(c, w * 0.7, h * 0.3, 210.0, 0.35)?;
    ciudad(c, d, h * 0.7, 4, [0.03, 0.08, 0.2], 0.2, Some((w * 0.28, h * 0.6)))?;
    mar(c, d, h * 0.72, w * 0.7, 210.0, t)?;
    burbujas(c, d, 40, 5, t, 0.4, 34.0)?;
    l.datos()
}
