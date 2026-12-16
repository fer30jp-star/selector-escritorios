//! Cambia entre escritorios completos de KDE Plasma.
//!
//! Cada perfil vive en `~/.local/share/escritorios/<nombre>/`:
//!   archivos/  copias completas (paneles y widgets) + los .ini de los que se toman claves del tema
//!   fondos     "clave-del-monitor id" por línea (Waywallen)
//! Al salir de un perfil se guarda su estado, así los cambios hechos en él se conservan.

mod compartir;
mod ini;
mod lateral;
mod piezas;
mod vista;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use ini::Ini;

const ORIGINAL: &str = "original";

/// Se copian enteros; Plasma los reescribe, así que se tocan con plasmashell parado.
const WHOLE: &[&str] = &["plasma-org.kde.plasma.desktop-appletsrc", "plasmashellrc"];

enum Part {
    /// Todas las secciones con este prefijo.
    Groups(&'static str),
    Key(&'static str, &'static str),
}
use Part::{Groups, Key};

/// Solo lo que define la apariencia: el resto (mosaicos, luz nocturna, navegador…) no se toca.
const THEME: &[(&str, &[Part])] = &[
    ("kdeglobals", &[
        Groups("[Colors:"), Groups("[ColorEffects:"), Groups("[WM]"), Groups("[Icons]"),
        Key("[General]", "ColorScheme"), Key("[General]", "ColorSchemeHash"), Key("[General]", "AccentColor"),
        Key("[General]", "font"), Key("[General]", "menuFont"), Key("[General]", "toolBarFont"),
        Key("[KDE]", "LookAndFeelPackage"), Key("[KDE]", "widgetStyle"), Key("[KDE]", "contrast"), Key("[KDE]", "frameContrast"),
    ]),
    ("plasmarc", &[Key("[Theme]", "name")]),
    ("kwinrc", &[Groups("[org.kde.kdecoration2]")]),
    ("kcminputrc", &[Key("[Mouse]", "cursorTheme"), Key("[Mouse]", "cursorSize")]),
    ("ksplashrc", &[Groups("[KSplash]")]),
    ("kscreenlockerrc", &[Groups("[Greeter]")]),
    ("konsolerc", &[Key("[Desktop Entry]", "DefaultProfile")]),
];

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").expect("HOME"))
}
fn config() -> PathBuf {
    home().join(".config")
}
fn root() -> PathBuf {
    home().join(".local/share/escritorios")
}
fn icons() -> PathBuf {
    home().join(".local/share/plasma_icons")
}
fn profile(name: &str) -> PathBuf {
    root().join(name)
}
fn read(p: &Path) -> String {
    fs::read_to_string(p).unwrap_or_default()
}

/// Escritura atómica: nunca deja un archivo de configuración a medias.
fn write(p: &Path, text: &str) -> Result<()> {
    let tmp = p.with_extension("tmp-escritorio");
    fs::write(&tmp, text).with_context(|| format!("escribir {}", tmp.display()))?;
    fs::rename(&tmp, p).with_context(|| format!("escribir {}", p.display()))
}

fn run(cmd: &str, args: &[&str]) -> bool {
    Command::new(cmd).args(args).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
}
fn output(cmd: &Path, args: &[&str]) -> Option<String> {
    let o = Command::new(cmd).args(args).stderr(Stdio::null()).output().ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}

fn current() -> String {
    match read(&root().join("actual")).trim() {
        "" => ORIGINAL.into(),
        s => s.into(),
    }
}
fn set_current(name: &str) -> Result<()> {
    fs::create_dir_all(root())?;
    write(&root().join("actual"), &format!("{name}\n"))
}

fn check_name(name: &str) -> Result<()> {
    if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') || name == "actual" {
        bail!("nombre de perfil no válido: {name:?}");
    }
    Ok(())
}

// ---------------------------------------------------------------- Waywallen

/// (id, clave, wallpaper actual) de cada monitor.
fn displays() -> Vec<(u64, String, String)> {
    let Some(out) = output(&home().join(".local/bin/wwrs"), &["displays", "--json"]) else { return vec![] };
    let v: serde_json::Value = serde_json::from_str(&out).unwrap_or_default();
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|d| Some((d["id"].as_u64()?, d["key"].as_str()?.into(), d["current"].as_str()?.into())))
        .collect()
}

fn save_wallpapers(dir: &Path) -> Result<()> {
    let ds = displays();
    if ds.is_empty() {
        return Ok(()); // Waywallen no responde: se conserva lo guardado antes
    }
    let t: String = ds.iter().filter(|d| !d.2.is_empty()).map(|(_, k, w)| format!("{k} {w}\n")).collect();
    write(&dir.join("fondos"), &t)
}

fn saved_wallpapers(dir: &Path) -> BTreeMap<String, String> {
    read(&dir.join("fondos")).lines().filter_map(|l| l.split_once(' ')).map(|(a, b)| (a.into(), b.into())).collect()
}

/// Pone en cada monitor su fondo. Devuelve si ya estaban todos puestos.
fn apply_wallpapers(saved: &BTreeMap<String, String>, ds: &[(u64, String, String)]) -> bool {
    let mut ok = saved.keys().all(|k| ds.iter().any(|d| &d.1 == k));
    for (id, key, now) in ds {
        if let Some(w) = saved.get(key).filter(|w| *w != now) {
            ok = false;
            output(&home().join(".local/bin/wwrs"), &["apply", w, "-d", &id.to_string()]);
        }
    }
    ok
}

/// Waywallen repone el último fondo 2 s después de que cada monitor se vuelve a registrar:
/// espera a que pase y comprueba que quedó lo pedido. `old`: ids de antes de reiniciar.
fn confirm_wallpapers(saved: &BTreeMap<String, String>, old: &[u64]) -> bool {
    let start = Instant::now();
    let wait = Duration::from_millis(300);
    while start.elapsed() < Duration::from_secs(8) {
        let ds = displays();
        if saved.keys().all(|k| ds.iter().any(|d| &d.1 == k && !old.contains(&d.0))) {
            break;
        }
        std::thread::sleep(wait);
    }
    std::thread::sleep(Duration::from_millis(2500));
    for _ in 0..8 {
        if apply_wallpapers(saved, &displays()) {
            return true;
        }
        std::thread::sleep(wait);
    }
    false
}

// ---------------------------------------------------------------- guardar / aplicar

/// Copia a `name` el estado actual del escritorio.
fn save(name: &str) -> Result<()> {
    check_name(name)?;
    let dir = profile(name);
    let files = dir.join("archivos");
    fs::create_dir_all(&files)?;
    for f in WHOLE.iter().copied().chain(THEME.iter().map(|t| t.0)) {
        let src = config().join(f);
        if src.exists() {
            write(&files.join(f), &read(&src))?;
        } else if files.join(f).exists() {
            fs::remove_file(files.join(f))?;
        }
    }
    // Los accesos directos del panel viven aparte y Plasma los borra al quitar el widget.
    let dst = dir.join("plasma_icons");
    fs::create_dir_all(&dst)?;
    for e in fs::read_dir(icons()).into_iter().flatten().flatten() {
        if e.path().is_file() {
            fs::copy(e.path(), dst.join(e.file_name()))?;
        }
    }
    Ok(())
}

fn apply_theme(files: &Path) -> Result<()> {
    for (f, parts) in THEME {
        let dst = config().join(f);
        let mut live = Ini::parse(&read(&dst));
        let want = Ini::parse(&read(&files.join(f)));
        let before = live.clone();
        for p in *parts {
            match p {
                Groups(g) => live.replace_groups(g, &want),
                Key(h, k) => live.set(h, k, want.get(h, k)),
            }
        }
        if live.render() != before.render() {
            write(&dst, &live.render())?;
        }
    }
    Ok(())
}

/// Avisa a las aplicaciones abiertas de que cambiaron colores, iconos y cursor.
fn notify(files: &Path) {
    for kind in ["0", "2", "4", "5"] {
        let k = format!("int32:{kind}");
        run("dbus-send", &["--session", "--type=signal", "/KGlobalSettings", "org.kde.KGlobalSettings.notifyChange", &k, "int32:0"]);
    }
    for g in ["0", "1", "2", "3", "4", "5"] {
        run("dbus-send", &["--session", "--type=signal", "/KIconLoader", "org.kde.KIconLoader.iconChanged", &format!("int32:{g}")]);
    }
    // El cursor y GTK escuchan los avisos de KConfig: se reescribe la clave para provocarlos.
    let nudge = |file: &str, header: &str, key: &str| {
        let group = header.trim_matches(['[', ']']);
        let base = ["--file", file, "--group", group, "--key", key];
        let with = |pre: &[&str], post: &[&str]| run("kwriteconfig6", &[pre, &base, post].concat());
        with(&[], &["__cambio__"]);
        match Ini::parse(&read(&files.join(file))).get(header, key) {
            Some(v) => with(&["--notify"], &[v]),
            None => with(&["--notify", "--delete"], &[""]),
        };
        let path = config().join(file);
        let mut live = Ini::parse(&read(&path));
        let value = live.get(header, key).map(String::from);
        if value.is_none() {
            live.set(header, key, None); // quita la marca «[$d]»
            let _ = write(&path, &live.render());
        }
    };
    nudge("kdeglobals", "[General]", "ColorScheme");
    nudge("kdeglobals", "[Icons]", "Theme");
    nudge("plasmarc", "[Theme]", "name");
    nudge("kdeglobals", "[Colors:Window]", "BackgroundNormal");
    nudge("kdeglobals", "[WM]", "activeBackground");
    nudge("kcminputrc", "[Mouse]", "cursorTheme");
    nudge("kcminputrc", "[Mouse]", "cursorSize");
    run("dbus-send", &["--session", "--type=method_call", "--dest=org.kde.KWin", "/KWin", "org.kde.KWin.reconfigure"]);
}

fn plasmashell(action: &str) -> bool {
    run("systemctl", &["--user", action, "plasma-plasmashell.service"])
}

/// Deja el perfil `name` puesto en disco. Se llama con plasmashell parado.
fn install(name: &str) -> Result<()> {
    let dir = profile(name);
    let files = dir.join("archivos");
    for f in WHOLE {
        write(&config().join(f), &fs::read_to_string(files.join(f))?)?;
    }
    fs::create_dir_all(icons())?;
    for e in fs::read_dir(dir.join("plasma_icons")).into_iter().flatten().flatten() {
        let dst = icons().join(e.file_name());
        if !dst.exists() {
            fs::copy(e.path(), dst)?;
        }
    }
    apply_theme(&files)
}

fn switch(name: &str) -> Result<()> {
    check_name(name)?;
    let files = profile(name).join("archivos");
    for f in WHOLE {
        // Comprobar antes de parar nada: un perfil incompleto dejaría el escritorio sin paneles.
        if read(&files.join(f)).trim().is_empty() {
            bail!("el perfil «{name}» no existe o está incompleto (falta {f})");
        }
    }
    let cur = current();
    if cur == name {
        println!("Ya estás en «{name}».");
        return Ok(());
    }
    // Una sola instancia: pulsar el atajo dos veces seguidas no debe cruzar dos cambios.
    let lock = fs::File::create(root().join(".bloqueo"))?;
    if lock.try_lock().is_err() {
        bail!("ya hay un cambio de escritorio en curso");
    }
    let t = Instant::now();
    // Antes de parar: después Waywallen ya no ve los monitores.
    fs::create_dir_all(profile(&cur))?;
    let old: Vec<u64> = displays().iter().map(|d| d.0).collect();
    // Si el último cambio de fondos no se confirmó, lo que hay en pantalla no es de este perfil.
    let mark = root().join("fondos-confirmados");
    if read(&mark).trim() == cur {
        save_wallpapers(&profile(&cur))?;
    }
    let _ = fs::remove_file(&mark);
    // Así, cuando Waywallen reponga el «último fondo», repondrá ya el del perfil nuevo.
    let saved = saved_wallpapers(&profile(name));
    apply_wallpapers(&saved, &displays());
    if !plasmashell("stop") {
        bail!("no se pudo detener plasmashell; no se cambió nada");
    }
    // Plasma guarda su estado al cerrarse: ahora sí es buen momento para copiarlo.
    let res = save(&cur).and_then(|_| install(name)).and_then(|_| set_current(name));
    if res.is_err() {
        eprintln!("Algo falló; regreso a «{cur}».");
        let _ = install(&cur).and_then(|_| set_current(&cur));
    } else {
        notify(&files);
    }
    // Varios cambios seguidos agotan el límite de arranques de systemd y Plasma no volvería.
    plasmashell("reset-failed");
    let started = plasmashell("start");
    res?;
    if !started {
        bail!("plasmashell no arrancó; prueba: systemctl --user start plasma-plasmashell");
    }
    write(&root().join("anterior"), &cur)?;
    let shell = t.elapsed();
    if confirm_wallpapers(&saved, &old) {
        write(&mark, name)?;
    } else {
        eprintln!("Waywallen no confirmó los fondos de «{name}».");
    }
    println!("Escritorio «{name}» listo en {:.1} s (comprobado en {:.1} s).", shell.as_secs_f32(), t.elapsed().as_secs_f32());
    Ok(())
}

fn list() -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(root())
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().join("archivos").is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

/// Operaciones sobre perfiles guardados; con el mismo bloqueo que un cambio de escritorio.
fn with_lock(f: impl FnOnce() -> Result<()>) -> Result<()> {
    let lock = fs::File::create(root().join(".bloqueo"))?;
    if lock.try_lock().is_err() {
        bail!("ya hay un cambio de escritorio en curso");
    }
    f()
}

fn must_exist(name: &str) -> Result<()> {
    check_name(name)?;
    if !list().iter().any(|p| p == name) {
        bail!("no existe el perfil «{name}»");
    }
    Ok(())
}

fn must_be_free(name: &str) -> Result<()> {
    check_name(name)?;
    if profile(name).exists() {
        bail!("ya existe «{name}»");
    }
    Ok(())
}

fn copy_dir(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to)?;
    for e in fs::read_dir(from)?.flatten() {
        let dst = to.join(e.file_name());
        if e.file_type()?.is_dir() {
            copy_dir(&e.path(), &dst)?;
        } else {
            fs::copy(e.path(), dst)?;
        }
    }
    Ok(())
}

fn duplicate(from: &str, to: &str) -> Result<()> {
    must_exist(from)?;
    must_be_free(to)?;
    if from == current() {
        save(from)?; // que la copia lleve los últimos cambios
        save_wallpapers(&profile(from))?;
    }
    copy_dir(&profile(from), &profile(to))?;
    let _ = fs::remove_file(profile(to).join("perfil.json")); // título propio
    println!("«{to}» creado a partir de «{from}».");
    Ok(())
}

fn rename(from: &str, to: &str) -> Result<()> {
    must_exist(from)?;
    must_be_free(to)?;
    if from == ORIGINAL {
        bail!("«{ORIGINAL}» no se puede renombrar: es tu respaldo");
    }
    fs::rename(profile(from), profile(to))?;
    for f in ["actual", "anterior", "fondos-confirmados"] {
        let p = root().join(f);
        if read(&p).trim() == from {
            write(&p, to)?;
        }
    }
    let _ = fs::remove_file(profile(to).join("perfil.json"));
    Ok(())
}

/// No borra: lo mueve a `.papelera`, por si acaso.
fn delete(name: &str) -> Result<()> {
    must_exist(name)?;
    if name == ORIGINAL || name == current() {
        bail!("no se puede borrar «{name}»: es el original o está en uso");
    }
    let when = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
    let dst = root().join(".papelera").join(format!("{name}-{when}"));
    fs::create_dir_all(dst.parent().unwrap())?;
    fs::rename(profile(name), &dst)?;
    println!("Movido a {}", dst.display());
    Ok(())
}

/// Captura el perfil: en `salida`, o como su vista previa si no se dice dónde.
fn preview(name: &str, salida: Option<&Path>) -> Result<()> {
    must_exist(name)?;
    if name == current() {
        save(name)?;
    }
    let dir = profile(name);
    // El fondo del primer monitor, si Waywallen tiene su miniatura.
    let wall = || -> Option<String> {
        let saved = saved_wallpapers(&dir);
        let first = displays().into_iter().min_by_key(|d| d.0).and_then(|d| saved.get(&d.1).cloned()).or_else(|| saved.values().next().cloned())?;
        let all: serde_json::Value = serde_json::from_str(&output(&home().join(".local/bin/wwrs"), &["list", "--json", "--limit", "5000"])?).ok()?;
        let w = all.as_array()?.iter().find(|w| w["id"].as_str() == Some(&first))?;
        let path = if w["type"] == "image" { &w["resource"] } else { &w["preview"] };
        path.as_str().filter(|p| p.starts_with('/')).map(String::from)
    };
    if let Some(s) = salida {
        return vista::capturar(&dir, &std::path::absolute(s)?, wall().as_deref());
    }
    let out = dir.join("vista-nueva.png");
    if let Err(e) = vista::capturar(&dir, &out, wall().as_deref()) {
        let _ = fs::remove_file(&out);
        return Err(e.context(format!("no se pudo generar la vista de «{name}»")));
    }
    fs::rename(out, dir.join("vista.png"))?;
    Ok(())
}

// ---------------------------------------------------------------- personalizar

fn load_parts(dir: &Path) -> piezas::Perfil {
    let f = |n: &str| Ini::parse(&read(&dir.join("archivos").join(n)));
    piezas::Perfil {
        widgets: f(WHOLE[0]),
        paneles: f(WHOLE[1]),
        memoria: serde_json::from_str(&read(&dir.join("piezas.json"))).unwrap_or_default(),
    }
}

fn backup_parts(dir: &Path) -> Result<()> {
    let old = dir.join("deshacer");
    fs::create_dir_all(&old)?;
    for f in WHOLE {
        fs::copy(dir.join("archivos").join(f), old.join(f))?;
    }
    Ok(())
}

/// Edita un perfil. Si es el que está en uso, Plasma se detiene un momento para que no pise los cambios.
fn edit(name: &str, f: impl FnOnce(&Path) -> Result<()>) -> Result<()> {
    must_exist(name)?;
    let dir = profile(name);
    if name != current() {
        return f(&dir);
    }
    let old: Vec<u64> = displays().iter().map(|d| d.0).collect();
    save_wallpapers(&dir)?;
    let saved = saved_wallpapers(&dir);
    if !plasmashell("stop") {
        bail!("no se pudo detener plasmashell; no se cambió nada");
    }
    let res = save(name).and_then(|_| f(&dir)).and_then(|_| install(name));
    plasmashell("reset-failed");
    let started = plasmashell("start");
    res?;
    if !started {
        bail!("plasmashell no arrancó; prueba: systemctl --user start plasma-plasmashell");
    }
    if !saved.is_empty() {
        confirm_wallpapers(&saved, &old);
    }
    Ok(())
}

fn customize(name: &str, changes: &[String]) -> Result<()> {
    if changes.is_empty() {
        bail!("no hay nada que cambiar");
    }
    edit(name, |dir| {
        let mut p = load_parts(dir);
        for c in changes {
            p.cambiar(c)?; // si uno falla, no se escribe ninguno
        }
        backup_parts(dir)?;
        write(&dir.join("archivos").join(WHOLE[0]), &p.widgets.render())?;
        write(&dir.join("archivos").join(WHOLE[1]), &p.paneles.render())?;
        write(&dir.join("piezas.json"), &serde_json::to_string(&p.memoria)?)
    })
}

/// Vuelve a como estaba antes del último cambio (repetirlo lo rehace).
fn undo(name: &str) -> Result<()> {
    let old = profile(name).join("deshacer");
    if !old.join(WHOLE[0]).exists() {
        bail!("no hay cambios que deshacer en «{name}»");
    }
    edit(name, |dir| {
        for f in WHOLE {
            let (now, before) = (read(&dir.join("archivos").join(f)), read(&old.join(f)));
            write(&dir.join("archivos").join(f), &before)?;
            write(&old.join(f), &now)?;
        }
        Ok(())
    })
}

fn options(name: &str) -> Result<String> {
    must_exist(name)?;
    let mut p = load_parts(&profile(name));
    if name == current() {
        p.widgets = Ini::parse(&read(&config().join(WHOLE[0])));
        p.paneles = Ini::parse(&read(&config().join(WHOLE[1])));
    }
    let mut v = p.estado(|id| home().join(".local/share/plasma/plasmoids").join(id).is_dir());
    v["deshacer"] = profile(name).join("deshacer").join(WHOLE[0]).exists().into();
    Ok(v.to_string())
}

fn list_json() -> String {
    let c = current();
    let v: Vec<_> = list()
        .into_iter()
        .map(|n| {
            let info: serde_json::Value = serde_json::from_str(&read(&profile(&n).join("perfil.json"))).unwrap_or_default();
            let view = profile(&n).join("vista.png");
            serde_json::json!({
                "name": n, "active": n == c, "protected": n == ORIGINAL,
                "title": info["titulo"].as_str().unwrap_or(&n), "subtitle": info["descripcion"].as_str().unwrap_or(""),
                "accent": info["acento"].as_str().unwrap_or("#4aa3df"),
                "preview": if view.exists() { view.display().to_string() } else { String::new() },
            })
        })
        .collect();
    serde_json::Value::from(v).to_string()
}

const HELP: &str = "\
Uso: escritorio <orden>

  alternar              vuelve al escritorio anterior   (Meta+Alt+5)
  usar <perfil>         pone un perfil
  guardar [perfil]      guarda el escritorio actual (por defecto, en el perfil activo)
  duplicar <de> <a>     copia un perfil
  renombrar <de> <a>    cambia el nombre de un perfil
  borrar <perfil>       lo manda a ~/.local/share/escritorios/.papelera
  opciones <perfil>     widgets y ajustes de la barra (JSON)
  ajustar <perfil> clave=valor…   enciende o apaga widgets (p. ej. hud=1 ocultar=siempre)
  tema                  vuelve a aplicar los colores, ventanas y cursor del perfil activo, sin reiniciar Plasma
  deshacer <perfil>     vuelve a como estaba antes del último ajuste
  exportar <perfil> [archivo]     lo guarda sin datos personales, para compartirlo
  importar <archivo>    añade un escritorio compartido
  vista <perfil> [archivo.png]    regenera su vista previa, o la guarda en ese archivo
  lista [--json]        perfiles disponibles
  actual                perfil activo
  lateral [estado | izquierda | derecha | quitar | ocultar siempre|ventanas|nunca | poner <widget> | sacar <widget>]
                        barra lateral: crearla a un lado, quitarla, si se oculta, o pasar widgets entre ella y el escritorio
  grafica [gpu | cpu]   Plasma dibuja con la gráfica o solo con CPU y RAM (al reiniciar Plasma)";

fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let arg = a.get(1).map(String::as_str);
    match a.first().map(String::as_str) {
        Some("alternar") => {
            let c = current();
            let prev = read(&root().join("anterior")).trim().to_string();
            let to = [prev, ORIGINAL.into()].into_iter().chain(list()).find(|p| *p != c && list().contains(p));
            switch(&to.context("no hay otro escritorio al que cambiar")?)
        },
        Some("usar") => switch(arg.context("falta el nombre del perfil")?),
        Some("guardar") => {
            let n = arg.map(String::from).unwrap_or_else(current);
            save(&n)?;
            save_wallpapers(&profile(&n))?;
            if n == current() {
                write(&root().join("fondos-confirmados"), &n)?;
            }
            println!("Guardado en «{n}».");
            Ok(())
        }
        Some("duplicar") => with_lock(|| duplicate(arg.context("falta el perfil")?, a.get(2).context("falta el nombre nuevo")?)),
        Some("renombrar") => with_lock(|| rename(arg.context("falta el perfil")?, a.get(2).context("falta el nombre nuevo")?)),
        Some("borrar") => with_lock(|| delete(arg.context("falta el perfil")?)),
        Some("opciones") => {
            println!("{}", options(arg.unwrap_or(&current()))?);
            Ok(())
        }
        Some("ajustar") => with_lock(|| customize(arg.context("falta el perfil")?, &a[2..])),
        Some("tema") => with_lock(|| {
            let files = profile(&current()).join("archivos");
            apply_theme(&files)?;
            notify(&files);
            // Plasma vigila plasmarc y pierde uno de cada dos avisos si el archivo se sustituye, como hace KConfig:
            // se reescribe en su sitio, cuando ya lo vigila otra vez, para que se repinte en vivo.
            let rc = config().join("plasmarc");
            let text = read(&rc);
            for _ in 0..2 {
                std::thread::sleep(Duration::from_millis(250));
                fs::write(&rc, &text)?;
            }
            Ok(())
        }),
        Some("deshacer") => with_lock(|| undo(arg.unwrap_or(&current()))),
        Some("exportar") => {
            let n = arg.context("falta el perfil")?;
            let out = compartir::exportar(n, a.get(2).map(PathBuf::from))?;
            println!("{}", out.display());
            Ok(())
        }
        Some("importar") => with_lock(|| {
            let n = compartir::importar(Path::new(arg.context("falta el archivo")?))?;
            println!("{n}");
            Ok(())
        }),
        Some("lateral") => lateral::lateral(&a[1..]),
        Some("grafica") => lateral::grafica(arg),
        Some("vista") => preview(arg.unwrap_or(&current()), a.get(2).map(Path::new)),
        Some(vista::DENTRO) => vista::dentro(arg.context("falta la captura")?, a.get(2).context("falta el registro")?),
        Some("lista") if arg == Some("--json") => {
            println!("{}", list_json());
            Ok(())
        }
        Some("lista") => {
            let c = current();
            for p in list() {
                println!("{} {p}", if p == c { "*" } else { " " });
            }
            Ok(())
        }
        Some("actual") => {
            println!("{}", current());
            Ok(())
        }
        _ => {
            println!("{HELP}");
            Ok(())
        }
    }
}
