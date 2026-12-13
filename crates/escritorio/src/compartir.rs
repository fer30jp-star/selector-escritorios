//! Exportar un escritorio para dárselo a otra persona, e importarlo.
//!
//! Solo sale lo que define su aspecto: ni accesos directos, ni notas, ni clima, ni rutas, ni lo que haya en el escritorio.

use crate::ini::Ini;
use crate::*;
use serde_json::{json, Value};

const ACT: &str = "@ACTIVIDAD@";
const CASA: &str = "@CASA@";

fn nuestro(plugin: &str) -> bool {
    ["p5.", "p3.", "nar.", "esc.", "cae.", "mar."].iter().any(|p| plugin.starts_with(p))
}

/// Widgets ajenos que cualquier Plasma 6 trae y no guardan nada personal.
fn comun(plugin: &str) -> bool {
    const OK: &[&str] = &[
        "kickoff", "kicker", "kickerdash", "icontasks", "taskmanager", "panelspacer", "marginsseparator", "digitalclock", "volume", "battery",
        "notifications", "devicenotifier", "systemtray", "showdesktop", "pager", "shutdownorswitch", "lock_logout",
    ];
    plugin.strip_prefix("org.kde.plasma.").is_some_and(|p| OK.contains(&p))
}

fn partes(h: &str) -> Vec<&str> {
    h.trim_matches(['[', ']']).split("][").collect()
}

/// KConfig ejecuta órdenes en las claves marcadas con `[$e]`: nunca entran ni salen. Lo mismo con las secciones de programas.
fn peligrosa(l: &str) -> bool {
    l.split('=').next().unwrap_or("").contains("[$")
}

/// Deja en el archivo de widgets solo lo compartible.
fn limpiar_widgets(ini: &Ini) -> Ini {
    let plugin = |h: &str| ini.get(h, "plugin").unwrap_or("").to_string();
    let mut out = Ini::default();
    let mut fuera: Vec<(String, String)> = vec![];
    for (h, _) in &ini.sections {
        if let ["Containments", c, "Applets", a] = partes(h)[..] {
            let p = plugin(h);
            if !nuestro(&p) && !comun(&p) {
                fuera.push((c.into(), a.into()));
            }
        }
    }
    let dentro = |c: &str| {
        let p = plugin(&format!("[Containments][{c}]"));
        matches!(p.as_str(), "org.kde.panel" | "org.kde.plasma.folder" | "org.kde.desktopcontainment")
    };
    for (h, ls) in &ini.sections {
        let keys: &[&str] = match partes(h)[..] {
            ["Containments", c] if dentro(c) => &["activityId", "formfactor", "immutability", "lastScreen", "location", "plugin", "wallpaperplugin", "ItemGeometries"],
            ["Containments", c, "General"] if dentro(c) => &["AppletOrder"],
            ["Containments", c, "Applets", a] if dentro(c) && !fuera.contains(&(c.into(), a.into())) => &["immutability", "plugin"],
            ["Containments", c, "Applets", a, "Configuration", "General"] if dentro(c) && nuestro(&plugin(&format!("[Containments][{c}][Applets][{a}]"))) => &[],
            _ => continue,
        };
        let conf = keys.is_empty();
        let panel = partes(h).get(1).map(|c| c.to_string()).unwrap_or_default();
        let ls: Vec<String> = ls
            .iter()
            .filter(|l| !peligrosa(l))
            .filter_map(|l| {
                let (k, v) = l.split_once('=')?;
                if conf {
                    // Solo interruptores, números y palabras cortas: los textos (notas, rutas) se quedan en casa.
                    let simple = v.len() <= 16 && v.chars().all(|c| c.is_ascii_alphanumeric() || c == '#');
                    return (k != "texto" && simple).then(|| l.clone());
                }
                if !keys.iter().any(|x| k == *x || (*x == "ItemGeometries" && k.starts_with(x))) {
                    return None;
                }
                Some(match k {
                    "activityId" if !v.is_empty() => format!("{k}={ACT}"),
                    "wallpaperplugin" if v != "org.kde.image" => format!("{k}=org.waywallen.kde"),
                    "AppletOrder" => {
                        let o: Vec<&str> = v.split(';').filter(|a| !fuera.contains(&(panel.clone(), a.to_string()))).collect();
                        format!("{k}={}", o.join(";"))
                    }
                    _ if k.starts_with("ItemGeometries") => {
                        let g: String = v
                            .split(';')
                            .filter(|x| !x.is_empty())
                            .filter(|x| {
                                let id = x.trim_start_matches("Applet-").split(':').next().unwrap_or("");
                                !fuera.contains(&(panel.clone(), id.to_string()))
                            })
                            .map(|x| format!("{x};"))
                            .collect();
                        format!("{k}={g}")
                    }
                    _ => l.clone(),
                })
            })
            .collect();
        out.sections.push((h.clone(), ls));
    }
    out
}

fn limpiar_paneles(ini: &Ini) -> Ini {
    const K: &[&str] = &["alignment", "floating", "floatingApplets", "panelLengthMode", "panelVisibility", "panelOpacity", "thickness", "minLength", "maxLength", "offset", "shell"];
    let mut out = Ini::default();
    for (h, ls) in ini.sections.iter().filter(|s| s.0.starts_with("[PlasmaViews]")) {
        let ls = ls.iter().filter(|l| l.split_once('=').is_some_and(|(k, _)| K.contains(&k))).cloned().collect();
        out.sections.push((h.clone(), ls));
    }
    out
}

/// De los demás archivos, solo las claves del tema.
fn limpiar_tema(ini: &Ini, parts: &[Part]) -> Ini {
    let mut out = Ini::default();
    for p in parts {
        match p {
            Groups(g) => {
                for (h, ls) in ini.sections.iter().filter(|s| s.0.starts_with(g)) {
                    out.sections.push((h.clone(), ls.iter().filter(|l| !peligrosa(l)).cloned().collect()));
                }
            }
            Key(h, k) => out.set(h, k, ini.get(h, k)),
        }
    }
    out
}

fn limpiar(nombre: &str, texto: &str) -> Option<String> {
    let ini = Ini::parse(texto);
    Some(match nombre {
        n if n == WHOLE[0] => limpiar_widgets(&ini),
        n if n == WHOLE[1] => limpiar_paneles(&ini),
        n => limpiar_tema(&ini, THEME.iter().find(|t| t.0 == n)?.1),
    }.render())
}

pub fn exportar(name: &str, out: Option<PathBuf>) -> Result<PathBuf> {
    must_exist(name)?;
    if name == current() {
        save(name)?;
    }
    let dir = profile(name);
    let casa = home().display().to_string();
    let mut archivos = serde_json::Map::new();
    for f in WHOLE.iter().copied().chain(THEME.iter().map(|t| t.0)) {
        let t = read(&dir.join("archivos").join(f));
        if let Some(t) = limpiar(f, &t).filter(|t| !t.is_empty()) {
            archivos.insert(f.into(), t.replace(&casa, CASA).into());
        }
    }
    let info: Value = serde_json::from_str(&read(&dir.join("perfil.json"))).unwrap_or_default();
    let v = json!({"formato": 1, "nombre": name, "perfil": info, "archivos": archivos});
    let out = match out {
        Some(o) => o,
        None => {
            let d = output(Path::new("xdg-user-dir"), &["DOCUMENTS"]).map(|s| PathBuf::from(s.trim())).filter(|d| d.is_dir()).unwrap_or_else(home);
            d.join(format!("{name}.escritorio"))
        }
    };
    write(&out, &serde_json::to_string_pretty(&v)?)?;
    Ok(out)
}

fn actividad() -> String {
    let viva = output(Path::new("qdbus"), &["org.kde.ActivityManager", "/ActivityManager/Activities", "CurrentActivity"]);
    if let Some(a) = viva.map(|s| s.trim().to_string()).filter(|s| s.len() > 8) {
        return a;
    }
    let t = read(&config().join("kactivitymanagerdrc"));
    let ini = Ini::parse(&t);
    let primera = || ini.sections.iter().find(|s| s.0 == "[activities]").and_then(|s| s.1.first()?.split_once('=').map(|(k, _)| k));
    ini.get("[main]", "currentActivity").or_else(primera).unwrap_or("").to_string()
}

pub fn importar(file: &Path) -> Result<String> {
    let size = fs::metadata(file).with_context(|| format!("abrir {}", file.display()))?.len();
    if size > 4 << 20 {
        bail!("el archivo es demasiado grande para ser un escritorio");
    }
    let v: Value = serde_json::from_str(&fs::read_to_string(file)?).context("no es un archivo de escritorio")?;
    if v["formato"] != 1 || !v["archivos"].is_object() {
        bail!("no es un archivo de escritorio, o es de una versión más nueva");
    }
    let nombre = v["nombre"].as_str().unwrap_or("importado");
    check_name(nombre)?;
    let name = (1..).map(|i| if i == 1 { nombre.to_string() } else { format!("{nombre}-{i}") }).find(|n| !profile(n).exists()).unwrap();
    let casa = home().display().to_string();
    let way = home().join(".local/share/plasma/wallpapers/org.waywallen.kde").is_dir();
    let mut textos = vec![];
    for f in WHOLE.iter().copied().chain(THEME.iter().map(|t| t.0)) {
        let raw = v["archivos"][f].as_str().unwrap_or("");
        // Se vuelve a limpiar: el archivo pudo escribirlo cualquiera.
        let mut t = limpiar(f, raw).unwrap_or_default().replace(ACT, &actividad()).replace(CASA, &casa);
        if f == WHOLE[0] && !way {
            // Sin Waywallen sobra su widget.
            let mut p = piezas::Perfil { widgets: Ini::parse(&t), paneles: Ini::default(), memoria: Default::default() };
            p.cambiar("waywallen=0")?;
            t = p.widgets.render();
            t = t.replace("wallpaperplugin=org.waywallen.kde", "wallpaperplugin=org.kde.image");
        }
        if f == "kdeglobals" {
            // Si aquí no está su tema de iconos, se usa el de KDE.
            let mut ini = Ini::parse(&t);
            if let Some(n) = ini.get("[Icons]", "Theme").map(String::from) {
                let dirs = [home().join(".local/share/icons"), home().join(".icons"), "/usr/share/icons".into()];
                if n.contains('/') || !dirs.iter().any(|d| d.join(&n).is_dir()) {
                    ini.set("[Icons]", "Theme", Some("breeze-dark"));
                }
            }
            t = ini.render();
        }
        textos.push((f, t));
    }
    if !textos[0].1.contains("plugin=org.kde.panel") {
        bail!("al archivo le faltan los paneles");
    }
    if textos[1].1.trim().is_empty() {
        textos[1].1 = "[PlasmaViews]\nimportado=1\n".into();
    }
    // Sin Waywallen, el fondo es la imagen del tema si está instalada.
    let img = v["perfil"]["imagen"].as_str().filter(|s| Path::new(s).components().all(|c| matches!(c, std::path::Component::Normal(_)))).map(|s| home().join("Pictures/Wallpapers").join(s)).filter(|p| p.exists());
    if let (false, Some(img)) = (way, img) {
        let mut ini = Ini::parse(&textos[0].1);
        let conts: Vec<String> = ini.sections.iter().map(|s| s.0.clone()).filter(|h| partes(h).len() == 2 && ini.get(h, "wallpaperplugin") == Some("org.kde.image")).collect();
        for h in conts {
            ini.set(&format!("{h}[Wallpaper][org.kde.image][General]"), "Image", Some(&format!("file://{}", img.display())));
        }
        textos[0].1 = ini.render();
    }
    let dir = profile(&name);
    fs::create_dir_all(dir.join("archivos"))?;
    for (f, t) in textos {
        write(&dir.join("archivos").join(f), &t)?;
    }
    let mut info = v["perfil"].clone();
    if !info.is_object() {
        info = json!({});
    }
    write(&dir.join("perfil.json"), &info.to_string())?;
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_sale_nada_personal() {
        let t = "[ActionPlugins][0]\nx=1\n\n[Containments][1]\nItemGeometriesHorizontal=Applet-2:1,1,1,1,0;Applet-3:2,2,2,2,0;\nactivityId=abc-secreto\nplugin=org.kde.plasma.folder\n\n\
[Containments][1][Applets][2]\nplugin=Small.Weather\n\n[Containments][1][Applets][2][Configuration][General]\nciudad=MiCiudad\n\n\
[Containments][1][Applets][3]\nplugin=p5.notas\n\n[Containments][1][Applets][3][Configuration][General]\ntexto=privado\nletra=22\nruta=/home/yo/x\nx[$e]=$(rm)\n\n\
[Containments][1][General]\npositions=archivo-secreto\nsortMode=1\n";
        let o = limpiar(WHOLE[0], t).unwrap();
        for malo in ["secreto", "MiCiudad", "privado", "/home", "$", "Weather", "Applet-2", "ActionPlugins"] {
            assert!(!o.contains(malo), "{malo}: {o}");
        }
        assert!(o.contains("letra=22") && o.contains("Applet-3:2,2,2,2,0;") && o.contains(ACT));
        assert_eq!(limpiar(WHOLE[0], &o).unwrap(), o);
        assert!(limpiar("bashrc", "x=1").is_none());
    }
}
