//! Escritorio de Marvel: un solo diseño de cómic que toma los colores y el emblema del héroe elegido.

pub mod emblema;

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::PathBuf;

use anyhow::{bail, Context as _, Result};
use serde_json::{json, Value};

use crate::comun::{casa, compartido, hex, mezcla};

pub const INICIAL: &str = "iron-man";
/// Los temas generados se llaman «Marvel-<héroe>».
pub const PREFIJO: &str = "Marvel-";

#[derive(Clone, Debug, PartialEq)]
pub struct Heroe {
    pub id: String,
    pub nombre: String,
    pub color: String,
    pub segundo: String,
    pub emblema: String,
    pub grupo: String,
}

fn es_color(c: &str) -> bool {
    c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

fn leer(t: &str, emblemas: &HashMap<&str, &str>) -> Result<Vec<Heroe>> {
    let mut v = vec![];
    for l in t.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let campos: Vec<&str> = l.split('|').map(str::trim).collect();
        let &[id, nombre, color, segundo, emblema, grupo] = &campos[..] else { bail!("un héroe lleva 6 datos separados por «|»: {l}") };
        // el id acaba en nombres de archivo
        if id.is_empty() || !id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') {
            bail!("«{id}»: el id solo admite minúsculas, números y guiones");
        }
        // el nombre se escribe dentro de archivos INI, JSON, SVG y QML
        if nombre.is_empty() || !nombre.chars().all(|c| c.is_alphanumeric() || " .-'".contains(c)) {
            bail!("«{nombre}»: el nombre solo admite letras, números, espacios, puntos, guiones y apóstrofos");
        }
        if !es_color(color) || !es_color(segundo) {
            bail!("{id}: los colores se escriben #rrggbb");
        }
        if !emblemas.contains_key(emblema) {
            bail!("{id}: no conozco el emblema «{emblema}»");
        }
        v.push(Heroe { id: id.into(), nombre: nombre.into(), color: color.into(), segundo: segundo.into(), emblema: emblema.into(), grupo: grupo.into() });
    }
    Ok(v)
}

fn emblemas() -> HashMap<&'static str, &'static str> {
    include_str!("emblemas.txt").lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once(':')).collect()
}

/// Los de fábrica y los que añada cada quien; uno propio con el mismo id sustituye al de fábrica.
pub fn todos() -> Result<Vec<Heroe>> {
    let e = emblemas();
    let mut v = leer(include_str!("heroes.txt"), &e)?;
    let propios = compartido()?.join("escritorios/heroes.txt");
    if let Ok(t) = fs::read_to_string(&propios) {
        for h in leer(&t, &e).with_context(|| format!("en {}", propios.display()))? {
            match v.iter_mut().find(|x| x.id == h.id) {
                Some(x) => *x = h,
                None => v.push(h),
            }
        }
    }
    Ok(v)
}

pub fn buscar(id: &str) -> Result<Heroe> {
    todos()?.into_iter().find(|h| h.id == id).with_context(|| format!("no conozco a «{id}»: mira la lista con «temas heroes»"))
}

/// Héroe del tema que hay puesto, si es uno de estos.
pub fn de_plasmarc(t: &str) -> Option<String> {
    t.lines().find_map(|l| l.strip_prefix("name=")?.strip_prefix(PREFIJO)).map(String::from)
}

pub fn puesto() -> Result<Option<String>> {
    let d = std::env::var_os("XDG_CONFIG_HOME").filter(|d| !d.is_empty()).map_or(casa()?.join(".config"), PathBuf::from);
    Ok(fs::read_to_string(d.join("plasmarc")).ok().and_then(|t| de_plasmarc(&t)))
}

impl Heroe {
    pub fn tema(&self) -> String {
        format!("{PREFIJO}{}", self.id)
    }

    pub fn fondo(&self) -> String {
        format!("marvel-{}", self.id)
    }

    pub fn capas(&self) -> Result<Vec<emblema::Capa>> {
        emblema::leer(emblemas()[self.emblema.as_str()]).with_context(|| format!("en el emblema «{}»", self.emblema))
    }

    pub fn json(&self) -> Result<Value> {
        let capas: Vec<Value> = self.capas()?.iter().map(emblema::Capa::json).collect();
        let p = self.paleta();
        let paleta = json!({"color": p.color, "claro": p.claro, "acento": p.acento, "negro": p.negro, "segundo": p.segundo});
        Ok(json!({"id": self.id, "nombre": self.nombre, "grupo": self.grupo, "color": self.color, "segundo": self.segundo, "paleta": paleta, "emblema": capas}))
    }

    pub fn paleta(&self) -> Paleta {
        Paleta::new(self)
    }
}

// ---------------------------------------------------------------- colores

fn luz(h: &str) -> f64 {
    let [r, g, b] = hex(h).map(|v| {
        let v = f64::from(v) / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

pub fn contraste(a: &str, b: &str) -> f64 {
    let (a, b) = (luz(a), luz(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Acerca `c` a `hacia` lo justo para que se lea sobre `fondo`.
fn legible(c: &str, hacia: &str, fondo: &str, minimo: f64) -> String {
    (0..=20).map(|i| mezcla(c, hacia, f64::from(i) / 20.0)).find(|x| contraste(x, fondo) >= minimo).unwrap_or_else(|| hacia.into())
}

/// Los papeles de los colores de Persona 5 (el diseño de partida) pasados a los del héroe.
#[derive(Debug, PartialEq)]
pub struct Paleta {
    pub tema: String,
    pub nombre: String,
    pub color: String,
    pub claro: String,
    /// El color principal, aclarado lo justo para usarlo también como letra sobre negro.
    pub acento: String,
    pub negro: String,
    pub segundo: String,
    mapa: HashMap<&'static str, String>,
}

pub const PAPEL: &str = "#f8f6f0";

impl Paleta {
    fn new(h: &Heroe) -> Self {
        let negro = mezcla("#0a0a0c", &h.color, 0.09);
        // encima del color principal va letra clara; y él mismo se distingue del negro
        let color = legible(&h.color, "#000000", PAPEL, 4.0);
        let acento = legible(&color, "#ffffff", &negro, 3.6);
        let claro = legible(&color, "#ffffff", &negro, 5.0);
        let segundo = legible(&h.segundo, "#ffffff", &negro, 5.0);
        let mut mapa = HashMap::from([
            ("#e60012", color.clone()), ("#0b0b0b", negro.clone()), ("#f6f4ef", PAPEL.into()), ("#ffcf3f", segundo.clone()),
            ("#b3000f", mezcla(&color, "#000000", 0.22)), ("#8f000c", mezcla(&color, "#000000", 0.4)), ("#ffd0d4", mezcla(&color, "#ffffff", 0.82)),
            ("#ff1f3d", mezcla(&color, "#ffffff", 0.14)), ("#ff4a58", claro.clone()), ("#ff5a66", segundo.clone()), ("#c98a8f", mezcla(&claro, "#b4b4b4", 0.5)),
        ]);
        // los grises van del negro al papel del héroe
        for g in ["#101010", "#191919", "#151515", "#1d1d1d", "#2a2a2a", "#0d0d0d", "#1a1a1a", "#5a5652", "#3a3a3a", "#777777", "#444444", "#9a9590"] {
            mapa.insert(g, mezcla(&negro, PAPEL, (f64::from(hex(g)[0]) - 11.0) / 235.0));
        }
        Paleta { tema: h.tema(), nombre: h.nombre.clone(), color, claro, acento, negro, segundo, mapa }
    }

    pub fn c<'a>(&'a self, h: &'a str) -> &'a str {
        self.mapa.get(h).map_or(h, String::as_str)
    }
}

// ---------------------------------------------------------------- limpieza

/// Quita los temas de héroes que ya no usa ningún perfil ni el escritorio de ahora.
pub fn limpiar(deja: &str) -> Result<()> {
    let s = compartido()?;
    let mut usados = BTreeSet::from([deja.to_string()]);
    usados.extend(puesto()?);
    for e in fs::read_dir(s.join("escritorios")).into_iter().flatten().flatten() {
        usados.extend(fs::read_to_string(e.path().join("archivos/plasmarc")).ok().and_then(|t| de_plasmarc(&t)));
    }
    let carpetas = [
        s.join("color-schemes"), s.join("plasma/desktoptheme"), s.join("plasma/look-and-feel"), s.join("aurorae/themes"), s.join("konsole"), s.join("icons"), casa()?.join(".icons"),
    ];
    for e in carpetas.iter().filter_map(|d| fs::read_dir(d).ok()).flatten().flatten() {
        let n = e.file_name().to_string_lossy().into_owned();
        let Some(id) = n.strip_prefix(PREFIJO) else { continue };
        let id = [".colors", ".colorscheme", ".profile", "-cursors"].iter().find_map(|f| id.strip_suffix(f)).unwrap_or(id);
        if usados.contains(id) {
            continue;
        }
        if e.file_type()?.is_dir() { fs::remove_dir_all(e.path())? } else { fs::remove_file(e.path())? }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cien_heroes_distintos_y_legibles() {
        let v = leer(include_str!("heroes.txt"), &emblemas()).unwrap();
        assert_eq!(v.len(), 100);
        assert_eq!(v.iter().map(|h| &h.id).collect::<BTreeSet<_>>().len(), 100);
        assert_eq!(v.iter().map(|h| (&h.color, &h.segundo)).collect::<BTreeSet<_>>().len(), 100);
        for h in &v {
            assert!(!h.capas().unwrap().is_empty(), "{}", h.id);
            let p = h.paleta();
            for (que, a, b, min) in [("color", p.color.as_str(), PAPEL, 4.0), ("claro", &p.claro, &p.negro, 5.0), ("acento", &p.acento, &p.negro, 3.6), ("letra sobre acento", &p.acento, PAPEL, 3.0), ("segundo", &p.segundo, &p.negro, 5.0), ("papel", PAPEL, &p.negro, 10.0)] {
                assert!(contraste(a, b) >= min, "{} {que}: {:.1}", h.id, contraste(a, b));
            }
        }
    }

    #[test]
    fn todos_los_emblemas_se_leen_y_se_usan() {
        let v = leer(include_str!("heroes.txt"), &emblemas()).unwrap();
        for (n, t) in emblemas() {
            emblema::leer(t).unwrap_or_else(|e| panic!("{n}: {e:#}"));
            assert!(v.iter().any(|h| h.emblema == n), "nadie usa «{n}»");
        }
    }

    #[test]
    fn rechaza_lo_que_romperia_un_archivo() {
        let e = emblemas();
        for l in ["../x | A | #112233 | #112233 | rayo | G", "x | A\"; | #112233 | #112233 | rayo | G", "x | A | rojo | #112233 | rayo | G", "x | A | #112233 | #112233 | nada | G", "x | A"] {
            assert!(leer(l, &e).is_err(), "{l}");
        }
        assert_eq!(leer("# nota\n\nx | Ñu 2 | #112233 | #112233 | rayo | G", &e).unwrap().len(), 1);
    }
}
