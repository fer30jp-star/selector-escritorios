//! Fondos de Caelestia: cristales que flotan, en claro y en negro (imagen y animado).

use anyhow::Result;
use cairo::{Context, LinearGradient, RadialGradient};

use super::*;
use crate::azar::Azar;

const CUADROS: usize = 600;
const W: f64 = AN as f64;
const H: f64 = AL as f64;

pub struct Modo {
    nombre: &'static str,
    archivo: &'static str,
    oscuro: bool,
    fondo: [&'static str; 3],
    luces: [(&'static str, f64); 4],
    cara: [&'static str; 4],
    a: f64,
    filo: (&'static str, f64),
}

pub const MODOS: [Modo; 2] = [
    Modo {
        nombre: "claro",
        archivo: "caelestia-cristal",
        oscuro: false,
        fondo: ["#f4f6ff", "#dfe7ff", "#f3e6fb"],
        luces: [("#8fb4ff", 0.55), ("#f2a9d8", 0.5), ("#8fe3ea", 0.5), ("#c2b0ff", 0.5)],
        cara: ["#ffffff", "#a9c0ff", "#f3bfe4", "#a6e6ee"],
        a: 0.34,
        filo: ("#ffffff", 0.95),
    },
    Modo {
        nombre: "oscuro",
        archivo: "caelestia-noche",
        oscuro: true,
        fondo: ["#020203", "#050508", "#030305"],
        luces: [("#4436b8", 0.5), ("#8a2f6e", 0.36), ("#0f6f86", 0.42), ("#3231a0", 0.46)],
        cara: ["#8d86ff", "#3a3478", "#b04f8f", "#2d8ea3"],
        a: 0.22,
        filo: ("#dcd8ff", 0.75),
    },
];

pub fn todo(con_video: bool) -> Result<()> {
    let cristales = cristales();
    for m in &MODOS {
        let e = 4.0 / 3.0;
        dibujar(m, &cristales, 40, e)?.png(salida(&format!("{}.png", m.archivo))?)?;
        if con_video {
            let r = video(&format!("{}.mp4", m.archivo), CUADROS, "18", |i| dibujar(m, &cristales, i, 1.0)?.datos())?;
            println!("{} ffmpeg {r}", m.nombre);
        }
    }
    Ok(())
}

/// Un prisma que flota.
pub struct Cristal {
    x: f64,
    y: f64,
    z: f64,
    alto: f64,
    ancho: f64,
    giro: f64,
    fase: f64,
    caras: u32,
    sentido: f64,
    color: usize,
}

pub fn cristales() -> Vec<Cristal> {
    let mut r = Azar::new(21);
    let mut v: Vec<Cristal> = (0..15)
        .map(|k| {
            let z = r.entre(0.25, 1.0);
            let c = Cristal {
                x: vuelta(f64::from(k) * 0.618 + 0.08),
                y: r.entre(0.1, 0.9),
                z,
                alto: (70.0 + 260.0 * z) * r.entre(0.8, 1.15),
                ancho: (26.0 + 80.0 * z) * r.entre(0.8, 1.2),
                giro: r.entre(-0.7, 0.7),
                fase: r.real(),
                caras: r.uno(&[5, 6, 7]),
                sentido: r.uno(&[1.0, -1.0]),
                color: r.menor(4) as usize,
            };
            // el original sacaba aquí ocho números que no usaba
            for _ in 0..8 {
                r.real();
            }
            c
        })
        .collect();
    v.sort_by(|a, b| a.z.total_cmp(&b.z));
    v
}

fn mezcla(a: Rgba, b: Rgba, t: f64) -> Rgba {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// Prisma con puntas; las caras giran y se aclaran según miran a la luz.
fn cristal(c: &Context, m: &Modo, k: &Cristal, t: f64) -> Result<()> {
    let n = f64::from(k.caras);
    let g = k.sentido * TAU * t / n + k.fase * TAU;
    let (w, h) = (k.ancho, k.alto);
    c.save()?;
    c.translate(k.x * W + 26.0 * k.z * (TAU * (t + k.fase)).sin(), k.y * H + 34.0 * k.z * (TAU * (t + k.fase * 2.0) + 1.0).sin());
    c.rotate(k.giro + 0.07 * (TAU * (t + k.fase * 3.0)).sin());
    let p: Vec<P> = (0..k.caras).map(f64::from).map(|i| (w * (g + i * TAU / n).sin(), (g + i * TAU / n).cos())).collect();
    for tras in [true, false] {
        for i in 0..p.len() {
            let ((x0, z0), (x1, z1)) = (p[i], p[(i + 1) % p.len()]);
            if (z0 + z1 > 0.0) == tras {
                continue;
            }
            let medio = g + (i as f64 + 0.5) * TAU / n;
            let luz = (0.5 + 0.5 * (medio + 0.8).sin()).clamp(0.0, 1.0);
            let cara = m.cara[(k.color + usize::from((medio + 2.0).cos() > 0.0)) % 4];
            let [r, v, a, _] = mezcla(hx(cara, 1.0), hx("#ffffff", 1.0), 0.15 + 0.6 * luz.powf(3.0));
            let costado = [(x0, -h * 0.55), (x1, -h * 0.55), (x1, h * 0.5), (x0, h * 0.5)];
            let punta = [(0.0, -h), (x0, -h * 0.55), (x1, -h * 0.55)];
            let pie = [(0.0, h * 0.86), (x0, h * 0.5), (x1, h * 0.5)];
            for (poli, extra) in [(&costado[..], 1.0), (&punta[..], 1.25), (&pie[..], 0.7)] {
                let op = m.a * (0.35 + 0.9 * luz) * extra * if tras { 0.35 } else { 1.0 } * (0.45 + 0.55 * k.z);
                let arriba = poli.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
                let abajo = poli.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
                let d = LinearGradient::new(poli[0].0, arriba, poli[poli.len() - 1].0, abajo);
                d.add_color_stop_rgba(0.0, r, v, a, (op * 1.6).min(1.0));
                d.add_color_stop_rgba(0.55, r, v, a, op * 0.45);
                d.add_color_stop_rgba(1.0, r, v, a, op);
                crate::comun::ruta(c, poli);
                c.set_source(&d)?;
                c.fill_preserve()?;
                color4(c, hx(m.filo.0, m.filo.1 * if tras { 0.12 } else { 0.25 + 0.6 * luz } * (0.35 + 0.65 * k.z)));
                c.set_line_width(0.8 + 0.9 * k.z);
                c.stroke()?;
            }
        }
    }
    c.restore()?;
    Ok(())
}

fn brillo(c: &Context, x: f64, y: f64, r: f64, h: &str, a: f64) -> Result<()> {
    let d = RadialGradient::new(x, y, 0.0, x, y, r);
    let [cr, cg, cb] = unidad(h);
    for p in [0.0, 0.25, 0.5, 0.75, 1.0f64] {
        d.add_color_stop_rgba(p, cr, cg, cb, a * (1.0 - p).powf(2.0));
    }
    c.set_source(&d)?;
    caja(c, x - r, y - r, 2.0 * r, 2.0 * r)
}

pub fn dibujar(m: &Modo, cristales: &[Cristal], i: usize, escala: f64) -> Result<Lienzo> {
    let l = Lienzo::new((W * escala) as i32, (H * escala) as i32)?;
    let c = &l.c;
    c.scale(escala, escala);
    let t = i as f64 / CUADROS as f64;
    let d = LinearGradient::new(0.0, 0.0, W, H);
    for (p, h) in [0.0, 0.55, 1.0].into_iter().zip(m.fondo) {
        let [r, g, b] = unidad(h);
        d.add_color_stop_rgba(p, r, g, b, 1.0);
    }
    c.set_source(&d)?;
    c.paint()?;
    for (i, (h, a)) in m.luces.into_iter().enumerate() {
        let u = i as f64 / 4.0;
        let x = W * (0.5 + 0.42 * (TAU * (u + 0.1) + 0.35 * (TAU * t).sin()).cos());
        let y = H * (0.5 + 0.45 * (TAU * (u + 0.1) + 0.3 * (TAU * t).cos()).sin());
        brillo(c, x, y, 820.0, h, a)?;
    }
    // polvo de luz
    let mut r = Azar::new(4);
    for _ in 0..90 {
        let (x, y, z, f) = (r.real(), r.real(), r.entre(0.6, 2.2), r.real());
        let ritmo = r.uno(&[1.0, 2.0, 3.0]);
        let a = (0.12 + 0.5 * (0.5 + 0.5 * (TAU * (t * ritmo + f)).sin())) * if m.oscuro { 0.5 } else { 0.9 };
        disco(c, x * W, vuelta(y - t * r.uno(&[0.0, 1.0])) * H, z, hx("#ffffff", a))?;
    }
    for k in cristales {
        cristal(c, m, k, t)?;
    }
    if m.oscuro {
        // bordes más negros, para que se lean la barra y los widgets
        let d = RadialGradient::new(W / 2.0, H / 2.0, H * 0.35, W / 2.0, H / 2.0, W * 0.62);
        d.add_color_stop_rgba(0.0, 0.0, 0.0, 0.0, 0.0);
        d.add_color_stop_rgba(1.0, 0.0, 0.0, 0.0, 0.6);
        c.set_source(&d)?;
        c.paint()?;
    }
    Ok(l)
}
