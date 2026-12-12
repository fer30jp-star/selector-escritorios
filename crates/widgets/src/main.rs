//! Widgets de los escritorios como ventanas propias, fuera de Plasma. En pruebas: solo Persona 5.
//!
//! Van debajo de las ventanas y encima del fondo, se dibujan con la CPU y no gastan memoria de la gráfica.

mod datos;
mod dibujo;
mod pantalla;
mod reloj;
mod sistema;

use std::time::Instant;

use anyhow::{bail, Context as _, Result};
use cairo::{Context, Format, ImageSurface};

const AYUDA: &str = "Uso: widgets <orden>

  mostrar <widget>@<monitor>:<x>,<y>…   los enseña hasta que se cierre (Ctrl+C)
  foto <widget> <archivo.png>           dibuja uno sin abrir ninguna ventana

Widgets: p5.reloj, p5.sistema. Ejemplo: widgets mostrar p5.sistema@DP-2:600,200";

pub trait Widget {
    fn medidas(&self) -> (i32, i32);
    fn pintar(&self, c: &Context) -> Result<(), cairo::Error>;
    /// Pone al día el contenido: si hay que redibujar y cuándo volver.
    fn tic(&mut self) -> (bool, Instant);
    /// El puntero entra o sale: dice si hay que redibujar.
    fn raton(&mut self, _encima: bool) -> bool {
        false
    }
    /// Si no lo es, los clics pasan al escritorio.
    fn interactivo(&self) -> bool {
        false
    }
}

fn crear(nombre: &str) -> Result<Box<dyn Widget>> {
    Ok(match nombre {
        "p5.reloj" => Box::new(reloj::Reloj::new()?),
        "p5.sistema" => Box::new(sistema::Sistema::new()),
        _ => bail!("no conozco el widget «{nombre}»"),
    })
}

/// Dibuja el widget en una imagen nueva, a esa escala.
pub fn imagen(w: &dyn Widget, escala: i32) -> Result<ImageSurface, cairo::Error> {
    let (ancho, alto) = w.medidas();
    let s = ImageSurface::create(Format::ARgb32, ancho * escala, alto * escala)?;
    let c = Context::new(&s)?;
    c.scale(f64::from(escala), f64::from(escala));
    w.pintar(&c)?;
    drop(c);
    s.flush();
    Ok(s)
}

/// `p5.sistema@DP-2:600,200`
fn sitio(t: &str) -> Option<(&str, &str, i32, i32)> {
    let (nombre, r) = t.split_once('@')?;
    let (monitor, r) = r.rsplit_once(':')?;
    let (x, y) = r.split_once(',')?;
    Some((nombre, monitor, x.parse().ok()?, y.parse().ok()?))
}

fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.first().map(String::as_str) {
        Some("mostrar") if a.len() > 1 => {
            let mut v = vec![];
            for t in &a[1..] {
                let (nombre, monitor, x, y) = sitio(t).with_context(|| format!("no entiendo «{t}»; ejemplo: p5.sistema@DP-2:600,200"))?;
                v.push(pantalla::Puesto::new(crear(nombre)?, monitor, (x, y)));
            }
            pantalla::mostrar(v)
        }
        Some("foto") => {
            let mut w = crear(a.get(1).context("falta el widget")?)?;
            std::thread::sleep(std::time::Duration::from_millis(1600)); // el uso de CPU es entre dos lecturas
            w.tic();
            std::thread::sleep(std::time::Duration::from_millis(600));
            w.tic();
            let mut f = std::fs::File::create(a.get(2).context("falta el archivo")?)?;
            Ok(imagen(&*w, 1)?.write_to_png(&mut f)?)
        }
        _ => {
            println!("{AYUDA}");
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sitios() {
        assert_eq!(sitio("p5.reloj@DP-2:10,-4"), Some(("p5.reloj", "DP-2", 10, -4)));
        assert_eq!(sitio("p5.reloj@DP-2"), None);
    }
}
