//! Escritorios en Tessel (tessel-wc, que es un labwc, y tessel-dock).
//!
//! Cada perfil de KDE se convierte una vez en `<perfil>/tessel/`:
//!   apariencia.json  esquema claro/oscuro, iconos, cursor, letra y tema de ventanas
//!   dock.json        cambios sobre ~/.config/tessel/dock/config.json (colores, forma, posición)
//!   gtk/colors.css   colores de GTK sacados del esquema de KDE
//! y en `~/.local/share/themes/Escritorio-<perfil>/tessel-wc/`, el tema de ventanas con sus botones
//! (no en `openbox-3/`: tessel-dock reescribe ese themerc y sus SVG con su propia paleta).
//! Aquí no hay plasmashell que parar: se escriben los archivos y se recargan compositor y dock.
//! La primera vez se guarda lo que tenía Tessel como el perfil `tessel-original`.

mod botones;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use serde_json::{json, Map, Value};

use crate::ini::Ini;
use crate::{check_name, config, displays, home, list, output, profile, read, root, run, save_wallpapers, write};

/// Lo que había en Tessel antes del primer cambio.
pub const ORIGINAL: &str = "tessel-original";
const GS: &str = "org.gnome.desktop.interface";
/// Se respaldan la primera vez (relativos a ~/.config).
const RESPALDO: &[&str] = &["tessel/dock/config.json", "tessel-wc/rc.xml", "gtk-3.0/colors.css", "gtk-4.0/colors.css"];
const GSETTINGS: &[&str] = &["color-scheme", "icon-theme", "cursor-theme", "cursor-size", "font-name"];
const CABECERA_CSS: &str = "/* Generado por el Selector de escritorios */\n";
/// Claves del dock que pone cada perfil además de las de su estilo.
const CLAVES_DOCK: &[&str] = &["match_wallpaper", "accent_color", "background_color", "apps_background_color", "colored_window_buttons"];

/// ¿Es una sesión de Tessel?
pub fn es_tessel() -> bool {
    std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.contains("Tessel"))
}

fn rc() -> PathBuf {
    config().join("tessel-wc/rc.xml")
}
fn dock() -> PathBuf {
    config().join("tessel/dock/config.json")
}
fn original() -> PathBuf {
    root().join(ORIGINAL)
}
fn tema(p: &str) -> String {
    format!("Escritorio-{p}")
}
fn themerc_de(p: &str) -> PathBuf {
    home().join(".local/share/themes").join(tema(p)).join("tessel-wc/themerc")
}

/// Escritura atómica que crea las carpetas y respeta los enlaces simbólicos.
fn escribir(p: &Path, texto: &str) -> Result<()> {
    let p = if p.is_symlink() { fs::canonicalize(p)? } else { p.to_path_buf() };
    if let Some(d) = p.parent() {
        fs::create_dir_all(d)?;
    }
    write(&p, texto)
}

fn json_bonito(v: &Value) -> Result<String> {
    Ok(serde_json::to_string_pretty(v)? + "\n")
}

// ---------------------------------------------------------------- colores

/// «r,g,b» de KDE a «#rrggbb».
fn hexa(v: &str, defecto: &str) -> String {
    let c: Vec<Option<u8>> = v.split(',').take(3).map(|x| x.trim().parse().ok()).collect();
    match c[..] {
        [Some(r), Some(g), Some(b)] => format!("#{r:02x}{g:02x}{b:02x}"),
        _ => defecto.into(),
    }
}

fn rgb(h: &str) -> [f64; 3] {
    let c = |i: usize| h.get(i..i + 2).and_then(|x| u8::from_str_radix(x, 16).ok()).unwrap_or(0) as f64;
    [c(1), c(3), c(5)]
}

/// Luminosidad de 0 a 1.
fn luz(h: &str) -> f64 {
    let [r, g, b] = rgb(h);
    (0.299 * r + 0.587 * g + 0.114 * b) / 255.0
}

/// Luminancia relativa (WCAG).
fn lum(h: &str) -> f64 {
    let f = |v: f64| {
        let v = v / 255.0;
        if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    let [r, g, b] = rgb(h);
    0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b)
}

/// Contraste WCAG entre dos colores (de 1 a 21).
fn contraste(a: &str, b: &str) -> f64 {
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

fn gris(h: &str) -> bool {
    let c = rgb(h);
    c.iter().cloned().fold(f64::MIN, f64::max) - c.iter().cloned().fold(f64::MAX, f64::min) < 12.0
}

/// Mezcla `a` con `b` en proporción `t` (0 = solo `a`).
fn mezcla(a: &str, b: &str, t: f64) -> String {
    let (a, b) = (rgb(a), rgb(b));
    let c = |i: usize| (a[i] * (1.0 - t) + b[i] * t).round_ties_even() as u8;
    format!("#{:02x}{:02x}{:02x}", c(0), c(1), c(2))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Colores {
    fondo: String,
    texto: String,
    vista: String,
    boton: String,
    acento: String,
    sobre: String,
    rojo: String,
    wm_bg: String,
    wm_fg: String,
    wm_inactivo: String,
}

impl Colores {
    /// Los saca del esquema de colores de un kdeglobals.
    fn de_kdeglobals(kg: &Ini) -> Self {
        let g = |s: &str, k: &str, d: &str| hexa(kg.get(s, k).unwrap_or(""), d);
        let mut c = Colores {
            fondo: g("[Colors:Window]", "BackgroundNormal", "#202020"),
            texto: g("[Colors:Window]", "ForegroundNormal", "#eeeeee"),
            vista: g("[Colors:View]", "BackgroundNormal", "#181818"),
            boton: g("[Colors:Button]", "BackgroundNormal", "#303030"),
            acento: g("[Colors:Selection]", "BackgroundNormal", "#3f8cff"),
            sobre: g("[Colors:Selection]", "ForegroundNormal", "#ffffff"),
            rojo: g("[Colors:Window]", "ForegroundNegative", "#e5484d"),
            wm_bg: g("[WM]", "activeBackground", "#202020"),
            wm_fg: g("[WM]", "activeForeground", "#eeeeee"),
            wm_inactivo: g("[WM]", "inactiveBackground", "#2a2a2a"),
        };
        // Un acento igual al fondo no se vería: se usa el del foco.
        if c.acento == c.fondo {
            c.acento = g("[Colors:Window]", "DecorationFocus", "#3f8cff");
        }
        // El acento tiene que verse sobre el fondo (indicadores del dock, bordes): contraste mínimo 3.
        let hacia = if luz(&c.fondo) < 0.5 { "#ffffff" } else { "#000000" };
        let a0 = c.acento.clone();
        for i in 1..=10 {
            if contraste(&c.acento, &c.fondo) >= 3.0 {
                break;
            }
            c.acento = mezcla(&a0, hacia, i as f64 * 0.06);
        }
        if contraste(&c.sobre, &c.acento) < 4.5 {
            let oscuro_gana = contraste("#101010", &c.acento) > contraste("#ffffff", &c.acento);
            c.sobre = if oscuro_gana { "#101010" } else { "#ffffff" }.into();
        }
        // Barra inactiva gris con una activa de color (persona3): que siga el color del tema.
        if gris(&c.wm_inactivo) && !gris(&c.wm_bg) {
            c.wm_inactivo = mezcla(&c.wm_bg, &c.fondo, 0.5);
        }
        c
    }

    fn a_json(&self) -> Value {
        json!({
            "fondo": self.fondo, "texto": self.texto, "vista": self.vista, "boton": self.boton,
            "acento": self.acento, "sobre": self.sobre, "rojo": self.rojo,
            "wm_bg": self.wm_bg, "wm_fg": self.wm_fg, "wm_inactivo": self.wm_inactivo,
        })
    }
}

/// Lo que no sale del esquema de colores: forma del dock y letra de cada estética.
struct Estilo {
    letra: &'static str,
    radio: u32,
    dock: Value,
}

fn estilo(p: &str) -> Estilo {
    let caelestia = |transparencia: u32| Estilo {
        letra: "Rubik",
        radio: 14,
        dock: json!({"rounded_corners": true, "bar_rounded_corners": true, "float_mode": false, "frosted": true, "frost_strength": 70,
                     "transparency": transparencia, "edge": "left", "mode": "bar", "bar_height": 56, "bar_islands": false}),
    };
    match p {
        "persona5" => Estilo {
            letra: "Anton",
            radio: 0,
            dock: json!({"rounded_corners": false, "bar_rounded_corners": false, "float_mode": false, "frosted": false,
                         "transparency": 8, "edge": "bottom", "mode": "bar", "bar_height": 44}),
        },
        "naruto" => Estilo {
            letra: "Reggae One",
            radio: 6,
            dock: json!({"rounded_corners": true, "bar_rounded_corners": true, "float_mode": true, "frosted": false,
                         "transparency": 6, "edge": "top", "mode": "bar", "bar_height": 44}),
        },
        "caelestia" => caelestia(42),
        "caelestia-oscuro" => caelestia(30),
        _ => Estilo { letra: "Noto Sans", radio: 8, dock: json!({}) },
    }
}

/// Tema de ventanas de labwc/tessel-wc.
fn themerc(p: &str, c: &Colores) -> String {
    let (txt, act, ina) = (&c.wm_fg, &c.wm_bg, &c.wm_inactivo);
    let apagado = mezcla(txt, ina, 0.5);
    format!(
        "# Generado por el Selector de escritorios ({p})
border.width: 1
window.active.border.color: {acento}
window.inactive.border.color: {borde_ina}
window.active.title.bg.color: {act}
window.inactive.title.bg.color: {ina}
window.active.label.text.color: {txt}
window.inactive.label.text.color: {apagado}
window.label.text.justify: center
window.active.button.unpressed.image.color: {txt}
window.inactive.button.unpressed.image.color: {apagado}
window.active.shadow.size: 18
window.inactive.shadow.size: 10
window.active.shadow.color: #00000066
window.inactive.shadow.color: #00000040
menu.items.bg.color: {fondo}
menu.items.text.color: {texto}
menu.items.active.bg.color: {acento}
menu.items.active.text.color: {sobre}
menu.border.color: {acento}
menu.separator.color: {separador}
osd.bg.color: {fondo}
osd.border.color: {acento}
osd.label.text.color: {texto}
window.switcher.preview.border.color: {acento}
",
        acento = c.acento,
        borde_ina = mezcla(ina, txt, 0.15),
        fondo = c.fondo,
        texto = c.texto,
        sobre = c.sobre,
        separador = mezcla(&c.fondo, &c.texto, 0.2),
    )
}

/// Colores con nombre de GTK (los que lee Adwaita / adw-gtk3).
fn gtk_css(c: &Colores) -> String {
    let k = [
        ("accent_color", &c.acento), ("accent_bg_color", &c.acento), ("accent_fg_color", &c.sobre),
        ("window_bg_color", &c.fondo), ("window_fg_color", &c.texto), ("view_bg_color", &c.vista), ("view_fg_color", &c.texto),
        ("headerbar_bg_color", &c.wm_bg), ("headerbar_fg_color", &c.wm_fg), ("card_bg_color", &c.boton), ("card_fg_color", &c.texto),
        ("popover_bg_color", &c.fondo), ("popover_fg_color", &c.texto), ("dialog_bg_color", &c.fondo), ("dialog_fg_color", &c.texto),
        ("sidebar_bg_color", &c.wm_bg), ("sidebar_fg_color", &c.texto), ("destructive_color", &c.rojo), ("destructive_bg_color", &c.rojo),
    ];
    let mut s = CABECERA_CSS.to_string();
    for (a, b) in k {
        s += &format!("@define-color {a} {b};\n");
    }
    s
}

/// Cambios del dock de un perfil: los de su estilo y sus colores.
fn dock_de(p: &str, c: &Colores, e: &Estilo) -> Value {
    let mut d = e.dock.clone();
    let o = d.as_object_mut().expect("el estilo del dock es un objeto");
    o.insert("match_wallpaper".into(), false.into());
    o.insert("accent_color".into(), c.acento.clone().into());
    o.insert("background_color".into(), if p == "naruto" { &c.fondo } else { &c.wm_bg }.clone().into());
    o.insert("apps_background_color".into(), c.fondo.clone().into());
    o.insert("colored_window_buttons".into(), ["persona5", "naruto", "caelestia", "caelestia-oscuro"].contains(&p).into());
    d
}

fn convertido(p: &str) -> bool {
    let t = profile(p).join("tessel");
    ["apariencia.json", "dock.json", "gtk/colors.css"].iter().all(|f| t.join(f).exists()) && themerc_de(p).exists()
}

/// Convierte un perfil de KDE en su versión para Tessel.
pub fn convertir(p: &str) -> Result<()> {
    check_name(p)?;
    let a = profile(p).join("archivos");
    if !a.is_dir() {
        bail!("no existe el perfil «{p}»");
    }
    let kg = Ini::parse(&read(&a.join("kdeglobals")));
    let c = Colores::de_kdeglobals(&kg);
    let e = estilo(p);
    let oscuro = luz(&c.fondo) < 0.5;
    let raton = Ini::parse(&read(&a.join("kcminputrc")));
    let iconos = kg.get("[Icons]", "Theme").filter(|v| !v.is_empty()).unwrap_or(if oscuro { "Papirus-Dark" } else { "Papirus-Light" });
    let cursor = raton.get("[Mouse]", "cursorTheme").filter(|v| !v.is_empty()).unwrap_or("breeze_cursors");
    let tam: u32 = raton.get("[Mouse]", "cursorSize").and_then(|v| v.trim().parse().ok()).unwrap_or(24);
    let ruta = themerc_de(p);
    let mut tema_v = themerc(p, &c);
    // Botones propios; si el escritorio no tiene diseño, se conserva el bloque que ya hubiera.
    match botones::poner(p, ruta.parent().unwrap())? {
        Some(b) => tema_v = botones::con_bloque(&tema_v, &b),
        None => {
            if let Some(b) = botones::bloque_de(&read(&ruta)) {
                tema_v = botones::con_bloque(&tema_v, b);
            }
        }
    }
    escribir(&ruta, &tema_v)?;
    let t = profile(p).join("tessel");
    escribir(&t.join("gtk/colors.css"), &gtk_css(&c))?;
    let ap = json!({
        "version": 1, "oscuro": oscuro, "iconos": iconos, "cursor": cursor, "cursor_tam": tam,
        "letra": e.letra, "ventanas": tema(p), "radio": e.radio, "colores": c.a_json(),
    });
    escribir(&t.join("dock.json"), &json_bonito(&dock_de(p, &c, &e))?)?;
    // El último: su presencia indica que el perfil está convertido.
    escribir(&t.join("apariencia.json"), &json_bonito(&ap)?)?;
    println!("{p}: {}, acento {}, ventanas {}", if oscuro { "oscuro" } else { "claro" }, c.acento, tema(p));
    // dock.json se acaba de reescribir: vuelven las apps fijadas y el orden de la barra.
    python(DISPOSICION, p, "la disposición del dock");
    Ok(())
}

/// `escritorio convertir [perfil…]`; sin nombres, todos.
pub fn convertir_varios(nombres: &[String]) -> Result<()> {
    let todos = if nombres.is_empty() { list() } else { nombres.to_vec() };
    let mut fallos = 0;
    for p in todos.iter().filter(|p| *p != ORIGINAL) {
        if let Err(e) = convertir(p) {
            eprintln!("{p}: {e:#}");
            fallos += 1;
        }
    }
    if fallos > 0 {
        bail!("{fallos} perfil(es) no se pudieron convertir");
    }
    Ok(())
}

// ---------------------------------------------------------------- rc.xml

/// Busca `aguja` desde `desde` saltando los comentarios XML.
fn buscar_fuera_de_comentarios(t: &str, aguja: &str, desde: usize) -> Option<usize> {
    let mut i = desde;
    loop {
        let a = t[i..].find(aguja).map(|x| x + i);
        let c = t[i..].find("<!--").map(|x| x + i);
        match (a, c) {
            (Some(a), Some(c)) if c < a => i = t[c..].find("-->").map(|x| c + x + 3)?,
            (a, _) => return a,
        }
    }
}

/// Bloques que Tessel regenera por su cuenta: de `<!-- tessel… begin… -->` a `<!-- tessel… end -->`.
/// Devuelve sus rangos (comentarios incluidos).
fn bloques(t: &str) -> Result<Vec<(usize, usize)>> {
    let comentarios: Vec<(usize, usize, &str)> = {
        let mut v = vec![];
        let mut i = 0;
        while let Some(a) = t[i..].find("<!--").map(|x| x + i) {
            let Some(b) = t[a..].find("-->").map(|x| a + x + 3) else { bail!("rc.xml: comentario sin cerrar") };
            v.push((a, b, t[a + 4..b - 3].trim()));
            i = b;
        }
        v
    };
    let mut out = vec![];
    let mut k = 0;
    while k < comentarios.len() {
        let (a, _, txt) = comentarios[k];
        let nombre = txt.find(" begin").map(|x| &txt[..x]).filter(|n| n.to_lowercase().contains("tessel"));
        let Some(nombre) = nombre else {
            k += 1;
            continue;
        };
        let fin = format!("{nombre} end");
        let Some(j) = (k + 1..comentarios.len()).find(|&j| comentarios[j].2.starts_with(&fin)) else {
            bail!("rc.xml: el bloque «{nombre}» de Tessel no tiene final; no se toca");
        };
        out.push((a, comentarios[j].1));
        k = j + 1;
    }
    Ok(out)
}

/// Rango del contenido de `<theme>…</theme>` (sin las etiquetas).
fn rango_tema(t: &str) -> Option<(usize, usize)> {
    let a = buscar_fuera_de_comentarios(t, "<theme>", 0)? + "<theme>".len();
    let b = buscar_fuera_de_comentarios(t, "</theme>", a)?;
    Some((a, b))
}

/// Sustituye el contenido de `<theme>` sin tocar nada más; comprueba que los bloques de Tessel quedan intactos.
fn cambiar_tema(t: &str, f: impl FnOnce(&str) -> String) -> Result<String> {
    let antes = bloques(t)?;
    let mut t = t.to_string();
    let (a, b) = match rango_tema(&t) {
        Some(r) => r,
        None => {
            // Sin <theme>: se crea justo antes del cierre.
            let Some(fin) = t.rfind("</labwc_config>") else { bail!("rc.xml no parece una configuración de labwc") };
            t.insert_str(fin, "  <theme>\n  </theme>\n");
            let a = fin + "  <theme>".len();
            (a, a + 3)
        }
    };
    if antes.iter().chain(&bloques(&t)?).any(|&(x, y)| a < y && x < b) {
        bail!("rc.xml: <theme> está dentro de un bloque que gestiona Tessel; no se toca");
    }
    let nuevo = format!("{}{}{}", &t[..a], f(&t[a..b]), &t[b..]);
    let viejos: Vec<&str> = antes.iter().map(|&(x, y)| &t[x..y]).collect();
    let ahora = bloques(&nuevo)?;
    let nuevos: Vec<&str> = ahora.iter().map(|&(x, y)| &nuevo[x..y]).collect();
    if viejos != nuevos {
        bail!("rc.xml: el cambio alteraría un bloque de Tessel; no se toca");
    }
    Ok(nuevo)
}

fn escapar(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Cambia el texto de cada `<etiqueta>…</etiqueta>` que siga a `antes` (con solo espacios en medio;
/// con `antes` vacío, todas).
fn cambiar_texto(c: &str, antes: &str, etiqueta: &str, valido: impl Fn(&str) -> bool, nuevo: &str) -> String {
    let (abre, cierra) = (format!("<{etiqueta}>"), format!("</{etiqueta}>"));
    let mut out = String::new();
    let mut resto = c;
    // Con `antes` vacío se busca la propia etiqueta, para avanzar siempre.
    let buscar = if antes.is_empty() { abre.as_str() } else { antes };
    while let Some(i) = resto.find(buscar) {
        let tras = i + antes.len();
        out += &resto[..tras];
        resto = &resto[tras..];
        let hueco = resto.len() - resto.trim_start().len();
        let dentro = resto[hueco..].strip_prefix(abre.as_str()).and_then(|r| r.find(cierra.as_str()).map(|f| &r[..f]));
        if let Some(v) = dentro.filter(|v| !v.contains('<') && valido(v)) {
            out += &resto[..hueco];
            out += &abre;
            out += nuevo;
            resto = &resto[hueco + abre.len() + v.len()..];
        } else if antes.is_empty() {
            out += &resto[..abre.len()];
            resto = &resto[abre.len()..];
        }
    }
    out + resto
}

/// Pone en `<theme>` el tema de ventanas, el radio de las esquinas y la letra de los títulos.
pub fn editar_tema(t: &str, nombre: Option<&str>, radio: Option<u32>, letra: Option<&str>) -> Result<String> {
    cambiar_tema(t, |cuerpo| {
        let mut c = cuerpo.to_string();
        // El <name> propio del tema va el primero (los de <font> van dentro de su etiqueta).
        let resto = c.trim_start();
        if let Some(f) = resto.strip_prefix("<name>").and_then(|r| r.find("</name>").filter(|&f| !r[..f].contains('<'))) {
            c = resto["<name>".len() + f + "</name>".len()..].to_string();
        }
        if let Some(n) = nombre {
            c = format!("\n    <name>{}</name>{c}", escapar(n));
        }
        if let Some(r) = radio {
            c = cambiar_texto(&c, "", "cornerRadius", |v| !v.is_empty() && v.chars().all(|x| x.is_ascii_digit()), &r.to_string());
        }
        // La letra del tema solo en los títulos: en las apps se queda la de siempre.
        if let Some(l) = letra {
            for lugar in ["ActiveWindow", "InactiveWindow"] {
                c = cambiar_texto(&c, &format!("<font place=\"{lugar}\">"), "name", |_| true, &escapar(l));
            }
        }
        c
    })
}

/// Devuelve a `<theme>` lo que tenía en `respaldo`.
fn reponer_tema(t: &str, respaldo: &str) -> Result<String> {
    let Some((a, b)) = rango_tema(respaldo) else { return Ok(t.to_string()) };
    cambiar_tema(t, |_| respaldo[a..b].to_string())
}

/// Edita rc.xml con el mismo cerrojo que usan las herramientas de Tessel.
fn editar_rc(f: impl FnOnce(&str) -> Result<String>) -> Result<()> {
    let p = rc();
    if !p.exists() {
        eprintln!("No existe {}: no se cambia el tema de ventanas.", p.display());
        return Ok(());
    }
    let cerrojo = fs::OpenOptions::new().create(true).truncate(false).write(true).open(p.with_extension("xml.tessel-lock"))?;
    let inicio = Instant::now();
    while cerrojo.try_lock().is_err() {
        if inicio.elapsed() > Duration::from_secs(5) {
            bail!("rc.xml está ocupado por otra herramienta de Tessel; no se cambió");
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let antes = fs::read_to_string(&p).context("leer rc.xml")?;
    let nuevo = f(&antes)?;
    if nuevo != antes {
        escribir(&p, &nuevo)?;
    }
    Ok(())
}

// ---------------------------------------------------------------- dock

fn objeto(texto: &str, que: &str) -> Result<Map<String, Value>> {
    match serde_json::from_str(texto).with_context(|| format!("{que} no es JSON válido"))? {
        Value::Object(o) => Ok(o),
        _ => bail!("{que} no es un objeto JSON"),
    }
}

/// Aplica los cambios de un perfil a la configuración del dock; el resto (apps fijadas…) se conserva.
pub fn mezclar_dock(base: &str, cambios: &Map<String, Value>) -> Result<String> {
    let mut d = if base.trim().is_empty() { Map::new() } else { objeto(base, "la configuración del dock")? };
    for (k, v) in cambios {
        d.insert(k.clone(), v.clone());
    }
    json_bonito(&Value::Object(d))
}

/// Devuelve a su valor original solo las `claves` que tocan los perfiles.
fn reponer_dock(vivo: &str, respaldo: &str, claves: &[String]) -> Result<String> {
    let mut d = objeto(vivo, "la configuración del dock")?;
    let o = objeto(respaldo, "el respaldo del dock")?;
    for k in claves {
        match o.get(k) {
            Some(v) => {
                d.insert(k.clone(), v.clone());
            }
            None => {
                d.shift_remove(k);
            }
        }
    }
    json_bonito(&Value::Object(d))
}

/// Todas las claves del dock que puede haber cambiado algún perfil.
fn claves_dock() -> Vec<String> {
    let mut v: Vec<String> = CLAVES_DOCK.iter().map(|s| s.to_string()).collect();
    let estilos = ["persona5", "naruto", "caelestia", "caelestia-oscuro"].map(|p| estilo(p).dock);
    let guardados = list().into_iter().filter_map(|p| serde_json::from_str::<Value>(&read(&profile(&p).join("tessel/dock.json"))).ok());
    for d in estilos.into_iter().chain(guardados) {
        v.extend(d.as_object().into_iter().flatten().map(|(k, _)| k.clone()));
    }
    v.sort();
    v.dedup();
    v
}

/// Petición para `org.tessel.Dock.Settings.Apply`: `changes` con lo que cambia y `expected` con su valor actual
/// (el de `Read`), las dos con las mismas claves. None si no hay nada que cambiar.
fn peticion_dock(actual: &Map<String, Value>, objetivo: &Map<String, Value>) -> Option<Value> {
    let mut cambios = Map::new();
    let mut esperado = Map::new();
    for (k, v) in objetivo {
        let ahora = actual.get(k).unwrap_or(&Value::Null);
        // Las apps fijadas nunca pasan por aquí (el dock no las admite en Apply).
        if k != "pins" && ahora != v {
            cambios.insert(k.clone(), v.clone());
            esperado.insert(k.clone(), ahora.clone());
        }
    }
    (!cambios.is_empty()).then(|| json!({"changes": cambios, "expected": esperado}))
}

/// Llama a la API de ajustes del dock; devuelve el JSON que contesta.
fn bus_dock(metodo: &str, arg: Option<&str>) -> Option<Value> {
    let mut a = vec!["--user", "--json=short", "--timeout=5", "call", "org.tessel.Dock", "/org/tessel/Dock/Settings", "org.tessel.Dock.Settings", metodo];
    if let Some(x) = arg {
        a.extend(["s", x]);
    }
    let out: Value = serde_json::from_str(&output(Path::new("busctl"), &a)?).ok()?;
    serde_json::from_str(out["data"][0].as_str()?).ok()
}

/// Cambia el dock en vivo por D-Bus: lo guarda él mismo y repinta sin reiniciarse.
fn dock_en_vivo(objetivo: &Map<String, Value>) -> bool {
    let Some(leido) = bus_dock("Read", None) else { return false };
    let Some(actual) = leido["config"].as_object() else { return false };
    // Las apps fijadas no se pueden cambiar por D-Bus: si son otras, hay que ir por el archivo.
    if objetivo.get("pins").is_some_and(|p| Some(p) != actual.get("pins")) {
        return false;
    }
    match peticion_dock(actual, objetivo) {
        None => true,
        Some(p) => bus_dock("Apply", Some(&p.to_string())).is_some(),
    }
}

/// Pone en el dock `objetivo`: por D-Bus si responde; si no, escribe su config.json (con `por_archivo`) y lo reinicia.
fn aplicar_dock(objetivo: &Map<String, Value>, por_archivo: impl FnOnce(&str) -> Result<String>) -> Result<()> {
    if dock_en_vivo(objetivo) {
        return Ok(());
    }
    eprintln!("El dock no se pudo cambiar en vivo (D-Bus o apps fijadas): se escribe su configuración y se reinicia.");
    let nuevo = por_archivo(&read(&dock()))?;
    escribir(&dock(), &nuevo)?;
    if !run("systemctl", &["--user", "restart", "tessel-dock.service"]) {
        eprintln!("No se pudo reiniciar el dock: systemctl --user restart tessel-dock.service");
    }
    Ok(())
}

// ---------------------------------------------------------------- aplicar

fn gsettings_set(k: &str, v: &str) {
    if !run("gsettings", &["set", GS, k, v]) {
        eprintln!("gsettings no aceptó {k}={v}");
    }
}

/// Una sola vez: lo que tenía Tessel antes, para poder volver.
fn guardar_original() -> Result<()> {
    let o = original();
    if o.join("listo").exists() {
        return Ok(());
    }
    fs::create_dir_all(&o)?;
    for f in RESPALDO {
        let src = config().join(f);
        if src.exists() {
            fs::create_dir_all(o.join(f).parent().unwrap())?;
            fs::copy(&src, o.join(f)).with_context(|| format!("respaldar {}", src.display()))?;
        }
    }
    let mut g = Map::new();
    for k in GSETTINGS {
        let v = output(Path::new("gsettings"), &["get", GS, k]).unwrap_or_default();
        g.insert(k.to_string(), v.trim().into());
    }
    write(&o.join("gsettings.json"), &Value::Object(g).to_string())?;
    save_wallpapers(&o)?;
    write(&o.join("listo"), "1")
}

/// Aspecto de `tessel-original` (todo menos el dock).
fn reponer_original() -> Result<()> {
    let o = original();
    for g in ["gtk-3.0", "gtk-4.0"] {
        let (src, dst) = (o.join(g).join("colors.css"), config().join(g).join("colors.css"));
        if src.exists() {
            escribir(&dst, &read(&src))?;
        } else if read(&dst).starts_with(CABECERA_CSS) {
            fs::remove_file(&dst)?; // no había: era nuestro
        }
    }
    let g: Map<String, Value> = serde_json::from_str(&read(&o.join("gsettings.json"))).unwrap_or_default();
    for (k, v) in &g {
        let v = v.as_str().unwrap_or("").trim_matches('\'').replace("uint32 ", "");
        if !v.is_empty() {
            gsettings_set(k, &v);
        }
    }
    let rc_orig = o.join("tessel-wc/rc.xml");
    if rc_orig.exists() {
        let respaldo = read(&rc_orig);
        editar_rc(|t| reponer_tema(t, &respaldo))?;
    }
    Ok(())
}

/// Dock de `tessel-original`: solo las claves que tocan los perfiles; las apps fijadas después se quedan.
fn reponer_dock_original() -> Result<()> {
    let respaldo = read(&original().join("tessel/dock/config.json"));
    if respaldo.trim().is_empty() {
        return Ok(());
    }
    let orig = objeto(&respaldo, "el respaldo del dock")?;
    let claves = claves_dock();
    // Por D-Bus no se puede quitar una clave: las que no estaban se quedan como estén.
    let objetivo: Map<String, Value> = claves.iter().filter_map(|k| Some((k.clone(), orig.get(k)?.clone()))).collect();
    aplicar_dock(&objetivo, |vivo| if vivo.trim().is_empty() { Ok(respaldo.clone()) } else { reponer_dock(vivo, &respaldo, &claves) })
}

/// Aspecto de un perfil convertido (todo menos el dock).
fn poner_perfil(p: &str) -> Result<()> {
    let t = profile(p).join("tessel");
    let a: Value = serde_json::from_str(&read(&t.join("apariencia.json"))).context("apariencia.json no válido")?;
    let css = fs::read_to_string(t.join("gtk/colors.css")).context("falta gtk/colors.css")?;
    for g in ["gtk-3.0", "gtk-4.0"] {
        escribir(&config().join(g).join("colors.css"), &css)?;
    }
    let s = |k: &str| a[k].as_str().unwrap_or("").to_string();
    let esquema = if a["oscuro"].as_bool().unwrap_or(true) { "prefer-dark" } else { "prefer-light" };
    gsettings_set("color-scheme", esquema);
    for (k, v) in [("icon-theme", s("iconos")), ("cursor-theme", s("cursor"))] {
        if !v.is_empty() {
            gsettings_set(k, &v);
        }
    }
    if let Some(n) = a["cursor_tam"].as_u64() {
        gsettings_set("cursor-size", &n.to_string());
    }
    let (nombre, letra) = (s("ventanas"), s("letra"));
    let radio = a["radio"].as_u64().map(|r| r as u32);
    let no_vacio = |x: &String| !x.is_empty();
    editar_rc(|t| editar_tema(t, Some(&nombre).filter(|x| no_vacio(x)).map(String::as_str), radio, Some(&letra).filter(|x| no_vacio(x)).map(String::as_str)))
}

fn poner_dock_perfil(p: &str) -> Result<()> {
    let cambios = objeto(&read(&profile(p).join("tessel/dock.json")), "dock.json")?;
    aplicar_dock(&cambios, |vivo| mezclar_dock(vivo, &cambios))
}

/// Fondos de Waywallen del perfil: por clave de monitor y, si no coincide (las de KDE no valen aquí), por orden.
fn poner_fondos(p: &str) {
    let quiero: Vec<(String, String)> = read(&profile(p).join("fondos"))
        .lines()
        .filter_map(|l| l.split_once(' '))
        .map(|(a, b)| (a.to_string(), b.trim().to_string()))
        .collect();
    if quiero.is_empty() {
        return;
    }
    for (i, (id, clave, ahora)) in displays().iter().enumerate() {
        let w = quiero.iter().find(|(k, _)| k == clave).unwrap_or(&quiero[i % quiero.len()]).1.as_str();
        if !w.is_empty() && w != ahora {
            output(&home().join(".local/bin/wwrs"), &["apply", w, "-d", &id.to_string()]);
        }
    }
}

// Partes que siguen en Python; van dentro del binario y se ejecutan con python3.
/// Colores del perfil para las apps Qt / KDE.
const QT: &str = include_str!("../../../tessel/qt.py");
/// Pantalla de bloqueo, avisos y OSD.
const BLOQUEO: &str = include_str!("../../../tessel/bloqueo.py");
/// Apps fijadas y orden de la barra (lo añade a dock.json desde los paneles de KDE).
const DISPOSICION: &str = include_str!("../../../tessel/disposicion.py");

fn python(guion: &str, p: &str, que: &str) {
    if !run("python3", &["-c", guion, p]) {
        eprintln!("No se pudo poner {que} de «{p}».");
    }
}

/// Widgets, menú y tablero siguen solos a actual-tessel (y cada uno es de una sola instancia):
/// aquí solo se aseguran de estar en marcha, fuera del grupo de este proceso.
const RESIDENTES: &[&[&str]] = &[&["anfitrion-widgets"], &["menu-escritorio", "--residente"], &["tablero-escritorio"]];

fn arrancar_residentes() {
    for orden in RESIDENTES {
        let bin = home().join(".local/bin").join(orden[0]);
        if !bin.exists() {
            continue;
        }
        let bin = bin.to_string_lossy();
        let args = [&["--user", "--collect", "--quiet", "-p", "ExitType=cgroup", "--", &bin], &orden[1..]].concat();
        if !run("systemd-run", &args) {
            eprintln!("No se pudo arrancar {}.", orden[0]);
        }
    }
}

pub fn actual() -> String {
    match read(&root().join("actual-tessel")).trim() {
        "" => ORIGINAL.into(),
        s => s.into(),
    }
}

/// Perfiles que se pueden poner en Tessel.
pub fn lista() -> Vec<String> {
    let mut v = list();
    if original().join("listo").exists() && !v.iter().any(|p| p == ORIGINAL) {
        v.push(ORIGINAL.into());
        v.sort();
    }
    v
}

/// Pone el perfil `p` en Tessel (convirtiéndolo si hace falta). Se llama con el bloqueo tomado.
pub fn usar(p: &str) -> Result<()> {
    check_name(p)?;
    if p != ORIGINAL && !profile(p).join("archivos").is_dir() {
        bail!("no existe el perfil «{p}»");
    }
    let t = Instant::now();
    let cur = actual();
    guardar_original()?;
    if p != ORIGINAL && !convertido(p) {
        convertir(p)?;
    }
    let res = if p == ORIGINAL { reponer_original() } else { poner_perfil(p) };
    if res.is_ok() {
        python(QT, p, "los colores de las apps Qt/KDE");
        python(BLOQUEO, p, "el bloqueo, los avisos y el OSD");
    }
    // También si falló: lo que ya se escribió debe verse igual que está en disco.
    if !run("tessel-wc", &["-r"]) {
        eprintln!("tessel-wc no recargó la configuración.");
    }
    res.with_context(|| format!("no se pudo poner «{p}» en Tessel"))?;
    let dock = if p == ORIGINAL { reponer_dock_original() } else { poner_dock_perfil(p) };
    if let Err(e) = dock {
        eprintln!("El dock se quedó como estaba: {e:#}");
    }
    poner_fondos(p);
    write(&root().join("actual-tessel"), &format!("{p}\n"))?;
    if cur != p {
        write(&root().join("anterior-tessel"), &cur)?;
    }
    arrancar_residentes();
    println!("Escritorio «{p}» listo en Tessel en {:.1} s.", t.elapsed().as_secs_f32());
    Ok(())
}

/// El perfil al que vuelve `alternar`.
pub fn anterior() -> Option<String> {
    let c = actual();
    let prev = read(&root().join("anterior-tessel")).trim().to_string();
    let todos = lista();
    [prev, ORIGINAL.into()].into_iter().chain(todos.clone()).find(|p| *p != c && todos.contains(p))
}

#[cfg(test)]
mod tests {
    use super::*;

    const RC: &str = r#"<?xml version="1.0"?>
<labwc_config>
  <keyboard>
    <!-- Tessel keybindings begin: generated by tessel-configure-session.
         Keys changed in Global Settings are kept on reinstall. -->
    <keybind key="W-l"><action name="Execute" command="/usr/bin/tessel-shell-lock"/></keybind>
    <!-- Tessel keybindings end -->
    <!-- <theme><name>comentado</name></theme> -->
  </keyboard>
  <theme>
    <name>Viejo</name>
    <cornerRadius>8</cornerRadius>
    <font place="ActiveWindow">
      <name>Noto Sans</name>
      <size>10</size>
    </font>
    <font place="InactiveWindow"><name>Noto Sans</name></font>
    <font place="MenuItem"><name>Noto Sans</name></font>
  </theme>

  <!-- tessel-displays adaptive sync begin -->
  <adaptiveSyncOutputs><output name="DP-1" mode="no" /></adaptiveSyncOutputs>
  <!-- tessel-displays adaptive sync end -->
</labwc_config>
"#;

    fn mapa(v: Value) -> Map<String, Value> {
        v.as_object().unwrap().clone()
    }

    fn tema_de(t: &str) -> &str {
        let (a, b) = rango_tema(t).unwrap();
        &t[a..b]
    }

    #[test]
    fn tema_de_ventanas() {
        let n = editar_tema(RC, Some("Escritorio-persona5"), Some(0), Some("Anton")).unwrap();
        let t = tema_de(&n);
        assert!(t.starts_with("\n    <name>Escritorio-persona5</name>\n    <cornerRadius>0</cornerRadius>"), "{t}");
        assert!(!t.contains("Viejo"));
        assert_eq!(t.matches("<name>Anton</name>").count(), 2);
        assert!(t.contains(r#"<font place="MenuItem"><name>Noto Sans</name>"#));
        // Lo de fuera de <theme>, igual (también el comentario que imita un <theme>).
        let (a, b) = rango_tema(RC).unwrap();
        let (x, y) = rango_tema(&n).unwrap();
        assert_eq!(&RC[..a], &n[..x]);
        assert_eq!(&RC[b..], &n[y..]);
        // Aplicarlo dos veces da lo mismo.
        assert_eq!(editar_tema(&n, Some("Escritorio-persona5"), Some(0), Some("Anton")).unwrap(), n);
    }

    #[test]
    fn tema_ida_y_vuelta() {
        let n = editar_tema(RC, Some("Escritorio-naruto"), Some(6), Some("Reggae One")).unwrap();
        assert_eq!(reponer_tema(&n, RC).unwrap(), RC);
    }

    #[test]
    fn tema_sin_theme() {
        let rc = "<labwc_config>\n  <!-- tessel x begin -->\n  <a/>\n  <!-- tessel x end -->\n</labwc_config>\n";
        let n = editar_tema(rc, Some("Escritorio-p"), Some(3), None).unwrap();
        assert!(n.contains("<theme>\n    <name>Escritorio-p</name>\n  </theme>\n</labwc_config>"), "{n}");
        assert!(n.contains("<!-- tessel x begin -->\n  <a/>\n  <!-- tessel x end -->"));
    }

    #[test]
    fn bloques_de_tessel_intocables() {
        assert_eq!(bloques(RC).unwrap().len(), 2);
        let dentro = "<labwc_config>\n<!-- tessel tema begin -->\n<theme><name>X</name></theme>\n<!-- tessel tema end -->\n</labwc_config>";
        assert!(editar_tema(dentro, Some("Y"), None, None).is_err());
        let sin_fin = "<labwc_config>\n<!-- tessel algo begin -->\n<theme></theme>\n</labwc_config>";
        assert!(editar_tema(sin_fin, Some("Y"), None, None).is_err());
    }

    const KDEGLOBALS: &str = "[Colors:Window]\nBackgroundNormal=20,20,20\nForegroundNormal=240, 240, 240\nDecorationFocus=230,0,18\n\n\
        [Colors:Selection]\nBackgroundNormal=20,20,20\nForegroundNormal=255,255,255\n\n[WM]\nactiveBackground=200,0,0\n\n[Icons]\nTheme=Papirus\n";

    #[test]
    fn colores_de_kde() {
        let c = Colores::de_kdeglobals(&Ini::parse(KDEGLOBALS));
        assert_eq!(c.fondo, "#141414");
        assert_eq!(c.texto, "#f0f0f0");
        assert_eq!(c.acento, "#e60012", "acento igual al fondo: se usa DecorationFocus");
        assert_eq!(c.wm_bg, "#c80000");
        assert_eq!(c.vista, "#181818", "sin valor: el de por defecto");
        assert_eq!(c.wm_inactivo, "#6e0a0a", "inactiva gris con activa de color: sigue al tema");
        // Acento casi invisible sobre el fondo: se aclara hasta contraste 3.
        let poco = Colores::de_kdeglobals(&Ini::parse("[Colors:Window]\nBackgroundNormal=20,20,20\n[Colors:Selection]\nBackgroundNormal=40,40,60\n"));
        assert!(contraste(&poco.acento, &poco.fondo) >= 3.0, "{}", poco.acento);
        assert!(contraste(&poco.sobre, &poco.acento) >= 4.5 || ["#ffffff", "#101010"].contains(&poco.sobre.as_str()));
        assert!(luz(&c.fondo) < 0.5);
        assert_eq!(hexa("1,2", "#000000"), "#000000");
        assert_eq!(hexa("300,0,0", "#000000"), "#000000");
        assert_eq!(mezcla("#000000", "#ffffff", 0.5), "#808080", "127.5 redondea al par, como Python");
        let css = gtk_css(&c);
        assert!(css.starts_with(CABECERA_CSS));
        assert!(css.contains("@define-color accent_color #e60012;\n"));
        assert!(themerc("x", &c).contains("window.active.title.bg.color: #c80000\n"));
    }

    #[test]
    fn dock_de_un_perfil() {
        let c = Colores::de_kdeglobals(&Ini::parse(KDEGLOBALS));
        let d = dock_de("naruto", &c, &estilo("naruto"));
        assert_eq!(d["edge"], "top");
        assert_eq!(d["background_color"], c.fondo.as_str());
        assert_eq!(d["colored_window_buttons"], true);
        let d = dock_de("otro", &c, &estilo("otro"));
        assert_eq!(d["background_color"], "#c80000");
        assert_eq!(d["colored_window_buttons"], false);
    }

    #[test]
    fn mezcla_del_dock() {
        let base = "{\"version\": 1, \"pins\": [\"a.desktop\"], \"edge\": \"left\", \"zeta\": 0}";
        let n = mezclar_dock(base, &mapa(json!({"edge": "top", "accent_color": "#ff0000"}))).unwrap();
        let v: Value = serde_json::from_str(&n).unwrap();
        assert_eq!(v["pins"], json!(["a.desktop"]));
        assert_eq!(v["edge"], "top");
        assert_eq!(v["accent_color"], "#ff0000");
        let claves: Vec<&String> = v.as_object().unwrap().keys().collect();
        assert_eq!(claves, ["version", "pins", "edge", "zeta", "accent_color"], "se conserva el orden");
        assert!(mezclar_dock("[1]", &Map::new()).is_err());
        assert!(mezclar_dock("{roto", &Map::new()).is_err());
        // Volver al original: solo las claves de los perfiles; las apps fijadas después se quedan.
        let vivo = n.replace("a.desktop", "b.desktop");
        let r: Value = serde_json::from_str(&reponer_dock(&vivo, base, &["edge".into(), "accent_color".into()]).unwrap()).unwrap();
        assert_eq!(r, json!({"version": 1, "pins": ["b.desktop"], "edge": "left", "zeta": 0}));
    }

    #[test]
    fn peticion_al_dock() {
        let actual = mapa(json!({"pins": ["a.desktop"], "edge": "left", "transparency": 8, "accent_color": "#000000"}));
        let objetivo = mapa(json!({"pins": [], "edge": "top", "transparency": 8, "bar_islands": false}));
        let p = peticion_dock(&actual, &objetivo).unwrap();
        assert_eq!(p, json!({"changes": {"edge": "top", "bar_islands": false}, "expected": {"edge": "left", "bar_islands": null}}));
        assert_eq!(peticion_dock(&actual, &mapa(json!({"edge": "left"}))), None);
    }
}
