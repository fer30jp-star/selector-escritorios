//! Piezas de dibujo de Persona 5: lo mismo que `Skew`, `T`, `Marco` y `Barra` en QML.

use cairo::{Antialias, Context, FontOptions, FontSlant, FontWeight, HintMetrics, HintStyle, LineJoin};

pub const TEXTO: u32 = 0xf6f4ef;
pub const FONDO: u32 = 0x0b0b0b;
pub const ACENTO: u32 = 0xe60012;
/// Títulos y cifras, y etiquetas.
pub const ANTON: &str = "Anton";
pub const BEBAS: &str = "Bebas Neue";

pub fn color(c: &Context, rgb: u32) {
    let p = |n: u32| f64::from(rgb >> n & 0xff) / 255.0;
    c.set_source_rgb(p(16), p(8), p(0));
}

/// Paralelogramo con borde y sombra opcionales.
#[derive(Default)]
pub struct Skew {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub slant: f64,
    pub color: u32,
    /// color y grosor
    pub borde: Option<(u32, f64)>,
    /// color y desplazamiento
    pub sombra: Option<(u32, f64)>,
}

impl Skew {
    pub fn pintar(&self, c: &Context) -> Result<(), cairo::Error> {
        let trazo = |d: f64| {
            let (x, y) = (self.x + d, self.y + d);
            c.move_to(x + self.slant, y);
            c.line_to(x + self.w, y);
            c.line_to(x + self.w - self.slant, y + self.h);
            c.line_to(x, y + self.h);
            c.close_path();
        };
        if let Some((rgb, d)) = self.sombra {
            trazo(d);
            color(c, rgb);
            c.fill()?;
        }
        trazo(0.0);
        color(c, self.color);
        c.fill_preserve()?;
        if let Some((rgb, grosor)) = self.borde {
            color(c, rgb);
            c.set_line_width(grosor);
            c.set_line_join(LineJoin::Miter);
            c.stroke_preserve()?;
        }
        c.new_path();
        Ok(())
    }
}

/// Deja puesta la letra, sin ajustes a la rejilla (como la dibuja Qt Quick).
fn letra(c: &Context, fuente: &str, tam: f64) -> Result<(), cairo::Error> {
    c.select_font_face(fuente, FontSlant::Normal, FontWeight::Normal);
    c.set_font_size(tam);
    let mut o = FontOptions::new()?;
    o.set_antialias(Antialias::Gray);
    o.set_hint_style(HintStyle::None);
    o.set_hint_metrics(HintMetrics::Off);
    c.set_font_options(&o);
    Ok(())
}

/// Ancho y alto de un texto, como `implicitWidth` e `implicitHeight`.
pub fn medir(c: &Context, t: &str, fuente: &str, tam: f64) -> Result<(f64, f64), cairo::Error> {
    letra(c, fuente, tam)?;
    let f = c.font_extents()?;
    Ok((c.text_extents(t)?.x_advance(), f.ascent() + f.descent()))
}

/// Escribe con la esquina superior izquierda en (x, y) y devuelve el ancho.
pub fn texto(c: &Context, t: &str, (x, y): (f64, f64), fuente: &str, tam: f64, rgb: u32) -> Result<f64, cairo::Error> {
    let (ancho, _) = medir(c, t, fuente, tam)?;
    color(c, rgb);
    c.move_to(x, y + c.font_extents()?.ascent());
    c.show_text(t)?;
    c.new_path();
    Ok(ancho)
}

pub fn centrado(c: &Context, t: &str, (cx, cy): (f64, f64), fuente: &str, tam: f64, rgb: u32) -> Result<(), cairo::Error> {
    let (w, h) = medir(c, t, fuente, tam)?;
    texto(c, t, (cx - w / 2.0, cy - h / 2.0), fuente, tam, rgb)?;
    Ok(())
}

/// Placa negra inclinada con pestaña roja. El contenido va desde (30, 44) hasta (w - 30, h - 22).
pub fn marco(c: &Context, w: f64, h: f64, titulo: &str) -> Result<(), cairo::Error> {
    Skew { x: 6.0, y: 16.0, w: w - 12.0, h: h - 22.0, slant: 16.0, color: FONDO, borde: Some((TEXTO, 3.0)), sombra: Some((ACENTO, 7.0)) }.pintar(c)?;
    let pw = medir(c, titulo, ANTON, 19.0)?.0 + 44.0;
    c.save()?;
    c.translate(26.0 + pw / 2.0, 17.0);
    c.rotate((-2f64).to_radians());
    Skew { x: -pw / 2.0, y: -17.0, w: pw, h: 34.0, slant: 10.0, color: ACENTO, borde: Some((TEXTO, 2.0)), ..Default::default() }.pintar(c)?;
    centrado(c, titulo, (0.0, 0.0), ANTON, 19.0, TEXTO)?;
    c.restore()
}

pub fn barra(c: &Context, (x, y): (f64, f64), w: f64, h: f64, valor: f64, rgb: u32) -> Result<(), cairo::Error> {
    Skew { x, y, w, h, slant: 9.0, color: 0x2a2a2a, borde: Some((TEXTO, 2.0)), ..Default::default() }.pintar(c)?;
    let lleno = ((w - 6.0) * valor.clamp(0.0, 100.0) / 100.0).max(10.0);
    Skew { x: x + 3.0, y: y + 3.0, w: lleno, h: h - 6.0, slant: 7.0, color: rgb, ..Default::default() }.pintar(c)
}

/// Flecha de red: ni Anton ni Bebas Neue traen ▲ y ▼.
pub fn flecha(c: &Context, (x, y): (f64, f64), tam: f64, arriba: bool, rgb: u32) -> Result<(), cairo::Error> {
    let (punta, base) = if arriba { (y, y + tam) } else { (y + tam, y) };
    c.move_to(x, base);
    c.line_to(x + tam, base);
    c.line_to(x + tam / 2.0, punta);
    c.close_path();
    color(c, rgb);
    c.fill()
}
