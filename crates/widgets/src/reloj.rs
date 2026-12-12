//! Reloj de la barra (`p5.reloj`). Falta el calendario que se abre al pulsarlo.

use std::time::{Duration, Instant};

use cairo::{Context, Error, Format, ImageSurface};
use chrono::{Datelike, Local, NaiveDateTime, Timelike};

use crate::dibujo::{centrado, medir, Skew, ACENTO, ANTON, FONDO, TEXTO};
use crate::Widget;

const DIAS: [&str; 7] = ["DOM", "LUN", "MAR", "MIÉ", "JUE", "VIE", "SÁB"];
/// Alto de la barra donde vive.
const ALTO: f64 = 38.0;

pub struct Reloj {
    ahora: NaiveDateTime,
    encima: bool,
    ancho: f64,
}

/// `h:mm:ss AP`
fn hora(t: &NaiveDateTime) -> String {
    let (tarde, h) = t.hour12();
    format!("{h}:{:02}:{:02} {}", t.minute(), t.second(), if tarde { "PM" } else { "AM" })
}

impl Reloj {
    pub fn new() -> Result<Self, Error> {
        let c = Context::new(ImageSurface::create(Format::ARgb32, 1, 1)?)?;
        let mayor = |v: &[&str], k: f64| v.iter().try_fold(0f64, |m, t| Ok::<_, Error>(m.max(medir(&c, t, ANTON, ALTO * k)?.0)));
        let ancho = mayor(&["12/28", "10/30"], 0.56)? + 26.0 + mayor(&DIAS, 0.42)? + 22.0 + mayor(&["12:00:00 AM", "12:44:44 PM"], 0.46)? + 20.0 + 8.0;
        Ok(Reloj { ahora: Local::now().naive_local(), encima: false, ancho })
    }

    #[cfg(test)]
    pub fn fijo(ahora: NaiveDateTime) -> Self {
        Reloj { ahora, ..Self::new().unwrap() }
    }
}

impl Widget for Reloj {
    fn medidas(&self) -> (i32, i32) {
        (self.ancho.ceil() as i32, ALTO as i32)
    }

    fn pintar(&self, c: &Context) -> Result<(), Error> {
        let (h, cy) = (ALTO * 0.8, ALTO / 2.0);
        let y = cy - h / 2.0;
        let fecha = format!("{}/{}", self.ahora.month(), self.ahora.day());
        let dia = DIAS[self.ahora.weekday().num_days_from_sunday() as usize];
        let hora = hora(&self.ahora);
        let ancho = |t: &str, k: f64, extra: f64| medir(c, t, ANTON, ALTO * k).map(|m| m.0 + extra);
        let (w1, w2, w3) = (ancho(&fecha, 0.56, 26.0)?, ancho(dia, 0.42, 22.0)?, ancho(&hora, 0.46, 20.0)?);
        let (x1, x2) = (2.0, 2.0 + w1 - 3.0);
        let x3 = x2 + w2 - 3.0;
        // Fuera de la barra no hay fondo oscuro detrás de la hora: lo pone el propio reloj
        Skew { x: x3 - 9.0, y, w: w3 + 9.0, h, slant: 9.0, color: FONDO, ..Default::default() }.pintar(c)?;
        let (placa, tinta) = if self.encima { (ACENTO, TEXTO) } else { (TEXTO, FONDO) };
        Skew { x: x1, y, w: w1, h, slant: 9.0, color: placa, ..Default::default() }.pintar(c)?;
        centrado(c, &fecha, (x1 + w1 / 2.0, cy), ANTON, ALTO * 0.56, tinta)?;
        Skew { x: x2, y, w: w2, h, slant: 9.0, color: ACENTO, borde: Some((TEXTO, 1.5)), ..Default::default() }.pintar(c)?;
        centrado(c, dia, (x2 + w2 / 2.0, cy), ANTON, ALTO * 0.42, TEXTO)?;
        centrado(c, &hora, (x3 + w3 / 2.0, cy), ANTON, ALTO * 0.46, TEXTO)
    }

    fn tic(&mut self) -> (bool, Instant) {
        self.ahora = Local::now().naive_local();
        // justo después del siguiente cambio de segundo
        let falta = 1000 - u64::from(self.ahora.and_utc().timestamp_subsec_millis()).min(999);
        (true, Instant::now() + Duration::from_millis(falta + 2))
    }

    fn raton(&mut self, encima: bool) -> bool {
        std::mem::replace(&mut self.encima, encima) != encima
    }

    fn interactivo(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn hora_de_doce() {
        let t = |h, m, s| hora(&NaiveDate::from_ymd_opt(2026, 12, 12).unwrap().and_hms_opt(h, m, s).unwrap());
        assert_eq!((t(0, 5, 9), t(12, 0, 0), t(23, 59, 1)), ("12:05:09 AM".into(), "12:00:00 PM".into(), "11:59:01 PM".into()));
    }

    #[test]
    fn cabe_en_su_ancho() {
        let c = Context::new(ImageSurface::create(Format::ARgb32, 1, 1).unwrap()).unwrap();
        for s in 0..86400 / 7 {
            let t = NaiveDate::from_ymd_opt(2026, 1 + s % 12, 1 + s % 28).unwrap().and_hms_opt(s * 7 / 3600, s * 7 / 60 % 60, s * 7 % 60).unwrap();
            let r = Reloj { ahora: t, encima: false, ancho: 0.0 };
            let fecha = format!("{}/{}", r.ahora.month(), r.ahora.day());
            let dia = DIAS[r.ahora.weekday().num_days_from_sunday() as usize];
            let w = |t: &str, k: f64| medir(&c, t, ANTON, ALTO * k).unwrap().0;
            let total = w(&fecha, 0.56) + w(dia, 0.42) + w(&hora(&t), 0.46) + 26.0 + 22.0 + 20.0 - 6.0 + 2.0;
            assert!(total <= f64::from(Reloj::fijo(t).medidas().0), "{t}");
        }
    }
}
