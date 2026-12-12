//! Barras de CPU, GPU, memoria, temperatura y red (`p5.sistema`).

use std::time::{Duration, Instant};

use cairo::{Context, Error};

use crate::datos::{velocidad, Datos, Estado};
use crate::dibujo::{barra, flecha, marco, medir, texto, ACENTO, ANTON, BEBAS, TEXTO};
use crate::Widget;

const RITMO: Duration = Duration::from_millis(1500);
/// Las barras se deslizan hasta su valor nuevo.
const ANIMACION: f64 = 0.5;
/// La pestaña, girada, sobresale por arriba.
const ASOMA: f64 = 6.0;
const CUADRO: Duration = Duration::from_millis(33);
const COLORES: [u32; 4] = [0xff2a3a, 0xffcf3f, 0x4fc3f7, 0xc9a0ff];
const NOMBRES: [&str; 4] = ["CPU", "GPU", "HP · RAM", "SP · VRAM"];

pub struct Sistema {
    datos: Datos,
    estado: Estado,
    /// lo que muestran las barras, de dónde salieron y cuándo
    barras: [f64; 4],
    desde: [f64; 4],
    cambio: Instant,
}

fn valores(e: &Estado) -> [f64; 4] {
    [e.cpu, e.gpu, e.ram, e.vram]
}

impl Sistema {
    pub fn new() -> Self {
        let mut datos = Datos::new();
        let estado = Estado { cpu: 0.0, ..datos.leer() };
        Sistema { datos, estado, barras: valores(&estado), desde: valores(&estado), cambio: Instant::now() }
    }
}

impl Widget for Sistema {
    fn medidas(&self) -> (i32, i32) {
        (402, 292 + ASOMA as i32)
    }

    fn pintar(&self, c: &Context) -> Result<(), Error> {
        let (w, h) = (400.0, 292.0);
        c.translate(0.0, ASOMA);
        marco(c, w, h, "ESTADO")?;
        let (x, der, e) = (30.0, w - 30.0, &self.estado);
        for (i, v) in valores(e).into_iter().enumerate() {
            let y = 44.0 + i as f64 * 48.0;
            texto(c, NOMBRES[i], (x, y), BEBAS, 21.0, TEXTO)?;
            let grados = [e.temp, e.temp_gpu, 0.0, 0.0][i];
            let t = if grados > 0.0 { format!("{:.0}°   {:.0}%", grados.round(), v.round()) } else { format!("{:.0}%", v.round()) };
            let tinta = if v > 90.0 { 0xff4a3a } else { COLORES[i] };
            texto(c, &t, (der - medir(c, &t, ANTON, 20.0)?.0, y), ANTON, 20.0, tinta)?;
            barra(c, (x, y + 25.0), der - x, 16.0, self.barras[i], COLORES[i])?;
        }
        let y = 44.0 + 4.0 * 48.0 + 12.0;
        let mut x = x;
        for (v, arriba, tinta) in [(e.bajada, false, COLORES[2]), (e.subida, true, ACENTO)] {
            flecha(c, (x, y + 5.0), 14.0, arriba, tinta)?;
            x += 18.5 + texto(c, &velocidad(v), (x + 18.5, y), BEBAS, 19.0, tinta)? + 26.0;
        }
        Ok(())
    }

    fn tic(&mut self) -> (bool, Instant) {
        let ahora = Instant::now();
        if ahora >= self.cambio + RITMO {
            let nuevo = self.datos.leer();
            self.desde = self.barras;
            self.estado = nuevo;
            self.cambio = ahora;
        }
        let t = (ahora - self.cambio).as_secs_f64() / ANIMACION;
        let suave = 1.0 - (1.0 - t.min(1.0)).powi(3); // OutCubic
        let meta = valores(&self.estado);
        let antes = self.barras;
        self.barras = std::array::from_fn(|i| self.desde[i] + (meta[i] - self.desde[i]) * suave);
        // menos de medio punto no se aprecia: no merece la pena animarlo
        let quieto = t >= 1.0 || (0..4).all(|i| (meta[i] - self.desde[i]).abs() < 0.5);
        if quieto {
            self.barras = meta;
        }
        (antes != self.barras || ahora == self.cambio, if quieto { self.cambio + RITMO } else { ahora + CUADRO })
    }
}
