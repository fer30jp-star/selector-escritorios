//! Piezas comunes para generar temas: SVG en 9 piezas, colores y cursores.

use std::collections::BTreeSet;
use std::f64::consts::PI;
use std::fmt::Write as _;
use std::fs;
use std::io::Write as _;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result};
use cairo::{Context, Format, ImageSurface};

pub fn casa() -> Result<PathBuf> {
    Ok(PathBuf::from(std::env::var_os("HOME").context("falta la variable HOME")?))
}

/// ~/.local/share
pub fn compartido() -> Result<PathBuf> {
    Ok(casa()?.join(".local/share"))
}

/// Escribe un archivo y crea su carpeta si falta.
pub fn escribir(p: impl AsRef<Path>, t: impl AsRef<[u8]>) -> Result<()> {
    let p = p.as_ref();
    if let Some(d) = p.parent() {
        fs::create_dir_all(d).with_context(|| format!("no pude crear {}", d.display()))?;
    }
    fs::write(p, t).with_context(|| format!("no pude escribir {}", p.display()))
}

// ---------------------------------------------------------------- colores

/// «#rrggbb» en sus tres partes (0-255).
pub fn hex(h: &str) -> [u8; 3] {
    let n = u32::from_str_radix(&h[1..], 16).unwrap_or_default();
    [(n >> 16) as u8, (n >> 8) as u8, n as u8]
}

/// «#rrggbb» en decimales de 0 a 1, como los quiere cairo.
pub fn unidad(h: &str) -> [f64; 3] {
    hex(h).map(|v| f64::from(v) / 255.0)
}

/// «#rrggbb» → «r,g,b».
pub fn rgb(h: &str) -> String {
    let [r, g, b] = hex(h);
    format!("{r},{g},{b}")
}

/// Mezcla dos colores: t=0 da el primero y t=1 el segundo.
pub fn mezcla(a: &str, b: &str, t: f64) -> String {
    let (a, b) = (hex(a), hex(b));
    let c: Vec<u8> = (0..3).map(|i| (f64::from(a[i]) + (f64::from(b[i]) - f64::from(a[i])) * t).round_ties_even() as u8).collect();
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

/// Líneas `clave=r,g,b` de un grupo de colores de KDE.
pub fn lineas_color(v: &[(&str, &str)]) -> String {
    v.iter().map(|(k, c)| format!("{k}={}", rgb(c))).collect::<Vec<_>>().join("\n")
}

/// Efectos de los elementos apagados, iguales en todos los esquemas.
pub const EFECTOS: &str = "[ColorEffects:Disabled]\nColor=56,56,56\nColorAmount=0\nColorEffect=0\nContrastAmount=0.65\nContrastEffect=1\nIntensityAmount=0.1\nIntensityEffect=2\n\n[ColorEffects:Inactive]\nChangeSelectionColor=false\nEnable=false\n\n";

/// Sección de color de un esquema de Konsole.
pub fn consola(nombre: &str, color: &str) -> String {
    format!("[{nombre}]\nColor={}\n\n", rgb(color))
}

// ---------------------------------------------------------------- SVG en 9 piezas

pub type P = (f64, f64);

/// Cuatro esquinas (arriba-izq., arriba-der., abajo-der., abajo-izq.) como desplazamientos hacia dentro.
pub type Esquinas = [P; 4];

#[expect(clippy::too_many_arguments, reason = "son las cuatro esquinas en fila, como se leen en los temas")]
pub fn q(a: f64, b: f64, c: f64, d: f64, e: f64, f: f64, g: f64, h: f64) -> Esquinas {
    [(a, b), (c, d), (e, f), (g, h)]
}

/// Recorta un polígono a un rectángulo.
fn recortar(mut poly: Vec<P>, x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<P> {
    let ix = |x: f64| move |a: P, b: P| (x, a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0));
    let iy = |y: f64| move |a: P, b: P| (a.0 + (b.0 - a.0) * (y - a.1) / (b.1 - a.1), y);
    type Dentro = Box<dyn Fn(P) -> bool>;
    type Cruce = Box<dyn Fn(P, P) -> P>;
    let lados: [(Dentro, Cruce); 4] = [
        (Box::new(move |p| p.0 >= x0), Box::new(ix(x0))),
        (Box::new(move |p| p.0 <= x1), Box::new(ix(x1))),
        (Box::new(move |p| p.1 >= y0), Box::new(iy(y0))),
        (Box::new(move |p| p.1 <= y1), Box::new(iy(y1))),
    ];
    for (dentro, cruce) in &lados {
        let mut o = vec![];
        for i in 0..poly.len() {
            let (a, b) = (poly[(i + poly.len() - 1) % poly.len()], poly[i]);
            if dentro(b) {
                if !dentro(a) {
                    o.push(cruce(a, b));
                }
                o.push(b);
            } else if dentro(a) {
                o.push(cruce(a, b));
            }
        }
        poly = o;
    }
    poly
}

pub const PIEZAS: [[&str; 3]; 3] = [["topleft", "top", "topright"], ["left", "center", "right"], ["bottomleft", "bottom", "bottomright"]];

/// Capa de un marco: color, opacidad y esquinas.
pub type Capa<'a> = (&'a str, f64, Esquinas);

pub struct Svg {
    cuerpo: String,
    prefijos: BTreeSet<String>,
    ancho: i64,
    alto: i64,
    pub y: i64,
}

impl Svg {
    pub fn new() -> Self {
        Self::medida(120, 60)
    }

    /// Con marcos de ese tamaño.
    pub fn medida(ancho: i64, alto: i64) -> Self {
        Svg { cuerpo: String::new(), prefijos: BTreeSet::new(), ancho, alto, y: 0 }
    }

    /// Marco de 9 piezas; `b` es el grosor de los bordes (izq., arriba, der., abajo).
    pub fn marco(&mut self, prefijo: &str, capas: &[Capa], b: [i64; 4], margenes: Option<[i64; 4]>) {
        let (w, h) = (self.ancho, self.alto);
        let pre = if prefijo.is_empty() { String::new() } else { format!("{prefijo}-") };
        let xs = [0, b[0], w - b[2], w];
        let ys = [0, b[1], h - b[3], h];
        let (wf, hf) = (w as f64, h as f64);
        for (j, fila) in PIEZAS.iter().enumerate() {
            for (i, nombre) in fila.iter().enumerate() {
                let (x0, x1, y0, y1) = (xs[i], xs[i + 1], ys[j], ys[j + 1]);
                if x1 <= x0 || y1 <= y0 {
                    continue;
                }
                let mut g = self.abrir(&pre, nombre, x0, y0, x1, y1);
                for (color, op, [tl, tr, br, bl]) in capas {
                    let poly = vec![(tl.0, tl.1), (wf - tr.0, tr.1), (wf - br.0, hf - br.1), (bl.0, hf - bl.1)];
                    let p = recortar(poly, x0 as f64, y0 as f64, x1 as f64, y1 as f64);
                    if p.len() > 2 {
                        let d: Vec<String> = p.iter().map(|(x, y)| format!("{x:.3},{y:.3}")).collect();
                        let _ = write!(g, r#"<path d="M{} Z" fill="{color}" fill-opacity="{op}"/>"#, d.join(" L"));
                    }
                }
                self.cuerpo += &g;
                self.cuerpo += "</g>";
            }
        }
        self.cerrar(&pre, margenes);
    }

    /// Abre el grupo de una pieza, con el rectángulo invisible que le da su tamaño.
    pub fn abrir(&mut self, pre: &str, nombre: &str, x0: i64, y0: i64, x1: i64, y1: i64) -> String {
        if nombre == "center" && !pre.is_empty() {
            self.prefijos.insert(pre.to_string());
        }
        format!(
            r##"<g id="{pre}{nombre}" transform="translate(0,{})"><rect x="{x0}" y="{y0}" width="{}" height="{}" fill="#000" fill-opacity="0"/>"##,
            self.y,
            x1 - x0,
            y1 - y0
        )
    }

    pub fn pieza(&mut self, g: &str) {
        self.cuerpo += g;
        self.cuerpo += "</g>";
    }

    /// Termina un marco: márgenes del contenido y hueco hasta el siguiente.
    pub fn cerrar(&mut self, pre: &str, margenes: Option<[i64; 4]>) {
        if let Some(m) = margenes {
            for (n, m) in ["left", "top", "right", "bottom"].iter().zip(m) {
                let _ = write!(self.cuerpo, r##"<rect id="{pre}hint-{n}-margin" x="{}" y="{}" width="{m}" height="{m}" fill="#f0f"/>"##, self.ancho + 20, self.y);
            }
        }
        self.y += self.alto + 20;
    }

    /// Guarda el SVG comprimido en cada ruta.
    pub fn guardar(mut self, rutas: &[PathBuf]) -> Result<()> {
        for (i, p) in std::iter::once("").chain(self.prefijos.iter().map(String::as_str)).enumerate() {
            let _ = write!(self.cuerpo, r##"<rect id="{p}hint-stretch-borders" x="180" y="{}" width="4" height="4" fill="#f0f"/>"##, 6 * i);
        }
        let t = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="{0}" viewBox="0 0 200 {0}">{1}</svg>"#, self.y, self.cuerpo);
        let mut z = flate2::write::GzEncoder::new(vec![], flate2::Compression::best());
        z.write_all(t.as_bytes())?;
        let b = z.finish()?;
        rutas.iter().try_for_each(|p| escribir(p, &b))
    }
}

/// Las señales de estirado que llevan al final las decoraciones de ventana.
pub fn estirados() -> String {
    ["", "decoration-", "decoration-inactive-", "decoration-maximized-", "decoration-maximized-inactive-"]
        .iter()
        .enumerate()
        .map(|(i, p)| format!(r##"<rect id="{p}hint-stretch-borders" x="{}" width="4" height="4" fill="#f0f"/>"##, 420 + i * 9))
        .collect()
}

/// Archivo de ajustes de la decoración; cambian los colores del título y, en Caelestia, los bordes.
pub fn aurorae_rc(activo: &str, inactivo: &str) -> String {
    format!(
        "[General]
ActiveTextColor={activo},255
InactiveTextColor={inactivo},255
UseTextShadow=false
TitleAlignment=Center
TitleVerticalAlignment=Center
Animation=0
Shadow=false
LeftButtons=M
RightButtons=IAX

[Layout]
BorderLeft=2
BorderRight=2
BorderBottom=3
ButtonWidth=24
ButtonHeight=24
ButtonSpacing=2
ButtonMarginTop=0
ExplicitButtonSpacer=8
PaddingTop=0
PaddingBottom=0
PaddingLeft=0
PaddingRight=0
TitleBorderLeft=8
TitleBorderRight=8
TitleEdgeTop=4
TitleEdgeBottom=6
TitleEdgeLeft=8
TitleEdgeRight=10
TitleEdgeTopMaximized=4
TitleEdgeBottomMaximized=6
TitleEdgeLeftMaximized=8
TitleEdgeRightMaximized=10
TitleHeight=24
"
    )
}

/// metadata.json de un tema de Plasma, de una decoración y de una apariencia global.
pub fn meta_plasma(id: &str, nombre: &str) -> String {
    format!(r#"{{"KPlugin": {{"Id": "{id}", "Name": "{nombre}", "Authors": [{{"Name": "Selector de escritorios"}}], "License": "GPL", "Version": "1.0"}}, "X-Plasma-API": "5.0"}}"#)
}

pub fn meta_ventanas(id: &str, nombre: &str) -> String {
    format!(r#"{{"KPlugin": {{"Id": "{id}", "Name": "{nombre}", "License": "GPL"}}}}"#)
}

pub fn meta_apariencia(id: &str, nombre: &str) -> String {
    format!(
        r#"{{"KPackageStructure": "Plasma/LookAndFeel", "KPlugin": {{"Id": "{id}", "Name": "{nombre}", "Authors": [{{"Name": "Selector de escritorios"}}], "License": "GPL", "Version": "1.0"}}, "X-Plasma-APIVersion": "2"}}"#
    )
}

pub fn desktop_ventanas(id: &str, nombre: &str) -> String {
    format!("[Desktop Entry]\nName={nombre}\nX-KDE-PluginInfo-Name={id}\nX-KDE-PluginInfo-Version=1.0\nX-KDE-PluginInfo-License=GPL\n")
}

// ---------------------------------------------------------------- cursores

/// Traza un polígono cerrado.
pub fn ruta(c: &Context, p: &[P]) {
    c.new_path();
    for &(x, y) in p {
        c.line_to(x, y);
    }
    c.close_path();
}

/// Color «#rrggbb» sin transparencia.
pub fn tinta(c: &Context, h: &str) {
    let [r, g, b] = unidad(h);
    c.set_source_rgb(r, g, b);
}

/// Archivo Xcursor en varios tamaños. `dibujar` pinta en un lienzo de 34x34; `punta` es el punto activo.
pub fn xcursor(dibujar: impl Fn(&Context) -> Result<()>, punta: P) -> Result<Vec<u8>> {
    const LADOS: [u32; 7] = [24, 32, 36, 48, 64, 72, 96];
    let (mut indice, mut cuerpo) = (vec![], vec![]);
    let inicio = 16 + 12 * LADOS.len() as u32;
    let poner = |v: &mut Vec<u8>, n: &[u32]| n.iter().for_each(|x| v.extend(x.to_le_bytes()));
    for z in LADOS {
        let mut s = ImageSurface::create(Format::ARgb32, z as i32, z as i32)?;
        {
            let c = Context::new(&s)?;
            c.scale(f64::from(z) / 34.0, f64::from(z) / 34.0);
            dibujar(&c)?;
        }
        s.flush();
        let punto = |v: f64| (v * f64::from(z) / 34.0) as u32;
        poner(&mut indice, &[0xfffd_0002, z, inicio + cuerpo.len() as u32]);
        poner(&mut cuerpo, &[36, 0xfffd_0002, z, 1, z, z, punto(punta.0), punto(punta.1), 0]);
        cuerpo.extend_from_slice(&s.data()?);
    }
    let mut v = b"Xcur".to_vec();
    poner(&mut v, &[16, 0x10000, LADOS.len() as u32]);
    v.extend(indice);
    v.extend(cuerpo);
    Ok(v)
}

/// Tema del que se heredan los demás cursores: el de siempre o el de KDE.
fn base_cursores() -> Result<(&'static str, PathBuf)> {
    for n in ["Nordic-cursors", "breeze_cursors"] {
        for d in [casa()?.join(".icons"), compartido()?.join("icons"), "/usr/share/icons".into()] {
            let c = d.join(n).join("cursors");
            if c.is_dir() {
                return Ok((n, c));
            }
        }
    }
    Ok(("breeze_cursors", "/nada".into()))
}

fn enlazar(p: &Path, a: impl AsRef<Path>) -> Result<()> {
    if p.symlink_metadata().is_ok() {
        fs::remove_file(p)?;
    }
    symlink(a, p).with_context(|| format!("no pude enlazar {}", p.display()))
}

/// Instala un cursor: flecha y mano propias, el resto heredado.
pub fn instalar_cursor(id: &str, nombre: &str, comentario: &str, flecha: &[u8], mano: &[u8]) -> Result<()> {
    let (hereda, base) = base_cursores()?;
    let dir = compartido()?.join("icons").join(id);
    let real = |p: &Path| fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    for (principal, datos, extra) in [("left_ptr", flecha, &["default", "arrow"][..]), ("pointer", mano, &["hand1", "hand2", "pointing_hand"][..])] {
        escribir(dir.join("cursors").join(principal), datos)?;
        let destino = real(&base.join(principal));
        let mut iguales: BTreeSet<String> = extra.iter().map(|s| s.to_string()).collect();
        for e in fs::read_dir(&base).into_iter().flatten().flatten() {
            if real(&e.path()) == destino {
                iguales.insert(e.file_name().to_string_lossy().into_owned());
            }
        }
        for n in iguales.iter().filter(|n| !["left_ptr", "pointer"].contains(&n.as_str())) {
            enlazar(&dir.join("cursors").join(n), principal)?;
        }
    }
    escribir(dir.join("index.theme"), format!("[Icon Theme]\nName={nombre}\n{comentario}Inherits={hereda}\n"))?;
    let iconos = casa()?.join(".icons");
    fs::create_dir_all(&iconos)?;
    let l = iconos.join(id);
    if l.symlink_metadata().is_err() {
        symlink(&dir, &l)?;
    }
    Ok(())
}

/// Punto a distancia `r` y ángulo `a` (en grados) de un centro.
pub fn polar(cx: f64, cy: f64, r: f64, grados: f64) -> P {
    let a = grados * (PI / 180.0);
    (cx + r * a.cos(), cy + r * a.sin())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colores() {
        assert_eq!(rgb("#e60012"), "230,0,18");
        assert_eq!(mezcla("#000000", "#ffffff", 0.5), "#808080"); // 127,5 redondea al par
        assert_eq!(mezcla("#4b5bd6", "#000000", 0.0), "#4b5bd6");
    }

    #[test]
    fn recorte() {
        let cuadro = vec![(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
        assert_eq!(recortar(cuadro.clone(), 5.0, 0.0, 20.0, 5.0), vec![(5.0, 5.0), (5.0, 0.0), (10.0, 0.0), (10.0, 5.0)]);
        assert!(recortar(cuadro, 11.0, 0.0, 20.0, 5.0).is_empty());
    }
}
