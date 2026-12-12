//! Fondos de Naruto: luna del Tsukuyomi (animada), Konoha al atardecer y Akatsuki.

use std::f64::consts::PI;

use anyhow::Result;
use cairo::{Context, FontSlant, FontWeight, Format, ImageSurface, LineCap, LinearGradient, RadialGradient};

use super::*;
use crate::azar::{suma, Azar};

const CUADROS: usize = 360;
const FW: f64 = AN as f64;
const FH: f64 = AL as f64;

pub fn imagenes() -> Result<()> {
    konoha()?;
    akatsuki()
}

pub fn animado() -> Result<()> {
    let quieto = Quieto::new()?;
    println!("ffmpeg {}", video("naruto-luna.mp4", CUADROS, "19", |i| cuadro(&quieto, i)?.datos())?);
    Ok(())
}

/// Un cuadro suelto de la luna, para verlo sin hacer el vídeo.
pub fn muestra(p: PathBuf) -> Result<()> {
    cuadro(&Quieto::new()?, 40)?.png(p)
}

// ---------------------------------------------------------------- piezas

fn degradado(c: &Context, h: f64, paradas: &[(f64, &str)]) -> Result<()> {
    let g = LinearGradient::new(0.0, 0.0, 0.0, h);
    for (p, k) in paradas {
        let [r, v, a] = unidad(k);
        g.add_color_stop_rgba(*p, r, v, a, 1.0);
    }
    c.set_source(&g)?;
    c.paint()?;
    Ok(())
}

/// Degradado radial de un color que se apaga.
fn apagado(h: &str, a: f64, [x, y, r0, r1]: [f64; 4]) -> RadialGradient {
    let g = RadialGradient::new(x, y, r0, x, y, r1);
    let [r, v, b] = unidad(h);
    g.add_color_stop_rgba(0.0, r, v, b, a);
    g.add_color_stop_rgba(1.0, r, v, b, 0.0);
    g
}

fn resplandor(c: &Context, x: f64, y: f64, r0: f64, r1: f64, h: &str, a: f64) -> Result<()> {
    c.set_source(apagado(h, a, [x, y, r0, r1]))?;
    c.arc(x, y, r1, 0.0, 7.0);
    c.fill()?;
    Ok(())
}

fn tomoe(c: &Context, x: f64, y: f64, r: f64, giro: f64, col: Rgba) -> Result<()> {
    c.save()?;
    c.translate(x, y);
    c.rotate(giro);
    disco(c, 0.0, 0.0, r, col)?;
    c.new_path();
    c.arc(0.0, 0.0, r, -PI / 2.0, PI / 2.0);
    c.curve_to(-r * 1.3, r * 1.15, -r * 2.1, r * 0.2, -r * 1.9, -r * 1.35);
    c.curve_to(-r * 1.5, -r * 0.35, -r * 0.9, -r * 0.6, 0.0, -r);
    c.close_path();
    c.fill()?;
    c.restore()?;
    Ok(())
}

/// Colina ondulada; devuelve su altura en cada x.
fn colina(c: &Context, (w, h): P, y: f64, amp: f64, semilla: u32, col: Rgba) -> Result<impl Fn(f64) -> f64> {
    let mut rnd = Azar::new(semilla);
    let ondas: Vec<[f64; 3]> = (0..6).map(|_| [rnd.entre(1.0, 9.0), rnd.entre(0.0, 7.0), rnd.entre(0.3, 1.0)]).collect();
    let altura = move |x: f64| y + amp * suma(ondas.iter().map(|[f, p, k]| k * (x / w * f * TAU / 2.0 + p).sin())) / 3.0;
    c.new_path();
    c.move_to(0.0, h);
    for i in (0..w as i32 + 9).step_by(8) {
        c.line_to(f64::from(i), altura(f64::from(i)));
    }
    c.line_to(w, h);
    c.close_path();
    color4(c, col);
    c.fill()?;
    Ok(altura)
}

fn pino(c: &Context, x: f64, y: f64, h: f64, col: Rgba) -> Result<()> {
    color4(c, col);
    for k in 0..5 {
        let t = f64::from(k) / 5.0;
        let ww = h * 0.22 * (0.35 + t * 0.65);
        let yy = y - h + h * t * 0.85;
        c.move_to(x, yy - h * 0.08);
        c.line_to(x + ww, yy + h * 0.2);
        c.line_to(x - ww, yy + h * 0.2);
        c.close_path();
        c.fill()?;
    }
    caja(c, x - h * 0.02, y - h * 0.1, h * 0.04, h * 0.14)
}

/// Hoja; `plana` la aplasta, como si girara en el aire.
fn hoja(c: &Context, x: f64, y: f64, s: f64, a: f64, col: Rgba, plana: f64) -> Result<()> {
    c.save()?;
    c.translate(x, y);
    c.rotate(a);
    c.scale(s, s * plana);
    color4(c, col);
    c.new_path();
    c.move_to(-1.0, 0.0);
    c.curve_to(-0.5, -0.75, 0.5, -0.6, 1.1, 0.0);
    c.curve_to(0.5, 0.6, -0.5, 0.75, -1.0, 0.0);
    c.close_path();
    c.fill()?;
    c.set_source_rgba(0.0, 0.0, 0.0, 0.35);
    c.set_line_width(0.09);
    c.move_to(-1.35, 0.05);
    c.line_to(0.9, 0.0);
    c.stroke()?;
    c.restore()?;
    Ok(())
}

fn torii(c: &Context, x: f64, y: f64, s: f64, col: Rgba) -> Result<()> {
    color4(c, col);
    c.new_path();
    c.move_to(x - s * 0.8, y - s * 1.3);
    c.curve_to(x - s * 0.3, y - s * 1.2, x + s * 0.3, y - s * 1.2, x + s * 0.8, y - s * 1.3);
    c.line_to(x + s * 0.74, y - s * 1.1);
    c.curve_to(x + s * 0.3, y - s * 1.04, x - s * 0.3, y - s * 1.04, x - s * 0.74, y - s * 1.1);
    c.close_path();
    c.fill()?;
    caja(c, x - s * 0.62, y - s * 0.9, s * 1.24, s * 0.1)?;
    caja(c, x - s * 0.06, y - s * 1.12, s * 0.12, s * 0.25)?;
    for g in [-1.0, 1.0] {
        c.move_to(x + g * s * 0.42, y - s * 1.12);
        c.line_to(x + g * s * 0.52, y - s * 1.12);
        c.line_to(x + g * s * 0.6, y);
        c.line_to(x + g * s * 0.48, y);
        c.close_path();
        c.fill()?;
    }
    Ok(())
}

/// Casa de aldea con tejado curvo.
fn casa_aldea(c: &Context, x: f64, y: f64, w: f64, h: f64, col: Rgba, ventanas: Option<Rgba>) -> Result<()> {
    color4(c, col);
    caja(c, x - w * 0.4, y - h * 0.62, w * 0.8, h)?;
    c.new_path();
    c.move_to(x - w * 0.6, y - h * 0.55);
    c.curve_to(x - w * 0.3, y - h * 0.66, x - w * 0.12, y - h * 0.85, x, y - h);
    c.curve_to(x + w * 0.12, y - h * 0.85, x + w * 0.3, y - h * 0.66, x + w * 0.6, y - h * 0.55);
    c.close_path();
    c.fill()?;
    if let Some(v) = ventanas {
        color4(c, v);
        caja(c, x - w * 0.16, y - h * 0.45, w * 0.13, h * 0.16)?;
        caja(c, x + w * 0.06, y - h * 0.45, w * 0.13, h * 0.16)?;
    }
    Ok(())
}

// ---------------------------------------------------------------- luna

/// Lo que no se mueve: el cielo (detrás) y las colinas (delante), ya dibujados.
struct Quieto {
    cielo: Vec<u8>,
    colinas: Vec<u8>,
}

impl Quieto {
    fn new() -> Result<Self> {
        Ok(Quieto { cielo: cielo()?.datos()?, colinas: colinas()?.datos()? })
    }
}

fn pegar(c: &Context, datos: &[u8], f: Format) -> Result<()> {
    let s = ImageSurface::create_for_data(datos.to_vec(), f, AN, AL, AN * 4)?;
    c.set_source_surface(&s, 0.0, 0.0)?;
    c.paint()?;
    Ok(())
}

fn cielo() -> Result<Lienzo> {
    let l = Lienzo::new(AN, AL)?;
    let c = &l.c;
    degradado(c, FH, &[(0.0, "#0a0306"), (0.45, "#3b0710"), (0.8, "#8a1418"), (1.0, "#1a0508")])?;
    let mut rnd = Azar::new(5);
    for _ in 0..240 {
        let (x, y) = (rnd.entre(0.0, FW), rnd.entre(0.0, FH * 0.6));
        let (r, a) = (rnd.entre(0.4, 1.5), rnd.entre(0.15, 0.7));
        disco(c, x, y, r, [1.0, 0.85, 0.8, a])?;
    }
    resplandor(c, FW * 0.5, FH * 0.43, 300.0, 880.0, "#ff3020", 0.55)?;
    Ok(l)
}

fn colinas() -> Result<Lienzo> {
    let l = Lienzo::con(Format::ARgb32, AN, AL)?;
    let c = &l.c;
    let d = (FW, FH);
    let (medio, cerca) = (hx("#23060a", 1.0), hx("#0a0204", 1.0));
    let _ = colina(c, d, FH * 0.8, 34.0, 3, hx("#4a0a10", 1.0))?;
    let f = colina(c, d, FH * 0.87, 30.0, 8, medio)?;
    let mut rnd = Azar::new(3);
    for _ in 0..46 {
        let x = rnd.entre(0.0, FW);
        if (x - FW * 0.5).abs() > 190.0 {
            pino(c, x, f(x) + 10.0, rnd.entre(60.0, 150.0), medio)?;
        }
    }
    torii(c, FW * 0.5, f(FW * 0.5) + 12.0, 120.0, medio)?;
    let g = colina(c, d, FH * 0.955, 16.0, 12, cerca)?;
    for _ in 0..30 {
        let x = rnd.entre(0.0, FW);
        let alto = if (x - FW * 0.5).abs() > 420.0 { rnd.entre(90.0, 210.0) } else { 40.0 };
        pino(c, x, g(x) + 10.0, alto, cerca)?;
    }
    Ok(l)
}

fn cuadro(q: &Quieto, i: usize) -> Result<Lienzo> {
    let l = Lienzo::new(AN, AL)?;
    let c = &l.c;
    let t = i as f64 / CUADROS as f64;
    pegar(c, &q.cielo, Format::Rgb24)?;
    let (x, y, r) = (FW * 0.5, FH * 0.43, 330.0 * (1.0 + 0.006 * (TAU * t * 2.0).sin()));
    disco(c, x, y, r + 10.0, hx("#ff6a50", 0.35))?;
    let g = RadialGradient::new(x - 60.0, y - 80.0, 20.0, x, y, r);
    for (p, h) in [(0.0, "#ff5a45"), (0.7, "#d81f1f"), (1.0, "#9c0f16")] {
        let [r, v, a] = unidad(h);
        g.add_color_stop_rgba(p, r, v, a, 1.0);
    }
    c.set_source(&g)?;
    c.arc(x, y, r, 0.0, 7.0);
    c.fill()?;
    color4(c, hx("#3a0308", 0.9));
    c.set_line_width(7.0);
    for k in [0.36, 0.62, 0.88] {
        c.arc(x, y, r * k, 0.0, 7.0);
        c.stroke()?;
    }
    disco(c, x, y, r * 0.13, hx("#2a0206", 1.0))?;
    for (k, d, veces) in [(0.36, 1.0, 2.0), (0.62, -1.0, 1.0), (0.88, 1.0, 1.0)] {
        for m in 0..3 {
            let a = d * TAU * t / 3.0 * veces + f64::from(m) * TAU / 3.0 + k * 4.0;
            tomoe(c, x + r * k * a.cos(), y + r * k * a.sin(), r * 0.062, a + if d < 0.0 { PI } else { 0.0 }, hx("#1a0104", 1.0))?;
        }
    }
    let mut rnd = Azar::new(11);
    // nubes que pasan delante
    for k in (0..7).map(f64::from) {
        let yy = FH * (0.28 + 0.07 * k);
        let sp = rnd.uno(&[1.0, 1.0, 2.0]);
        let x0 = vuelta(rnd.real() + t * sp) * (FW + 1300.0) - 650.0;
        for m in (0..6).map(f64::from) {
            c.save()?;
            c.translate(x0 + m * 95.0 - 240.0, yy + 6.0 * (m * 2.0 + k).sin());
            c.scale(1.0, 0.11);
            c.set_source(apagado("#2a0509", 0.42, [0.0, 0.0, 0.0, 150.0]))?;
            c.arc(0.0, 0.0, 150.0, 0.0, 7.0);
            c.fill()?;
            c.restore()?;
        }
    }
    pegar(c, &q.colinas, Format::ARgb32)?;
    for _ in 0..34 {
        let (u, v, z, sp) = (rnd.real(), rnd.real(), rnd.entre(5.0, 17.0), rnd.uno(&[1.0, 1.0, 2.0]));
        let p = vuelta(v + t * sp);
        let giro = TAU * (t * rnd.uno(&[1.0, 2.0, -1.0]) + u);
        let col = hx(rnd.uno(&["#ff8a2a", "#e0401c", "#ffb347"]), 0.9);
        let hx_ = (u * 1.2 - 0.1) * FW + 70.0 * (TAU * (t * sp + u)).sin() - p * 180.0;
        hoja(c, hx_, p * (FH + 160.0) - 80.0, z, giro, col, 0.35 + 0.65 * (TAU * (t * 2.0 + v)).cos().abs())?;
    }
    Ok(l)
}

// ---------------------------------------------------------------- Konoha

const W: f64 = 2560.0;
const H: f64 = 1440.0;

fn konoha() -> Result<()> {
    let l = Lienzo::new(2560, 1440)?;
    let c = &l.c;
    degradado(c, H, &[(0.0, "#2b2a55"), (0.3, "#c4504a"), (0.55, "#ff8a2a"), (0.8, "#ffcf6a"), (1.0, "#ffcf6a")])?;
    let (x, y, r) = (W * 0.62, H * 0.45, 330.0);
    resplandor(c, x, y, 200.0, 900.0, "#fff0b0", 0.7)?;
    for k in 0..28 {
        // rayos
        let a = f64::from(k) * TAU / 28.0;
        c.set_source_rgba(1.0, 0.95, 0.7, 0.07);
        c.move_to(x, y);
        c.line_to(x + 2600.0 * (a - 0.05).cos(), y + 2600.0 * (a - 0.05).sin());
        c.line_to(x + 2600.0 * (a + 0.05).cos(), y + 2600.0 * (a + 0.05).sin());
        c.fill()?;
    }
    // el sol, con la espiral de la aldea
    disco(c, x, y, r, hx("#fff3cf", 1.0))?;
    color4(c, hx("#e2431e", 1.0));
    c.set_line_width(44.0);
    c.set_line_cap(LineCap::Round);
    for i in (0..601).map(f64::from) {
        let a = i / 600.0 * TAU * 3.2 - 0.6;
        let q = (r - 46.0) * i / 600.0;
        c.line_to(x + q * a.cos(), y + q * a.sin());
    }
    c.stroke()?;
    let mut rnd = Azar::new(4);
    for _ in 0..9 {
        // nubes en franjas, estilo grabado
        let (yy, x0, largo) = (rnd.entre(0.08, 0.5) * H, rnd.entre(0.0, W), rnd.entre(300.0, 760.0));
        for (dx, dy, f, a) in [(0.0, 0.0, 1.0, 0.62), (0.18, 30.0, 0.7, 0.5), (-0.12, -28.0, 0.55, 0.5)] {
            c.set_source_rgba(1.0, 0.93, 0.8, a);
            c.set_line_width(26.0);
            c.move_to(x0 + dx * largo - largo * f / 2.0, yy + dy);
            c.line_to(x0 + dx * largo + largo * f / 2.0, yy + dy);
            c.stroke()?;
        }
    }
    let _ = colina(c, (W, H), H * 0.66, 60.0, 2, hx("#b3542f", 1.0))?;
    rostros(c)?;
    let _ = colina(c, (W, H), H * 0.79, 26.0, 7, hx("#54261d", 1.0))?;
    let mut rnd = Azar::new(9);
    for (yy, col, mn, mx, n) in [(H * 0.8, "#6b2f22", 60.0, 130.0, 34), (H * 0.88, "#45201c", 80.0, 170.0, 28), (H * 0.97, "#261414", 110.0, 230.0, 22)] {
        let col = hx(col, 1.0);
        for _ in 0..n {
            let (x, y) = (rnd.entre(0.0, W), yy + rnd.entre(0.0, 50.0));
            let (w, h) = (rnd.entre(mn, mx) * 1.5, rnd.entre(mn, mx));
            let luz = (rnd.real() < 0.7).then(|| hx("#ffcf6a", 0.9));
            casa_aldea(c, x, y, w, h, col, luz)?;
        }
        color4(c, col);
        caja(c, 0.0, yy + 20.0, W, H)?;
    }
    // torre del Hokage
    color4(c, hx("#b3271e", 1.0));
    c.save()?;
    c.translate(W * 0.545, H * 0.8);
    c.scale(120.0, 150.0);
    c.arc(0.0, 0.0, 1.0, PI, 0.0);
    c.restore()?;
    c.fill()?;
    casa_aldea(c, W * 0.545, H * 0.7, 250.0, 110.0, hx("#8e1c16", 1.0), None)?;
    c.set_font_size(90.0);
    c.select_font_face("Yuji Boku", FontSlant::Normal, FontWeight::Normal);
    color4(c, hx("#fff3cf", 1.0));
    c.move_to(W * 0.545 - 45.0, H * 0.785);
    c.show_text("火")?;
    for _ in 0..46 {
        let (x, y, s, a) = (rnd.entre(0.0, W), rnd.entre(0.0, H), rnd.entre(8.0, 26.0), rnd.entre(0.0, 7.0));
        let col = hx(rnd.uno(&["#5f8f3e", "#86b04a", "#3f6b2c"]), 0.92);
        hoja(c, x, y, s, a, col, rnd.entre(0.4, 1.0))?;
    }
    l.png(salida("naruto-konoha.png")?)
}

/// Acantilado con cinco rostros insinuados.
fn rostros(c: &Context) -> Result<()> {
    poligono(
        c,
        &[(W * 0.02, H), (W * 0.05, H * 0.55), (W * 0.09, H * 0.46), (W * 0.5, H * 0.45), (W * 0.53, H * 0.56), (W * 0.57, H)],
        unidad("#7d3723"),
        1.0,
    )?;
    // cada uno con su pelo: cuántas puntas y cuánto levantan
    for (k, (n, alto)) in [(7, 70.0), (9, 46.0), (5, 34.0), (11, 78.0), (6, 52.0)].into_iter().enumerate() {
        let (fx, fy) = (W * (0.115 + k as f64 * 0.083), H * 0.585);
        color4(c, hx("#95462c", 1.0));
        c.save()?;
        c.translate(fx, fy);
        c.scale(82.0, 118.0);
        c.arc(0.0, 0.0, 1.0, 0.0, 7.0);
        c.restore()?;
        c.fill()?;
        color4(c, hx("#5c2416", 1.0));
        c.new_path();
        c.move_to(fx - 92.0, fy - 10.0);
        for m in 0..=n {
            let u = f64::from(m) / f64::from(n);
            let punta = if m % 2 == 1 { 1.0 } else { 0.35 };
            c.line_to(fx - 92.0 + 184.0 * u, fy - 70.0 - alto * punta - 40.0 * (u * PI).sin());
        }
        c.line_to(fx + 92.0, fy - 10.0);
        c.line_to(fx + 66.0, fy - 52.0);
        c.line_to(fx - 66.0, fy - 52.0);
        c.close_path();
        c.fill()?;
        for g in [-1.0, 1.0] {
            c.move_to(fx + g * 14.0, fy - 12.0);
            c.line_to(fx + g * 54.0, fy - 24.0);
            c.line_to(fx + g * 50.0, fy - 6.0);
            c.close_path();
            c.fill()?;
        }
        c.set_line_width(7.0);
        c.move_to(fx, fy - 5.0);
        c.line_to(fx + 10.0, fy + 34.0);
        c.line_to(fx - 8.0, fy + 36.0);
        c.stroke()?;
        c.move_to(fx - 26.0, fy + 66.0);
        c.line_to(fx + 26.0, fy + 64.0);
        c.stroke()?;
    }
    Ok(())
}

// ---------------------------------------------------------------- Akatsuki

fn akatsuki() -> Result<()> {
    let l = Lienzo::new(2560, 1440)?;
    let c = &l.c;
    color(c, unidad("#0b0a0d"), 1.0);
    c.paint()?;
    for (x, y, z) in [(0.16, 0.26, 210.0), (0.78, 0.2, 260.0), (0.5, 0.62, 300.0), (0.1, 0.82, 190.0), (0.92, 0.76, 220.0)] {
        nube(c, x * W, y * H, z)?;
    }
    l.png(salida("naruto-akatsuki.png")?)
}

fn nube(c: &Context, x: f64, y: f64, z: f64) -> Result<()> {
    let bultos = [(0., 0., 0.5), (0.55, 0.1, 0.42), (-0.55, 0.12, 0.4), (0.2, -0.36, 0.4), (-0.25, -0.3, 0.36), (0.95, 0.2, 0.26), (-0.98, 0.22, 0.26)];
    for (crece, col) in [(0.085, "#f4ece0"), (0.0, "#c4121f")] {
        for (a, b, r) in bultos {
            disco(c, x + a * z, y + b * z, (r + crece) * z, hx(col, 1.0))?;
        }
        caja(c, x - 1.1 * z, y + 0.2 * z, 2.2 * z, (0.26 + crece) * z)?;
    }
    color4(c, hx("#f4ece0", 1.0));
    c.set_line_width(0.055 * z);
    c.set_line_cap(LineCap::Round);
    for (a, b, g) in [(0.2, -0.1, 1.0), (-0.5, 0.14, -1.0)] {
        for i in (0..61).map(f64::from) {
            let q = 0.2 * z * i / 60.0;
            let an = g * i / 60.0 * TAU * 1.5;
            c.line_to(x + a * z + q * an.cos(), y + b * z + q * an.sin());
        }
        c.stroke()?;
    }
    Ok(())
}
