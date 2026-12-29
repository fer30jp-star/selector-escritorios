//! Botones de la barra de título de tessel-wc (labwc) para cada escritorio.
//!
//! Escribe junto al themerc del tema las imágenes SVG con los nombres que lee labwc:
//!   close, max, max_toggled, iconify, menu  +  _hover  +  -active / -inactive   (p. ej. max_toggled_hover-active.svg)
//! y al final del themerc un bloque propio, delimitado, con el tamaño de los botones y el relleno de la barra.

use std::f64::consts::PI;
use std::fs;
use std::path::Path;

use anyhow::Result;

use super::escribir;

pub const INI: &str = "# >>> botones.py (no editar: se regenera)";
pub const FIN: &str = "# <<< botones.py";
const NOMBRES: &[&str] = &["close", "max", "max_toggled", "iconify", "menu"];

fn pt(cx: f64, cy: f64, r: f64, a: f64) -> (f64, f64) {
    (cx + r * a.cos(), cy + r * a.sin())
}
fn poli(p: impl Iterator<Item = (f64, f64)>) -> String {
    p.map(|(x, y)| format!("{x:.2},{y:.2}")).collect::<Vec<_>>().join(" ")
}
fn estrella(cx: f64, cy: f64, r_ext: f64, r_int: f64, rot: f64) -> String {
    let n = 5.0;
    poli((0..10).map(|k| pt(cx, cy, if k % 2 == 0 { r_ext } else { r_int }, (rot + 180.0 / n * k as f64).to_radians())))
}

// ------------------------------------------------------------------ Persona 5: placas sesgadas negro/rojo/blanco

const RED: &str = "#e60012";
const BLK: &str = "#0b0b0b";
const WHT: &str = "#f6f4ef";

fn p5_glifo(nombre: &str, f: &str) -> String {
    match nombre {
        "close" => format!(r#"<path d="M9.5,5.5 L12.5,5 L15.2,9.6 L19.4,4.8 L21.4,6.2 L16.8,11.8 L20.2,17.6 L17.2,18.6 L14.6,14.2 L9.8,19.2 L8,17.6 L13,11.8 Z" fill="{f}"/>"#),
        "max" => format!(r#"<polygon points="{}" fill="{f}"/>"#, estrella(15.0, 12.4, 8.0, 3.3, -90.0)),
        "max_toggled" => format!(r#"<polygon points="{}" fill="{f}"/>"#, estrella(15.0, 11.6, 6.4, 4.4, 90.0)),
        "iconify" => format!(r#"<polygon points="8.5,13 21.5,11.4 20.6,15.6 7.6,16.6" fill="{f}"/>"#),
        // (d, y, ¿d es decimal?, ¿y es decimal?): se escriben como Python, que pone «19.0» a los decimales enteros.
        _ => [(0.0, 6.6, false, true), (-0.8, 11.0, true, false), (-1.6, 15.4, true, true)]
            .iter()
            .map(|&(d, y, fd, fy)| {
                let n = |v: f64, decimal: bool| if decimal && v.fract() == 0.0 { format!("{v:.1}") } else { format!("{v}") };
                format!(
                    r#"<polygon points="{},{} {},{} {},{} {},{}" fill="{f}"/>"#,
                    n(9.0 + d, fd), n(y, fy), n(21.0 + d, fd), n(y - 1.0, fy), n(20.6 + d, true), n(y + 1.6, true), n(8.6 + d, true), n(y + 2.6, true)
                )
            })
            .collect(),
    }
}

fn persona5(_: &str, nombre: &str, estado: &str) -> String {
    let (canto, placa, mut glifo, mut sombra) = match estado {
        "active" => (WHT, BLK, WHT, RED),
        "inactive" => ("#5a5652", "#141414", "#777777", "#3a3a3a"),
        _ => (WHT, RED, WHT, BLK),
    };
    if nombre == "close" && estado == "active" {
        (glifo, sombra) = (RED, WHT); // el cierre siempre grita
    }
    format!(
        r#"<polygon points="6,1 30,1 24,23 0,23" fill="{canto}"/><polygon points="7.6,2.6 28,2.6 22.8,21.4 2,21.4" fill="{placa}"/><g transform="translate(1.2,1.2)">{}</g>{}"#,
        p5_glifo(nombre, sombra),
        p5_glifo(nombre, glifo)
    )
}

// ------------------------------------------------------------------ Persona 3: esfera de reloj azul y luna

const CYA: &str = "#1e9bff";
const NAV: &str = "#06102a";
const P3W: &str = "#eaf6ff";
const MOON: &str = "#fff0a0";
const P3R: &str = "#ff5470";

fn luna(cx: f64, cy: f64, r: f64, f: &str) -> String {
    format!(
        r#"<path fill-rule="evenodd" fill="{f}" d="M{cx},{} a{r},{r} 0 1,0 0.01,0 Z M{:.2},{:.2} a{:.2},{:.2} 0 1,1 -0.01,0 Z"/>"#,
        cy - r,
        cx + r * 0.45,
        cy - r - 0.6,
        r * 0.86,
        r * 0.86
    )
}

#[allow(clippy::too_many_arguments)]
fn manecillas(cx: f64, cy: f64, f: &str, a1: f64, l1: f64, a2: f64, l2: f64) -> String {
    let (x1, y1) = pt(cx, cy, l1, a1.to_radians());
    let (x2, y2) = pt(cx, cy, l2, a2.to_radians());
    format!(
        r#"<path d="M{x1:.2},{y1:.2} L{cx},{cy} L{x2:.2},{y2:.2}" fill="none" stroke="{f}" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>"#
    )
}

fn p3_glifo(nombre: &str, f: &str, cx: f64, cy: f64) -> String {
    match nombre {
        "close" => manecillas(cx, cy, f, -135.0, 5.0, 45.0, 5.0) + &manecillas(cx, cy, f, -45.0, 5.0, 135.0, 5.0),
        "max" => luna(cx, cy, 5.6, f),
        "max_toggled" => {
            luna(cx, cy, 4.0, f) + &format!(r#"<circle cx="{cx}" cy="{cy}" r="6.6" fill="none" stroke="{f}" stroke-width="1" stroke-dasharray="1.2 1.6"/>"#)
        }
        "iconify" => manecillas(cx, cy, f, 90.0, 5.0, 180.0, 3.4), // las seis y media
        _ => manecillas(cx, cy, f, -90.0, 5.0, 0.0, 3.6),        // las tres
    }
}

fn persona3(_: &str, nombre: &str, estado: &str) -> String {
    let (cx, cy, r) = (13.0, 12.0, 10.4);
    let (mut anillo, mut fondo, mut glifo) = match estado {
        "active" => (CYA, NAV, P3W),
        "inactive" => ("#3d5688", "#0a1634", "#6d7fa6"),
        _ => ("#5ce1ff", "#0a4fa8", "#ffffff"),
    };
    if nombre == "max" && estado != "inactive" {
        glifo = MOON;
    }
    if nombre == "close" && estado == "hover" {
        (anillo, fondo) = (P3R, "#7a1030");
    }
    let marcas: String = [0, 90, 180, 270]
        .iter()
        .map(|a| {
            format!(
                r#"<rect x="{:.2}" y="{:.2}" width="1.4" height="1.4" fill="{anillo}" transform="rotate({a} {cx:.2} {cy:.2})"/>"#,
                cx - 0.7,
                cy - r + 1.2
            )
        })
        .collect();
    format!(
        r#"<circle cx="{cx}" cy="{cy}" r="{r}" fill="{fondo}"/><circle cx="{cx}" cy="{cy}" r="{}" fill="none" stroke="{anillo}" stroke-width="1.4"/>{marcas}{}"#,
        r - 0.7,
        p3_glifo(nombre, glifo, cx, cy)
    )
}

// ------------------------------------------------------------------ Naruto: placa de acero, shuriken, espiral, kunai

const ORG: &str = "#ff7a00";
const INK: &str = "#241a12";
const STEEL: &str = "#c3cad0";
const NRED: &str = "#c8202f";
const LEAF: &str = "#5f8f3e";

fn shuriken(f: &str) -> String {
    let (c, r_ext, r_int) = (13.0, 8.4, 2.9);
    let p = poli((0..8).map(|i| pt(c, c, if i % 2 == 0 { r_ext } else { r_int }, PI / 4.0 + i as f64 * PI / 4.0)));
    format!(r#"<path fill-rule="evenodd" fill="{f}" d="M{p} Z M{},{c} a1.7,1.7 0 1,0 -3.4,0 a1.7,1.7 0 1,0 3.4,0 Z"/>"#, c + 1.7)
}

fn espiral(f: &str, r: f64, vueltas: f64) -> String {
    let c = 13.0;
    let p = poli((0..=60).map(|i| pt(c, c, r * i as f64 / 60.0, i as f64 / 60.0 * vueltas * 2.0 * PI)));
    format!(r#"<path d="M{p}" fill="none" stroke="{f}" stroke-width="2" stroke-linecap="round"/>"#)
}

/// De pie, con la punta hacia abajo.
fn kunai(f: &str) -> String {
    format!(
        r#"<circle cx="13" cy="5.4" r="1.9" fill="none" stroke="{f}" stroke-width="1.3"/><rect x="12" y="7.2" width="2" height="5" fill="{f}"/><polygon points="13,22 9.2,15 13,12 16.8,15" fill="{f}"/>"#
    )
}

fn naruto(_: &str, nombre: &str, estado: &str) -> String {
    let caliente = match nombre {
        "close" => NRED,
        "iconify" => LEAF,
        _ => ORG,
    };
    let (placa, glifo) = match estado {
        "active" => (STEEL, INK),
        "inactive" => ("#5d564d", "#2b2520"),
        _ => (caliente, "#fff8e8"),
    };
    let remaches: String = [4.6, 21.4]
        .iter()
        .flat_map(|x| [4.6, 21.4].map(|y| format!(r##"<circle cx="{x}" cy="{y}" r=".8" fill="#0d1726" fill-opacity=".45"/>"##)))
        .collect();
    let g = match nombre {
        "close" => shuriken(glifo),
        "max" => espiral(glifo, 7.0, 2.2),
        "max_toggled" => espiral(glifo, 5.4, 1.6),
        "iconify" => kunai(glifo),
        // remolino de la Hoja
        _ => espiral(glifo, 4.6, 1.4) + &format!(r#"<path d="M13,13 m4.6,0 L21,19.5 L15.2,17.4" fill="{glifo}"/>"#),
    };
    format!(
        r##"<rect x="1" y="1" width="24" height="24" rx="5" fill="#0d1726"/><rect x="2" y="2" width="22" height="22" rx="4" fill="{placa}"/><rect x="3" y="3" width="20" height="9" rx="3" fill="#fff" fill-opacity=".22"/>{remaches}{g}"##
    )
}

// ------------------------------------------------------------------ Caelestia: gotas de cristal (cerrar rosa, maximizar cian, minimizar lila)

struct Paleta {
    rosa: &'static str,
    cian: &'static str,
    lila: &'static str,
    acento: &'static str,
    texto: &'static str,
    signo: &'static str,
}

fn caelestia(p: &str, nombre: &str, estado: &str) -> String {
    let pal = if p == "caelestia-oscuro" {
        Paleta { rosa: "#f3a6cf", cian: "#84dcec", lila: "#b9b4ff", acento: "#b9b4ff", texto: "#ece9f4", signo: "#101018" }
    } else {
        Paleta { rosa: "#c2558f", cian: "#157f9c", lila: "#7d6fe0", acento: "#4b5bd6", texto: "#1d2033", signo: "#ffffff" }
    };
    let c = match nombre {
        _ if estado == "inactive" => pal.texto,
        "close" => pal.rosa,
        "max" | "max_toggled" => pal.cian,
        "iconify" => pal.lila,
        _ => pal.acento,
    };
    let op = match estado {
        "inactive" => 0.24,
        "hover" => 1.0,
        _ => 0.92,
    };
    let activo = estado != "inactive";
    let (claro, hondo) = (super::mezcla(c, "#ffffff", 0.55), super::mezcla(c, "#000000", 0.22));
    let mut s = format!(
        r##"<defs><radialGradient id="g" cx=".38" cy=".3" r=".78"><stop offset="0" stop-color="{claro}"/><stop offset=".55" stop-color="{c}"/><stop offset="1" stop-color="{hondo}"/></radialGradient></defs><circle cx="10" cy="10.4" r="7.4" fill="#000" fill-opacity="{}"/><circle cx="10" cy="10" r="7" fill="url(#g)" fill-opacity="{op}"/><circle cx="10" cy="10" r="6.5" fill="none" stroke="#fff" stroke-opacity="{}" stroke-width=".9"/><ellipse cx="9" cy="6.2" rx="3.6" ry="1.7" fill="#fff" fill-opacity="{}"/>"##,
        if activo { 0.1 } else { 0.0 },
        if activo { 0.45 } else { 0.2 },
        if activo { 0.55 } else { 0.18 },
    );
    if estado == "hover" {
        let signo = match nombre {
            "close" => "M7.4,7.4 L12.6,12.6 M12.6,7.4 L7.4,12.6",
            "max" => "M7.4,12.2 L10,7.8 L12.6,12.2 Z",
            "max_toggled" => "M7.4,7.8 L10,12.2 L12.6,7.8 Z",
            "iconify" => "M7,10 L13,10",
            _ => "M6.8,10 L6.9,10 M10,10 L10.1,10 M13.1,10 L13.2,10",
        };
        s += &format!(
            r#"<path d="{signo}" fill="none" stroke="{}" stroke-width="{}" stroke-linecap="round" stroke-linejoin="round"/>"#,
            pal.signo,
            if nombre == "menu" { 2.2 } else { 1.5 }
        );
    }
    s
}

// ------------------------------------------------------------------ Original: nórdico, trazo fino

fn original(_: &str, nombre: &str, estado: &str) -> String {
    let (bg, f) = if estado == "hover" {
        let (fondo, f) = if nombre == "close" { ("#bf616a", "#eceff4") } else { ("#434c5e", "#8fbcbb") };
        (format!(r#"<rect x="1" y="1" width="22" height="20" rx="5" fill="{fondo}"/>"#), f)
    } else {
        (String::new(), if estado == "active" { "#d3dae3" } else { "#7b8394" })
    };
    let d = match nombre {
        "close" => "M8,7 L16,15 M16,7 L8,15",
        "max" => "M7.5,6.5 h9 v9 h-9 Z",
        "max_toggled" => "M7,9 h7 v7 h-7 Z M10,9 v-3 h7 v7 h-3",
        "iconify" => "M7.5,11 L16.5,11",
        _ => "M7,7.5 L17,7.5 M7,11 L17,11 M7,14.5 L17,14.5",
    };
    bg + &format!(r#"<path d="{d}" fill="none" stroke="{f}" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"#)
}

// ------------------------------------------------------------------ medidas por tema (claves que entiende tessel-wc)

type Dibujo = fn(&str, &str, &str) -> String;

/// (dibujo, ancho, alto, separación, relleno horizontal, relleno vertical)
fn tema(p: &str) -> Option<(Dibujo, u32, u32, u32, u32, u32)> {
    Some(match p {
        "persona5" => (persona5, 30, 24, 1, 6, 4),
        "persona3" => (persona3, 26, 24, 4, 6, 4),
        "naruto" => (naruto, 26, 26, 5, 8, 4),
        "caelestia" | "caelestia-oscuro" => (caelestia, 20, 20, 7, 12, 7),
        "original" => (original, 24, 22, 3, 8, 4),
        _ => return None,
    })
}

fn svg(w: u32, h: u32, cuerpo: &str) -> String {
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">{cuerpo}</svg>\n")
}

fn bloque(w: u32, h: u32, sep: u32, pw: u32, ph: u32) -> String {
    // window.button.hover.bg.color transparente: las imágenes _hover ya traen su efecto.
    format!(
        "{INI}\nwindow.button.width: {w}\nwindow.button.height: {h}\nwindow.button.spacing: {sep}\n\
         window.titlebar.padding.width: {pw}\nwindow.titlebar.padding.height: {ph}\n\
         window.button.hover.bg.color: #00000000\n{FIN}\n"
    )
}

/// El bloque de botones de un themerc, si lo tiene.
pub fn bloque_de(t: &str) -> Option<&str> {
    let a = t.find(INI)?;
    let b = t[a..].find(FIN)? + a + FIN.len();
    Some(&t[a..b])
}

/// Quita el bloque anterior (si lo hay) y pone `nuevo` al final: en labwc gana la última asignación.
pub fn con_bloque(t: &str, nuevo: &str) -> String {
    let mut t = t.to_string();
    while let Some(b) = bloque_de(&t) {
        let a = t.find(b).unwrap();
        let (mut x, mut y) = (a, a + b.len());
        if t[..x].ends_with('\n') {
            x -= 1;
        }
        if t[y..].starts_with('\n') {
            y += 1;
        }
        t.replace_range(x..y, "\n");
    }
    let nuevo = if nuevo.ends_with('\n') { nuevo.to_string() } else { format!("{nuevo}\n") };
    format!("{}\n{nuevo}", t.trim_end_matches('\n'))
}

/// Escribe los botones de `p` en `dir` y devuelve su bloque de themerc (None: ese escritorio no tiene diseño propio).
pub fn poner(p: &str, dir: &Path) -> Result<Option<String>> {
    let Some((dibujo, w, h, sep, pw, ph)) = tema(p) else { return Ok(None) };
    for nombre in NOMBRES {
        for hover in ["", "_hover"] {
            for foco in ["active", "inactive"] {
                // labwc también resalta en ventanas sin foco
                let estado = if hover.is_empty() { foco } else { "hover" };
                let base = format!("{nombre}{hover}-{foco}");
                for ext in [".png", ".xbm"] {
                    // que no quede una imagen vieja con más prioridad
                    let viejo = dir.join(format!("{base}{ext}"));
                    if viejo.exists() {
                        fs::remove_file(viejo)?;
                    }
                }
                escribir(&dir.join(format!("{base}.svg")), &svg(w, h, &dibujo(p, nombre, estado)))?;
            }
        }
    }
    Ok(Some(bloque(w, h, sep, pw, ph)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bloque_sin_duplicar() {
        let b = bloque(30, 24, 1, 6, 4);
        let t = con_bloque("a: 1\n", &b);
        assert_eq!(t, format!("a: 1\n{b}"));
        assert_eq!(con_bloque(&t, &b), t, "repetirlo no duplica");
        let medio = format!("a: 1\n{b}c: 2\n");
        assert_eq!(con_bloque(&medio, &b), format!("a: 1\nc: 2\n{b}"));
        assert_eq!(bloque_de(&t).unwrap(), b.trim_end());
    }

    #[test]
    fn dibujos() {
        for p in ["persona5", "persona3", "naruto", "caelestia", "caelestia-oscuro", "original"] {
            let (d, ..) = tema(p).unwrap();
            for n in NOMBRES {
                for e in ["active", "inactive", "hover"] {
                    let s = d(p, n, e);
                    assert!(s.starts_with('<') && !s.contains("NaN"), "{p} {n} {e}");
                }
            }
        }
        // El cierre activo: sombra blanca y aspa roja encima.
        let cierre = persona5("", "close", "active");
        assert!(cierre.contains(&format!("fill=\"{WHT}\"/></g>")) && cierre.ends_with(&format!("fill=\"{RED}\"/>")));
        assert!(tema("otro").is_none());
    }
}
