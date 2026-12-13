//! Fondos de pantalla dibujados solo con CPU: imágenes fijas y bucles animados.
//! Van a ~/Pictures/Wallpapers.

pub mod caelestia;
pub mod marvel;
pub mod naruto;
pub mod persona3;
pub mod persona5;

use std::f64::consts::PI;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use anyhow::{anyhow, bail, Context as _, Result};
use cairo::{Context, Format, ImageSurface};

use crate::comun::{casa, unidad, P};

pub const TAU: f64 = 2.0 * PI;
/// Tamaño de los bucles animados.
pub const AN: i32 = 1920;
pub const AL: i32 = 1080;

pub type Rgb = [f64; 3];
pub type Rgba = [f64; 4];

pub fn salida(nombre: &str) -> Result<PathBuf> {
    Ok(casa()?.join("Pictures/Wallpapers").join(nombre))
}

pub struct Lienzo {
    pub s: ImageSurface,
    pub c: Context,
}

impl Lienzo {
    pub fn new(w: i32, h: i32) -> Result<Self> {
        Self::con(Format::Rgb24, w, h)
    }

    pub fn con(f: Format, w: i32, h: i32) -> Result<Self> {
        let s = ImageSurface::create(f, w, h)?;
        let c = Context::new(&s)?;
        Ok(Lienzo { s, c })
    }

    pub fn png(self, p: PathBuf) -> Result<()> {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        drop(self.c);
        let mut f = File::create(&p).with_context(|| format!("no pude crear {}", p.display()))?;
        self.s.write_to_png(&mut f).map_err(|e| anyhow!("no pude guardar {}: {e}", p.display()))
    }

    /// Los píxeles, para mandarlos al vídeo.
    pub fn datos(mut self) -> Result<Vec<u8>> {
        drop(self.c);
        self.s.flush();
        Ok(self.s.data()?.to_vec())
    }
}

/// Dibuja los `n` cuadros en varios hilos y los pasa en orden a ffmpeg. Devuelve su código de salida.
pub fn video(nombre: &str, n: usize, crf: &str, cuadro: impl Fn(usize) -> Result<Vec<u8>> + Sync) -> Result<i32> {
    const HILOS: usize = 10;
    let destino = salida(nombre)?;
    if let Some(d) = destino.parent() {
        std::fs::create_dir_all(d)?;
    }
    let mut p = Command::new("ffmpeg")
        .args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "bgr0", "-s", &format!("{AN}x{AL}"), "-r", "30", "-i", "-"])
        .args(["-c:v", "libx264", "-threads", "8", "-crf", crf, "-pix_fmt", "yuv420p", "-movflags", "+faststart"])
        .arg(&destino)
        .stdin(Stdio::piped())
        .spawn()
        .context("no pude abrir ffmpeg")?;
    let mut tubo = p.stdin.take().context("ffmpeg sin entrada")?;
    let cuadro = &cuadro;
    // cada hilo hace los cuadros h, h+HILOS… y guarda como mucho dos hechos
    let r = std::thread::scope(|s| -> Result<()> {
        let hilos: Vec<_> = (0..HILOS)
            .map(|h| {
                let (tx, rx) = std::sync::mpsc::sync_channel(2);
                s.spawn(move || (h..n).step_by(HILOS).take_while(|&i| tx.send(cuadro(i)).is_ok()).count());
                rx
            })
            .collect();
        for i in 0..n {
            let b = hilos[i % HILOS].recv().context("se paró un hilo de dibujo")??;
            tubo.write_all(&b).context("ffmpeg dejó de leer")?;
        }
        Ok(())
    });
    drop(tubo);
    let codigo = p.wait()?.code().unwrap_or(-1);
    r?;
    if codigo != 0 {
        bail!("ffmpeg terminó con el código {codigo}");
    }
    Ok(codigo)
}

// ---------------------------------------------------------------- trazos comunes

pub fn color(c: &Context, [r, g, b]: Rgb, a: f64) {
    c.set_source_rgba(r, g, b, a);
}

pub fn color4(c: &Context, [r, g, b, a]: Rgba) {
    c.set_source_rgba(r, g, b, a);
}

pub fn hx(h: &str, a: f64) -> Rgba {
    let [r, g, b] = unidad(h);
    [r, g, b, a]
}

pub fn poligono(c: &Context, p: &[P], col: Rgb, a: f64) -> Result<()> {
    color(c, col, a);
    crate::comun::ruta(c, p);
    c.fill()?;
    Ok(())
}

pub fn disco(c: &Context, x: f64, y: f64, r: f64, col: Rgba) -> Result<()> {
    color4(c, col);
    c.arc(x, y, r, 0.0, 7.0);
    c.fill()?;
    Ok(())
}

pub fn caja(c: &Context, x: f64, y: f64, w: f64, h: f64) -> Result<()> {
    c.rectangle(x, y, w, h);
    c.fill()?;
    Ok(())
}

/// Parte decimal, siempre positiva (el `% 1` de Python).
pub fn vuelta(x: f64) -> f64 {
    x.rem_euclid(1.0)
}
