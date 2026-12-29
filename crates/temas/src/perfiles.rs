//! Crea los perfiles de cada escritorio: «persona5» sale de «original», y los demás de «persona5».

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{bail, Context as _, Result};
use regex::Regex;
use serde_json::Value;

use crate::comun::{casa, compartido, escribir};
use crate::marvel::{self, Heroe};
use crate::paneles::*;

const APPLETS: &str = "plasma-org.kde.plasma.desktop-appletsrc";
/// Widgets del sistema que los escritorios derivados conservan en la barra.
const CONSERVAR: [&str; 8] = [
    "org.kde.kdeconnect", "KdeControlStation", "org.kde.plasma.volume", "org.kde.plasma.battery", "org.kde.plasma.notifications",
    "org.kde.plasma.devicenotifier", "org.kde.plasma.shutdownorswitch", "org.kde.plasma.lock_logout",
];
/// El botón de apagar: `shutdownorswitch` ya no viene en Plasma 6.8 y deja un icono roto; `lock_logout` sí.
const APAGAR_VIEJO: &str = "org.kde.plasma.shutdownorswitch";
const APAGAR: &str = "org.kde.plasma.lock_logout";

pub fn raiz() -> Result<PathBuf> {
    Ok(compartido()?.join("escritorios"))
}

pub fn en_uso() -> Result<String> {
    let p = raiz()?.join("actual");
    Ok(fs::read_to_string(&p).with_context(|| format!("no pude leer {}", p.display()))?.trim().to_string())
}

/// Perfil que se está haciendo.
struct Perfil {
    dir: PathBuf,
}

impl Perfil {
    /// Copia `de` en `nombre` (lo rehace si existía) y quita `sobra`.
    fn copiar(de: &str, nombre: &str, sobra: &[&str]) -> Result<Self> {
        let (o, dir) = (raiz()?.join(de), raiz()?.join(nombre));
        if !o.join("archivos").is_dir() {
            bail!("no existe el perfil «{de}», del que sale «{nombre}»");
        }
        if dir.exists() {
            fs::remove_dir_all(&dir)?;
        }
        copiar_carpeta(&o, &dir)?;
        for x in sobra.iter().map(|x| dir.join(x)) {
            if x.is_dir() {
                fs::remove_dir_all(&x)?;
            } else if x.exists() {
                fs::remove_file(&x)?;
            }
        }
        Ok(Perfil { dir })
    }

    fn leer(&self, f: &str) -> Result<Ini> {
        let p = self.dir.join("archivos").join(f);
        if !p.exists() {
            return Ok(Ini::leer(""));
        }
        Ok(Ini::leer(&fs::read_to_string(&p).with_context(|| format!("no pude leer {}", p.display()))?))
    }

    fn guardar(&self, f: &str, s: &Ini) -> Result<()> {
        escribir(self.dir.join("archivos").join(f), s.texto())
    }

    fn cambiar(&self, lista: &[(&str, &str, &str, &str)]) -> Result<()> {
        for (f, h, k, v) in lista {
            let mut s = self.leer(f)?;
            s.poner(h, k, v);
            self.guardar(f, &s)?;
        }
        Ok(())
    }

    /// Colores, iconos, cursor, ventanas, bloqueo y consola del tema `t`.
    fn tema(&self, t: &Tema) -> Result<()> {
        let mut k = self.leer("kdeglobals")?;
        let esquema = compartido()?.join(format!("color-schemes/{}.colors", t.id));
        k.colores(&Ini::leer(&fs::read_to_string(&esquema).with_context(|| format!("falta {}: genera antes el tema", esquema.display()))?))?;
        if t.id == "Persona5" {
            k.seccion("[General]").retain(|l| !l.starts_with("ColorSchemeHash") && !l.starts_with("AccentColor"));
        }
        for (h, a, v) in [
            ("[General]", "ColorScheme", t.id), ("[Icons]", "Theme", t.iconos), ("[KDE]", "LookAndFeelPackage", t.id),
            ("[KDE]", "contrast", t.contraste), ("[WM]", "activeFont", t.letra),
        ] {
            k.poner(h, a, v);
        }
        self.guardar("kdeglobals", &k)?;
        let imagen = format!("file://{}/Pictures/Wallpapers/{}.png", casa()?.display(), t.bloqueo);
        self.cambiar(&[
            ("plasmarc", "[Theme]", "name", t.id),
            ("kwinrc", "[org.kde.kdecoration2]", "library", "org.kde.kwin.aurorae.v2"),
            ("kwinrc", "[org.kde.kdecoration2]", "theme", &format!("__aurorae__svg__{}", t.id)),
            ("kcminputrc", "[Mouse]", "cursorTheme", &format!("{}-cursors", t.id)),
        ])?;
        if t.id == "Persona5" {
            self.cambiar(&[("kcminputrc", "[Mouse]", "cursorSize", "48")])?;
        }
        if t.id.starts_with("Persona") || t.id.starts_with(marvel::PREFIJO) {
            self.cambiar(&[("ksplashrc", "[KSplash]", "Engine", "KSplashQML")])?;
        }
        self.cambiar(&[("ksplashrc", "[KSplash]", "Theme", t.id)])?;
        if t.id == "Persona5" {
            self.cambiar(&[("kscreenlockerrc", "[Greeter]", "WallpaperPlugin", "org.kde.image")])?;
        }
        self.cambiar(&[
            ("kscreenlockerrc", "[Greeter][Wallpaper][org.kde.image][General]", "Image", &imagen),
            ("konsolerc", "[Desktop Entry]", "DefaultProfile", &format!("{}.profile", t.id)),
        ])
    }

    /// Un fondo por monitor; si hay más monitores que fondos, se repiten.
    fn fondos(&self, busca: [&str; 2], nombres: &[&str], solo_video: bool) -> Result<()> {
        let ids: HashMap<String, String> = wwrs(&["list", "--json", busca[0], busca[1]])?
            .iter()
            .filter(|x| !solo_video || x["type"] == "video")
            .map(|x| (valor(&x["name"]), valor(&x["id"])))
            .collect();
        let mut t = String::new();
        for (i, d) in wwrs(&["displays", "--json"])?.iter().enumerate() {
            let n = nombres[i % nombres.len()];
            let id = ids.get(n).with_context(|| format!("Waywallen no tiene el fondo «{n}»"))?;
            t += &format!("{} {id}\n", valor(&d["key"]));
        }
        escribir(self.dir.join("fondos"), t)
    }
}

struct Tema<'a> {
    id: &'a str,
    iconos: &'a str,
    contraste: &'a str,
    letra: &'a str,
    /// Imagen de la pantalla de bloqueo.
    bloqueo: &'a str,
}

fn copiar_carpeta(de: &Path, a: &Path) -> Result<()> {
    fs::create_dir_all(a)?;
    for e in fs::read_dir(de)? {
        let e = e?;
        let destino = a.join(e.file_name());
        if e.path().is_dir() {
            copiar_carpeta(&e.path(), &destino)?;
        } else {
            fs::copy(e.path(), destino)?;
        }
    }
    Ok(())
}

/// Pregunta a Waywallen (por `wwrs`) y devuelve la lista que conteste.
fn wwrs(a: &[&str]) -> Result<Vec<Value>> {
    let o = Command::new(casa()?.join(".local/bin/wwrs")).args(a).output().context("no pude ejecutar ~/.local/bin/wwrs")?;
    if !o.status.success() {
        bail!("wwrs {} falló: {}", a.join(" "), String::from_utf8_lossy(&o.stderr).trim());
    }
    serde_json::from_slice(&o.stdout).context("wwrs no contestó una lista JSON")
}

fn valor(v: &Value) -> String {
    v.as_str().map_or_else(|| v.to_string(), String::from)
}

fn existe(nombre: &str, forzar: bool) -> Result<bool> {
    Ok(!forzar && raiz()?.join(nombre).exists())
}

fn no_en_uso(nombre: &str) -> Result<()> {
    if en_uso()? == nombre {
        bail!("Sal primero del escritorio {nombre}.");
    }
    Ok(())
}

pub fn crear(tema: &str, forzar: bool) -> Result<()> {
    match tema {
        "persona5" => persona5(forzar),
        "persona3" => persona3(forzar),
        "naruto" => naruto(forzar),
        "caelestia" => caelestia(forzar),
        "marvel" => crear_marvel(forzar),
        _ => bail!("no conozco el tema «{tema}»"),
    }
}

// ---------------------------------------------------------------- Persona 5

fn persona5(forzar: bool) -> Result<()> {
    if existe("persona5", forzar)? {
        bail!("El perfil persona5 ya existe (usa --forzar para rehacerlo).");
    }
    let p = Perfil::copiar("original", "persona5", &[])?;
    let mut s = p.leer(APPLETS)?;
    let todos = s.applets();
    // ---- paneles y widgets
    let mut menus = vec![];
    for a in &todos {
        let h = applet(&a.cont, &a.id);
        match a.plugin.as_str() {
            "org.kde.plasma.kickoff" => {
                s.poner(&h, "plugin", "p5.menu");
                menus.push(a);
            }
            "com.github.prayag2.modernclock" => s.poner(&h, "plugin", "p5.calendario"),
            "org.kde.plasma.digitalclock" => {
                for (k, v) in [("autoFontAndSize", "false"), ("fontFamily", "Bebas Neue"), ("fontSize", "14"), ("boldText", "false")] {
                    s.poner(&format!("{h}[Configuration][Appearance]"), k, v);
                }
            }
            _ => {}
        }
    }
    let coloreador: Vec<&Applet> = todos.iter().filter(|a| a.plugin == "luisbocanegra.panel.colorizer").collect();
    for a in &coloreador {
        s.0.retain(|(h, _)| !h.starts_with(&applet(&a.cont, &a.id)));
    }
    let mut n = Regex::new(r"\[(?:Applets|Containments)\]\[(\d+)\]")?
        .captures_iter(&p.leer(APPLETS)?.texto())
        .filter_map(|m| m[1].parse::<u64>().ok())
        .max()
        .unwrap_or(0);
    for m in &menus {
        n += 1;
        s.0.push((applet(&m.cont, &n.to_string()), vec!["immutability=1".into(), "plugin=p5.waywallen".into()]));
        let h = cont(&m.cont) + "[General]";
        let orden = s.dar(&h, "AppletOrder").context("un panel no dice el orden de sus widgets (AppletOrder)")?;
        let mut ids: Vec<String> = orden.split(';').filter(|x| !coloreador.iter().any(|a| a.cont == m.cont && a.id == *x)).map(String::from).collect();
        let i = ids.iter().position(|x| *x == m.id).context("el menú no está en el orden de su panel")?;
        ids.insert(i + 1, n.to_string());
        s.ordenar(&m.cont, &ids);
    }
    let ultimo = |que: &str, plugin: &str| todos.iter().rfind(|a| a.plugin == plugin).with_context(|| format!("el perfil original no tiene {que}"));
    let cal = ultimo("el reloj modernclock", "com.github.prayag2.modernclock")?;
    let clima = ultimo("el widget del clima", "Small.Weather.Plasma6")?;
    for l in s.seccion(&cont(&cal.cont)).iter_mut().filter(|l| l.starts_with("ItemGeometries")) {
        for (id, geo) in [(&cal.id, "16,64,560,288,0"), (&clima.id, "80,368,192,64,0")] {
            *l = Regex::new(&format!("Applet-{id}:[^;]*"))?.replace_all(l, format!("Applet-{id}:{geo}")).into_owned();
        }
    }
    p.guardar(APPLETS, &s)?;
    let mut sh = p.leer("plasmashellrc")?;
    for m in &menus {
        sh.poner(&format!("[PlasmaViews][Panel {}][Defaults]", m.cont), "thickness", "38");
    }
    p.guardar("plasmashellrc", &sh)?;

    p.tema(&Tema {
        id: "Persona5",
        iconos: "Tela-circle-black-light",
        contraste: "6",
        letra: "Bebas Neue,13,-1,5,400,0,0,0,0,0,0,0,0,0,0,1",
        bloqueo: "persona5-phantom-city",
    })?;
    // animado en el primer monitor, estático en el segundo
    p.fondos(["-s", "persona5"], &["persona5-animado", "persona5-take-your-heart"], false)?;
    println!("perfil persona5 creado");
    Ok(())
}

// ---------------------------------------------------------------- Persona 3

fn persona3(forzar: bool) -> Result<()> {
    if existe("persona3", forzar)? {
        bail!("El perfil persona3 ya existe (usa --forzar para rehacerlo).");
    }
    no_en_uso("persona3")?;
    let p = Perfil::copiar("persona5", "persona3", &["deshacer", "vista.png", "perfil.json", "fondos"])?;
    // cada p5.* pasa a su gemelo p3.*
    let mut s = p.leer(APPLETS)?;
    for a in s.applets() {
        if let Some(x) = a.plugin.strip_prefix("p5.") {
            s.poner(&applet(&a.cont, &a.id), "plugin", &format!("p3.{x}"));
        }
    }
    p.guardar(APPLETS, &s)?;
    p.tema(&Tema {
        id: "Persona3",
        iconos: "Tela-circle-black-dark",
        contraste: "6",
        letra: "Barlow Condensed,13,-1,5,700,1,0,0,0,0,0,0,0,0,0,1",
        bloqueo: "persona3-hora-oscura",
    })?;
    escribir(p.dir.join("perfil.json"), r##"{"titulo": "Persona 3", "descripcion": "Memento mori", "acento": "#1e9bff", "imagen": "persona3-luna.png"}"##)?;
    // animado en el primer monitor, la luna en el segundo
    p.fondos(["-s", "persona3"], &["persona3-animado", "persona3-luna"], false)?;
    println!("perfil persona3 creado");
    Ok(())
}

// ---------------------------------------------------------------- piezas de Naruto y Caelestia

/// Números de los widgets de una barra, por nombre (sin prefijo), para ordenarla después.
#[derive(Default)]
struct Barra {
    propios: HashMap<String, String>,
    huecos: Vec<String>,
    extra: Vec<String>,
}

impl Barra {
    fn id(&self, n: &str) -> Result<String> {
        self.propios.get(n).cloned().with_context(|| format!("la barra de persona5 no tiene el widget «{n}»"))
    }
}

fn es_lanzador_de(s: &Ini, a: &Applet, programas: &[&str]) -> bool {
    let url = s.dar(&(applet(&a.cont, &a.id) + "[Configuration]"), "url").unwrap_or_default();
    a.plugin == "org.kde.plasma.icon" && programas.iter().any(|p| url.contains(p))
}

/// Contenedores que tienen ese widget, sin repetir.
fn contenedores(s: &Ini, plugin: &str) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    for a in s.applets() {
        if a.plugin == plugin && !v.contains(&a.cont) {
            v.push(a.cont);
        }
    }
    v
}

/// Sustituye la colocación de los widgets del escritorio.
fn colocar(s: &mut Ini, c: &str, geo: &str) {
    s.seccion(&cont(c)).retain(|l| !l.starts_with("ItemGeometries"));
    for k in ["ItemGeometries-1920x1080", "ItemGeometriesHorizontal"] {
        s.poner(&cont(c), k, geo);
    }
}

// ---------------------------------------------------------------- Naruto

fn naruto(forzar: bool) -> Result<()> {
    if existe("naruto", forzar)? {
        bail!("El perfil naruto ya existe (usa --forzar para rehacerlo).");
    }
    no_en_uso("naruto")?;
    let p = Perfil::copiar("persona5", "naruto", &["vista.png", "perfil.json", "fondos"])?;
    let (mut s, mut sh) = (p.leer(APPLETS)?, p.leer("plasmashellrc")?);
    // ---- paneles: barra-pergamino arriba y muelle vertical a la izquierda
    let (barras, muelles) = (contenedores(&s, "p5.menu"), contenedores(&s, "org.kde.plasma.icontasks"));
    for c in &barras {
        s.poner(&cont(c), "location", "3");
        let mut b = Barra::default();
        for a in s.applets().into_iter().filter(|a| a.cont == *c) {
            if let Some(x) = a.plugin.strip_prefix("p5.") {
                s.poner(&applet(c, &a.id), "plugin", &format!("nar.{x}"));
                b.propios.insert(x.into(), a.id);
            } else if a.plugin == "org.kde.plasma.panelspacer" {
                b.huecos.push(a.id);
            } else if CONSERVAR.contains(&a.plugin.as_str()) {
                b.extra.push(a.id);
            } else if es_lanzador_de(&s, &a, &["easyeffects", "systemmonitor", "konsole", "listenmoe"]) {
                b.extra.insert(0, a.id);
            } else {
                s.quitar(c, &a.id);
            }
        }
        let [h0, h1, ..] = &b.huecos[..] else { bail!("la barra de persona5 necesita dos separadores") };
        let mut orden = vec![b.id("menu")?, b.id("juegos")?, b.id("launchers")?, b.id("waywallen")?, h0.clone(), b.id("reloj")?, h1.clone()];
        orden.append(&mut b.extra);
        s.ordenar(c, &orden);
        let v = format!("[PlasmaViews][Panel {c}]");
        sh.poner(&v, "floating", "1");
        sh.poner(&(v + "[Defaults]"), "thickness", "44");
    }
    for c in &muelles {
        // en el monitor principal va abajo: un panel en el borde entre dos monitores no se puede ocultar
        let abajo = s.dar(&cont(c), "lastScreen") == Some("0");
        s.poner(&cont(c), "location", if abajo { "4" } else { "5" });
        s.poner(&cont(c), "formfactor", if abajo { "2" } else { "3" });
        let v = format!("[PlasmaViews][Panel {c}]");
        for (k, x) in [("panelVisibility", "1"), ("floating", "1"), ("alignment", "132"), ("panelLengthMode", "1")] {
            sh.poner(&v, k, x);
        }
        sh.poner(&(v + "[Defaults]"), "thickness", "52");
    }
    p.guardar("plasmashellrc", &sh)?;
    // ---- escritorio principal
    let todos = s.applets();
    let cal = buscar(&todos, "el calendario p5.calendario", |a| a.plugin == "p5.calendario")?;
    let d = cal.cont.clone();
    s.poner(&applet(&d, &cal.id), "plugin", "nar.kakejiku");
    let mut geo = format!("Applet-{}:1680,80,208,464,0;", cal.id);
    for a in todos.iter().filter(|a| a.cont == d) {
        if a.plugin.contains("catwalk") {
            s.quitar(&d, &a.id); // su sitio lo ocupa el Sharingan
        }
        if a.plugin.contains("Weather") {
            geo += &format!("Applet-{}:1520,560,256,64,0;", a.id);
        }
    }
    for (plugin, g) in [("nar.chakra", "96,80,400,192,0"), ("nar.misiones", "96,288,400,448,0")] {
        let n = s.crear(&d, plugin);
        geo += &format!("Applet-{n}:{g};");
    }
    colocar(&mut s, &d, &geo);
    p.guardar(APPLETS, &s)?;
    p.tema(&Tema {
        id: "Naruto",
        iconos: "Tela-circle-black-light",
        contraste: "6",
        letra: "Reggae One,11,-1,5,400,0,0,0,0,0,0,0,0,0,0,1",
        bloqueo: "naruto-konoha",
    })?;
    escribir(p.dir.join("perfil.json"), r##"{"titulo": "Naruto", "descripcion": "La voluntad de fuego", "acento": "#ff7a00"}"##)?;
    p.fondos(["-s", "naruto"], &["naruto-luna", "naruto-konoha"], false)?;
    println!("perfil naruto creado");
    Ok(())
}

// ---------------------------------------------------------------- Caelestia

fn caelestia(forzar: bool) -> Result<()> {
    let usado = en_uso()?;
    for (perfil, id, titulo, desc, acento, iconos, fondo) in [
        ("caelestia", "Caelestia", "Caelestia", "Cristal claro", "#4b5bd6", "Tela-circle-black-light", "caelestia-cristal"),
        ("caelestia-oscuro", "Caelestia-Oscuro", "Caelestia oscuro", "Cristal negro", "#b9b4ff", "Tela-circle-black-dark", "caelestia-noche"),
    ] {
        if existe(perfil, forzar)? {
            println!("{perfil} ya existe (usa --forzar para rehacerlo)");
            continue;
        }
        if usado == perfil {
            bail!("Sal primero del escritorio {perfil}.");
        }
        let p = Perfil::copiar("persona5", perfil, &["deshacer", "vista.png", "perfil.json", "fondos", "piezas.json"])?;
        paneles_caelestia(&p, perfil == "caelestia")?;
        p.tema(&Tema { id, iconos, contraste: "4", letra: "Rubik,10,-1,5,500,0,0,0,0,0,0,0,0,0,0,1", bloqueo: fondo })?;
        escribir(
            p.dir.join("perfil.json"),
            format!(r#"{{"titulo": "{titulo}", "descripcion": "{desc}", "acento": "{acento}", "imagen": "{fondo}.png"}}"#),
        )?;
        p.fondos(["--search", "caelestia"], &[fondo], true)?;
        println!("perfil {perfil} creado");
    }
    Ok(())
}

fn paneles_caelestia(p: &Perfil, claro: bool) -> Result<()> {
    let (mut s, mut sh) = (p.leer(APPLETS)?, p.leer("plasmashellrc")?);
    let (barras, muelles) = (contenedores(&s, "p5.menu"), contenedores(&s, "org.kde.plasma.icontasks"));
    for c in &barras {
        // barra vertical a la izquierda, unida al marco de la pantalla
        s.poner(&cont(c), "location", "5");
        s.poner(&cont(c), "formfactor", "3");
        let mut b = Barra::default();
        let mut apagar = vec![];
        for a in s.applets().into_iter().filter(|a| a.cont == *c) {
            if ["p5.sonido", "p5.corredor"].contains(&a.plugin.as_str()) {
                s.quitar(c, &a.id);
            } else if let Some(x) = a.plugin.strip_prefix("p5.") {
                s.poner(&applet(c, &a.id), "plugin", &format!("cae.{x}"));
                b.propios.insert(x.into(), a.id);
            } else if a.plugin == "org.kde.plasma.panelspacer" && b.huecos.is_empty() {
                b.huecos.push(a.id);
            } else if a.plugin == APAGAR_VIEJO || a.plugin == APAGAR {
                if a.plugin == APAGAR_VIEJO {
                    s.poner(&applet(c, &a.id), "plugin", APAGAR);
                }
                apagar.push(a.id);
            } else if CONSERVAR.contains(&a.plugin.as_str()) {
                b.extra.push(a.id);
            } else if es_lanzador_de(&s, &a, &["easyeffects", "systemmonitor", "konsole"]) {
                b.extra.insert(0, a.id);
            } else {
                s.quitar(c, &a.id);
            }
        }
        for w in ["espacios", "tablero"] {
            let n = s.anadir(c, &format!("cae.{w}"), None);
            b.propios.insert(w.into(), n);
        }
        let mut orden = ["menu", "espacios", "tablero", "juegos", "launchers", "waywallen"].into_iter().map(|k| b.id(k)).collect::<Result<Vec<_>>>()?;
        let reloj = b.id("reloj")?;
        orden.append(&mut b.huecos);
        orden.append(&mut b.extra);
        orden.push(reloj);
        orden.append(&mut apagar);
        s.ordenar(c, &orden);
        let v = format!("[PlasmaViews][Panel {c}]");
        for (k, x) in [("panelVisibility", "0"), ("floating", "0"), ("floatingApplets", "0"), ("panelLengthMode", "0"), ("alignment", "132")] {
            sh.poner(&v, k, x);
        }
        sh.poner(&(v + "[Defaults]"), "thickness", "52");
    }
    for c in &muelles {
        // muelle de ventanas, oculto abajo
        s.poner(&cont(c), "location", "4");
        s.poner(&cont(c), "formfactor", "2");
        let v = format!("[PlasmaViews][Panel {c}]");
        for (k, x) in [("panelVisibility", "1"), ("floating", "1"), ("alignment", "132"), ("panelLengthMode", "1")] {
            sh.poner(&v, k, x);
        }
        sh.poner(&(v + "[Defaults]"), "thickness", "54");
    }
    barras_ocultas(&mut s, &mut sh);
    p.guardar("plasmashellrc", &sh)?;
    // ---- escritorio principal
    let todos = s.applets();
    let cal = buscar(&todos, "el calendario p5.calendario", |a| a.plugin == "p5.calendario")?;
    let d = cal.cont.clone();
    let (mut geo, mut clima) = (String::new(), None);
    for a in todos.iter().filter(|a| a.cont == d) {
        if a.plugin.starts_with("p5.") && a.plugin != "p5.calendario" || a.plugin.contains("catwalk") {
            s.quitar(&d, &a.id); // lo cubren el tablero y los de abajo
        } else if a.plugin.contains("Weather") {
            geo += &format!("Applet-{}:1120,64,224,64,0;", a.id);
            clima = Some(&a.id);
        }
    }
    s.poner(&applet(&d, &cal.id), "plugin", "cae.calendario");
    geo += &format!("Applet-{}:1360,48,496,256,0;", cal.id);
    if claro {
        // letra oscura sobre claro
        let clima = clima.context("el perfil de partida no tiene el widget del clima")?;
        s.poner(&(applet(&d, clima) + "[Configuration][General]"), "colorHex", "29,32,51");
    }
    for (plugin, g) in [("cae.hud", "1456,320,416,400,0"), ("cae.musica", "1440,736,432,192,0"), ("cae.corredor", "1264,816,160,112,0")] {
        let n = s.crear(&d, plugin);
        geo += &format!("Applet-{n}:{g};");
    }
    colocar(&mut s, &d, &geo);
    p.guardar(APPLETS, &s)
}

// ---------------------------------------------------------------- Marvel

/// Deja instalado el tema del héroe y quita los que ya no se usan.
fn instalar_heroe(h: &Heroe) -> Result<()> {
    marvel::limpiar(&h.id)?;
    // dura lo que el programa: los temas guardan referencias a sus colores
    crate::persona::generar(crate::persona::Juego::M(Box::leak(Box::new(h.paleta()))))
}

/// Héroe de un perfil guardado.
fn heroe_de(perfil: &str) -> Option<String> {
    let t = fs::read_to_string(raiz().ok()?.join(perfil).join("archivos/plasmarc")).ok()?;
    marvel::de_plasmarc(&t)
}

/// El tema del héroe que tenga el perfil, o el de entrada.
pub fn tema_marvel() -> Result<()> {
    let id = marvel::puesto()?.or_else(|| heroe_de("marvel"));
    let h = id.and_then(|i| marvel::buscar(&i).ok()).map_or_else(|| marvel::buscar(marvel::INICIAL), Ok)?;
    instalar_heroe(&h)
}

impl Perfil {
    /// Viste el perfil con el tema del héroe.
    fn heroe(&self, h: &Heroe, iconos: &str) -> Result<()> {
        self.tema(&Tema {
            id: &h.tema(),
            iconos,
            contraste: "6",
            letra: "Bangers,13,-1,5,400,0,0,0,0,0,0,0,0,0,0,1",
            bloqueo: &format!("Marvel/{}", h.fondo()),
        })?;
        let v = serde_json::json!({"titulo": "Marvel", "descripcion": h.nombre, "acento": h.paleta().color, "imagen": format!("Marvel/{}.png", h.fondo())});
        escribir(self.dir.join("perfil.json"), v.to_string())
    }
}

fn crear_marvel(forzar: bool) -> Result<()> {
    if existe("marvel", forzar)? {
        bail!("El perfil marvel ya existe (usa --forzar para rehacerlo).");
    }
    no_en_uso("marvel")?;
    let h = marvel::buscar(marvel::INICIAL)?;
    let p = Perfil::copiar("persona5", "marvel", &["deshacer", "vista.png", "perfil.json", "fondos", "piezas.json"])?;
    let mut s = p.leer(APPLETS)?;
    for a in s.applets() {
        if let Some(x) = a.plugin.strip_prefix("p5.") {
            s.poner(&applet(&a.cont, &a.id), "plugin", &format!("mar.{x}"));
        }
    }
    // el selector de héroe, junto al menú de cada barra y en grande en el escritorio principal
    for m in s.applets().into_iter().filter(|a| a.plugin == "mar.menu") {
        s.anadir(&m.cont, "mar.heroe", Some(&m.id));
    }
    let d = buscar(&s.applets(), "el calendario p5.calendario", |a| a.plugin == "mar.calendario")?.cont;
    let n = s.crear(&d, "mar.heroe");
    for l in s.seccion(&cont(&d)).iter_mut().filter(|l| l.starts_with("ItemGeometries")) {
        *l += &format!("Applet-{n}:1552,432,352,416,0;");
    }
    p.guardar(APPLETS, &s)?;
    instalar_heroe(&h)?;
    p.heroe(&h, "Tela-circle-black-dark")?;
    poner_fondo(&p, &h, false)?;
    println!("perfil marvel creado");
    Ok(())
}

/// Busca el fondo del héroe en Waywallen; si aún no lo conoce, lo dibuja y le pide que busque otra vez.
fn id_fondo(h: &Heroe) -> Result<String> {
    let nombre = h.fondo();
    let busca = || -> Result<Option<String>> {
        Ok(wwrs(&["list", "--json", "--limit", "5000", "-s", &nombre])?.iter().find(|x| x["name"] == nombre.as_str()).map(|x| valor(&x["id"])))
    };
    let nuevo = crate::fondos::marvel::imagenes(std::slice::from_ref(h), false)? > 0;
    if let Some(id) = busca()?.filter(|_| !nuevo) {
        return Ok(id);
    }
    Command::new(casa()?.join(".local/bin/wwrs")).arg("scan").output()?;
    for _ in 0..40 {
        if let Some(id) = busca()? {
            return Ok(id);
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
    bail!("Waywallen no encontró el fondo «{nombre}»")
}

fn poner_fondo(p: &Perfil, h: &Heroe, en_vivo: bool) -> Result<()> {
    if !casa()?.join(".local/bin/wwrs").exists() {
        // sin Waywallen, el fondo lo pone Plasma
        crate::fondos::marvel::imagenes(std::slice::from_ref(h), false)?;
        if en_vivo {
            Command::new("plasma-apply-wallpaperimage").arg(crate::fondos::marvel::archivo(h)?).output().context("no pude cambiar el fondo")?;
        }
        return Ok(());
    }
    let id = id_fondo(h)?;
    let mut t = String::new();
    for d in wwrs(&["displays", "--json"])? {
        t += &format!("{} {id}\n", valor(&d["key"]));
        if en_vivo {
            Command::new(casa()?.join(".local/bin/wwrs")).args(["apply", &id, "-d", &valor(&d["id"])]).output()?;
        }
    }
    // sin monitores a la vista se queda lo que hubiera
    if t.is_empty() { Ok(()) } else { escribir(p.dir.join("fondos"), t) }
}

pub fn heroe_puesto() -> Result<()> {
    let id = marvel::puesto()?.or_else(|| heroe_de("marvel")).unwrap_or_else(|| marvel::INICIAL.into());
    println!("{}", marvel::buscar(&id)?.json()?);
    Ok(())
}

/// Cambia el héroe del escritorio en uso, si es de Marvel, o del perfil «marvel».
pub fn heroe(id: &str) -> Result<()> {
    let actual = en_uso()?;
    let nombre = if heroe_de(&actual).is_some() { actual.as_str() } else { "marvel" };
    let en_vivo = nombre == actual;
    let antes = heroe_de(nombre).with_context(|| format!("«{nombre}» no es un escritorio de Marvel: créalo con «temas perfil marvel»"))?;
    let h = if id == "azar" {
        let mut v = marvel::todos()?;
        v.retain(|h| h.id != antes);
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.subsec_nanos() as usize / 1000;
        v.swap_remove(t % v.len())
    } else {
        marvel::buscar(id)?
    };
    let escritorio = |a: &[&str]| -> Result<()> {
        let o = Command::new(casa()?.join(".local/bin/escritorio")).args(a).output().context("no pude ejecutar ~/.local/bin/escritorio")?;
        if !o.status.success() {
            bail!("{}", String::from_utf8_lossy(&o.stderr).trim());
        }
        Ok(())
    };
    if en_vivo {
        escritorio(&["guardar", nombre])?; // que no se pierda lo que hayas cambiado a mano
    }
    let p = guardado(nombre)?;
    instalar_heroe(&h)?;
    let iconos = p.leer("kdeglobals")?.dar("[Icons]", "Theme").unwrap_or("Tela-circle-black-dark").to_string();
    p.heroe(&h, &iconos)?;
    if en_vivo {
        escritorio(&["tema"])?;
    }
    poner_fondo(&p, &h, en_vivo)?;
    println!("{}", h.nombre);
    Ok(())
}

// ---------------------------------------------------------------- retoques a perfiles guardados

/// Añade las barras ocultas de Caelestia a perfiles ya hechos.
pub fn barra_apps(perfiles: &[String]) -> Result<()> {
    let actual = en_uso()?;
    for n in perfiles {
        if *n == actual {
            bail!("«{n}» está en uso: cambia a otro escritorio primero.");
        }
        let p = guardado(n)?;
        let (mut s, mut sh) = (p.leer(APPLETS)?, p.leer("plasmashellrc")?);
        barras_ocultas(&mut s, &mut sh);
        p.guardar(APPLETS, &s)?;
        p.guardar("plasmashellrc", &sh)?;
        println!("{n} listo");
    }
    Ok(())
}

/// Añade a un perfil guardado las integraciones que le falten: juegos, lanzadores y fondos.
pub fn integrar(n: &str) -> Result<()> {
    if en_uso()? == n {
        bail!("«{n}» está en uso: cambia antes a otro escritorio.");
    }
    let p = guardado(n)?;
    let mut s = p.leer(APPLETS)?;
    let k = crate::paneles::integrar(&mut s);
    if k > 0 {
        let f = p.dir.join("archivos").join(APPLETS);
        let nuevo = f.with_file_name(format!("{APPLETS}.nuevo"));
        escribir(&nuevo, s.texto())?;
        fs::rename(nuevo, f)?;
    }
    println!("{n}: {k} widgets añadidos");
    Ok(())
}

fn guardado(n: &str) -> Result<Perfil> {
    let dir = raiz()?.join(n);
    if !dir.join("archivos").join(APPLETS).is_file() {
        bail!("no existe el perfil «{n}»");
    }
    Ok(Perfil { dir })
}
