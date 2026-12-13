//! Fondos de los héroes (2560x1440): viñeta de cómic con rayos, trama de puntos, emblema y nombre.

use std::sync::atomic::{AtomicUsize, Ordering};

use anyhow::Result;
use cairo::{Context, FontSlant, FontWeight, RadialGradient};

use super::*;
use crate::comun::mezcla;
use crate::marvel::{emblema, Heroe, PAPEL};

const W: f64 = 2560.0;
const H: f64 = 1440.0;
const CX: f64 = W / 2.0;
const CY: f64 = 610.0;

/// Van en su propia carpeta para no llenar la de siempre.
pub fn archivo(h: &Heroe) -> Result<PathBuf> {
    salida(&format!("Marvel/{}.png", h.fondo()))
}

/// Dibuja los que falten, en varios hilos. Devuelve cuántos hizo.
pub fn imagenes(v: &[Heroe], rehacer: bool) -> Result<usize> {
    let (turno, hechos) = (AtomicUsize::new(0), AtomicUsize::new(0));
    std::thread::scope(|s| {
        let hilos: Vec<_> = (0..8)
            .map(|_| {
                s.spawn(|| -> Result<()> {
                    while let Some(h) = v.get(turno.fetch_add(1, Ordering::Relaxed)) {
                        if rehacer || !archivo(h)?.exists() {
                            imagen(h)?;
                            hechos.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                    Ok(())
                })
            })
            .collect();
        hilos.into_iter().try_for_each(|h| h.join().expect("un hilo de dibujo falló"))
    })?;
    Ok(hechos.into_inner())
}

fn imagen(h: &Heroe) -> Result<()> {
    let p = h.paleta();
    let l = Lienzo::new(W as i32, H as i32)?;
    let c = &l.c;
    let u = |t: &str| unidad(t);
    let (color_, negro, segundo) = (u(&p.color), u(&p.negro), u(&p.segundo));
    let hondo = u(&mezcla(&p.color, "#000000", 0.55));

    // fondo: del color del héroe a su negro, con rayos que salen del emblema
    let g = RadialGradient::new(CX, CY, 60.0, CX, CY, 1500.0);
    g.add_color_stop_rgb(0.0, color_[0], color_[1], color_[2]);
    g.add_color_stop_rgb(0.45, hondo[0], hondo[1], hondo[2]);
    g.add_color_stop_rgb(1.0, negro[0], negro[1], negro[2]);
    c.set_source(&g)?;
    c.paint()?;
    const RAYOS: usize = 28;
    for i in 0..RAYOS {
        let (a, b) = (i as f64 / RAYOS as f64 * TAU, (i as f64 + 0.42) / RAYOS as f64 * TAU);
        let r = 2200.0;
        poligono(c, &[(CX, CY), (CX + r * a.cos(), CY + r * a.sin()), (CX + r * b.cos(), CY + r * b.sin())], color_, 0.34)?;
    }
    // trama de puntos: crece hacia las esquinas
    for j in 0..64 {
        for i in 0..108 {
            let (x, y) = (f64::from(i) * 24.0 + f64::from(j % 2) * 12.0, f64::from(j) * 23.0);
            let d = ((x - CX) / CX).hypot((y - CY) / (H - CY));
            let r = (d - 0.62) * 13.0;
            if r > 0.8 {
                disco(c, x, y, r.min(11.0), [negro[0], negro[1], negro[2], 0.55])?;
            }
        }
    }

    // emblema sobre un disco con doble filo
    let capas = h.capas()?;
    disco(c, CX + 18.0, CY + 22.0, 402.0, [0.0, 0.0, 0.0, 0.45])?;
    for (r, t) in [(402.0, u(PAPEL)), (386.0, negro), (366.0, segundo), (352.0, negro)] {
        disco(c, CX, CY, r, [t[0], t[1], t[2], 1.0])?;
    }
    let g = RadialGradient::new(CX - 90.0, CY - 120.0, 30.0, CX, CY, 352.0);
    g.add_color_stop_rgb(0.0, color_[0], color_[1], color_[2]);
    g.add_color_stop_rgb(1.0, hondo[0], hondo[1], hondo[2]);
    c.set_source(&g)?;
    c.arc(CX, CY, 340.0, 0.0, 7.0);
    c.fill()?;
    emblema::pintar(c, &capas, (CX + 10.0, CY + 12.0), 430.0, [0.0; 3], 0.55)?;
    emblema::pintar(c, &capas, (CX, CY), 430.0, u(PAPEL), 1.0)?;

    // nombre con sombra de imprenta, y el grupo en su cartela
    c.select_font_face("Bangers", FontSlant::Normal, FontWeight::Normal);
    let nombre = h.nombre.to_uppercase();
    c.set_font_size(210.0);
    let ancho = c.text_extents(&nombre)?.x_advance();
    c.set_font_size(210.0 * (1900.0 / ancho).min(1.0));
    let ancho = c.text_extents(&nombre)?.x_advance();
    c.save()?;
    c.translate(CX, 1232.0);
    c.rotate(-0.035);
    c.set_line_join(cairo::LineJoin::Round);
    let escribe = |dx: f64, dy: f64, t: Rgb, filo: f64| -> Result<()> {
        c.move_to(dx - ancho / 2.0, dy);
        c.text_path(&nombre);
        color(c, t, 1.0);
        if filo > 0.0 {
            c.set_line_width(filo);
            c.stroke_preserve()?;
        }
        c.fill()?;
        Ok(())
    };
    escribe(12.0, 12.0, segundo, 26.0)?;
    escribe(0.0, 0.0, negro, 26.0)?;
    escribe(0.0, 0.0, u(PAPEL), 0.0)?;
    c.restore()?;
    cartela(c, &h.grupo.to_uppercase(), segundo, negro)?;
    l.png(archivo(h)?)
}

fn cartela(c: &Context, t: &str, papel: Rgb, letra: Rgb) -> Result<()> {
    c.set_font_size(54.0);
    let w = c.text_extents(t)?.x_advance() + 70.0;
    let (x, y) = (CX - w / 2.0, 1300.0);
    poligono(c, &[(x + 14.0, y), (x + w, y), (x + w - 14.0, y + 74.0), (x, y + 74.0)], letra, 1.0)?;
    poligono(c, &[(x + 19.0, y + 6.0), (x + w - 8.0, y + 6.0), (x + w - 19.0, y + 68.0), (x + 8.0, y + 68.0)], papel, 1.0)?;
    color(c, letra, 1.0);
    c.move_to(x + 35.0, y + 56.0);
    c.show_text(t)?;
    Ok(())
}
