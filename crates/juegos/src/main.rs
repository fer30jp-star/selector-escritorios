//! `juegos lista` imprime en JSON los juegos instalados y sus tiendas; `juegos lanzar <id>` abre uno.
//! `juegos protondb <id>…` dice qué tal van en Linux según ProtonDB (y si Steam los tiene nativos).

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{bail, Context, Result};
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

#[derive(Serialize, Clone)]
struct Game {
    id: String,
    name: String,
    source: &'static str,
    /// Ruta de la carátula, o vacío.
    cover: String,
    /// Nombre de icono del tema (cuando no hay carátula).
    icon: String,
    /// Última vez jugado (segundos Unix; 0 = nunca).
    last: u64,
    #[serde(skip)]
    cmd: Vec<String>,
}

#[derive(Serialize)]
struct Source {
    id: &'static str,
    name: &'static str,
    icon: String,
    count: usize,
}

#[derive(Serialize, Clone)]
struct Launcher {
    id: String,
    name: String,
    icon: String,
    group: &'static str,
    #[serde(skip)]
    cmd: Vec<String>,
}

const SOURCES: &[(&str, &str, &str)] = &[
    ("steam", "Steam", "steam"),
    ("heroic", "Heroic", "com.heroicgameslauncher.hgl"),
    ("epic", "Epic Games", "EpicGamesLauncher"),
    ("lutris", "Lutris", "net.lutris.Lutris"),
    ("prism", "Minecraft", "org.prismlauncher.PrismLauncher"),
    ("roblox", "Roblox", "org.vinegarhq.Sober"),
    ("emuladores", "Emuladores", "org.libretro.RetroArch"),
    ("otros", "Otros", "applications-games"),
];

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").expect("HOME"))
}
fn read(p: &Path) -> String {
    fs::read_to_string(p).unwrap_or_default()
}
fn json(p: &Path) -> Value {
    serde_json::from_str(&read(p)).unwrap_or(Value::Null)
}
fn entries(p: &Path) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path())
}
fn v(args: &[&str]) -> Vec<String> {
    args.iter().map(|s| s.to_string()).collect()
}
fn path_str(p: PathBuf) -> String {
    p.display().to_string()
}

// ---------------------------------------------------------------- Steam

/// Pares "clave" "valor" de un archivo VDF de texto (sin anidar: basta para los manifiestos).
fn vdf_pairs(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|l| {
            let mut parts = vec![];
            let (mut cur, mut inside, mut esc) = (String::new(), false, false);
            for c in l.chars() {
                match c {
                    _ if esc => {
                        cur.push(c);
                        esc = false;
                    }
                    '\\' if inside => esc = true,
                    '"' if inside => {
                        parts.push(std::mem::take(&mut cur));
                        inside = false;
                    }
                    '"' => inside = true,
                    _ if inside => cur.push(c),
                    _ => {}
                }
            }
            match parts.as_slice() {
                [k, v] => Some((k.clone(), v.clone())),
                _ => None,
            }
        })
        .collect()
}

fn is_steam_tool(id: &str, name: &str) -> bool {
    ["Proton ", "Steam Linux Runtime", "Steamworks Common"].iter().any(|p| name.starts_with(p))
        || matches!(id, "228980" | "431960") // redistribuibles y Wallpaper Engine (se usa con Waywallen)
}

/// Busca la imagen en la carpeta del juego o en una subcarpeta (Steam usa ambas formas).
fn steam_cover(root: &Path, id: &str) -> String {
    let dir = root.join("appcache/librarycache").join(id);
    for name in ["library_600x900.jpg", "library_capsule.jpg", "header.jpg", "library_header.jpg"] {
        let direct = dir.join(name);
        if direct.exists() {
            return path_str(direct);
        }
        if let Some(p) = entries(&dir).map(|d| d.join(name)).find(|p| p.exists()) {
            return path_str(p);
        }
    }
    String::new()
}

fn steam() -> Vec<Game> {
    let root = home().join(".local/share/Steam");
    let mut libs: Vec<PathBuf> =
        vdf_pairs(&read(&root.join("steamapps/libraryfolders.vdf"))).into_iter().filter(|(k, _)| k == "path").map(|(_, p)| p.into()).collect();
    libs.push(root.clone());
    let (mut out, mut seen) = (vec![], HashSet::new());
    for f in libs.iter().flat_map(|l| entries(&l.join("steamapps"))).filter(|p| p.extension().is_some_and(|e| e == "acf")) {
        let m: BTreeMap<_, _> = vdf_pairs(&read(&f)).into_iter().rev().map(|(k, v)| (k.to_lowercase(), v)).collect();
        let (Some(id), Some(name)) = (m.get("appid"), m.get("name")) else { continue };
        if is_steam_tool(id, name) || !seen.insert(id.clone()) {
            continue;
        }
        out.push(Game {
            id: format!("steam:{id}"),
            name: name.clone(),
            source: "steam",
            cover: steam_cover(&root, id),
            icon: format!("steam_icon_{id}"),
            last: m.get("lastplayed").and_then(|x| x.parse().ok()).unwrap_or(0),
            cmd: v(&["steam", &format!("steam://rungameid/{id}")]),
        });
    }
    out
}

// ---------------------------------------------------------------- Heroic

fn heroic() -> Vec<Game> {
    let dir = home().join(".config/heroic");
    let mut out = vec![];
    for (file, key, runner) in [
        ("store_cache/legendary_library.json", "library", "legendary"),
        ("store_cache/gog_library.json", "games", "gog"),
        ("store_cache/nile_library.json", "library", "nile"),
        ("sideload_apps/library.json", "games", "sideload"),
    ] {
        for g in json(&dir.join(file))[key].as_array().into_iter().flatten() {
            let (Some(app), Some(title)) = (g["app_name"].as_str(), g["title"].as_str()) else { continue };
            let dlc = g["install"]["is_dlc"].as_bool().unwrap_or(false) || title.starts_with("Contenido de ");
            if !g["is_installed"].as_bool().unwrap_or(false) || dlc {
                continue;
            }
            let cached = |url: &str| {
                let p = dir.join("images-cache").join(format!("{:x}", Sha256::digest(url.as_bytes())));
                p.exists().then(|| path_str(p))
            };
            let cover = ["art_square", "art_cover"]
                .iter()
                .filter_map(|k| g[*k].as_str())
                .flat_map(|u| [format!("{u}?h=400&resize=1&w=300"), u.to_string()])
                .find_map(|u| cached(&u))
                .unwrap_or_default();
            out.push(Game {
                id: format!("heroic:{app}"),
                name: title.into(),
                source: "heroic",
                cover,
                icon: "com.heroicgameslauncher.hgl".into(),
                last: 0,
                cmd: v(&["xdg-open", &format!("heroic://launch?appName={app}&runner={runner}")]),
            });
        }
    }
    out
}

// ---------------------------------------------------------------- Epic Games (cliente nativo de Linux)

/// El cliente añade una línea por cambio: vale la última de cada instalación.
fn epic() -> Vec<Game> {
    let mut last: BTreeMap<String, Value> = BTreeMap::new();
    for l in read(&home().join(".local/share/com.epicgames.eglv2/installations.jsonl")).lines() {
        let Ok(x) = serde_json::from_str::<Value>(l) else { continue };
        if let Some(id) = x["installationId"].as_str() {
            last.insert(id.to_string(), x);
        }
    }
    last.values()
        .filter_map(|x| {
            let (ns, item, app) = (x["namespace"].as_str()?, x["itemId"].as_str()?, x["artifactId"].as_str()?);
            let dir = Path::new(x["dir"].as_str()?);
            // Sin versión aún se está descargando; sin carpeta, se quitó o el disco no está montado.
            if x["version"].as_str().unwrap_or("").is_empty() || !dir.join(".egstore").is_dir() {
                return None;
            }
            Some(Game {
                id: format!("epic:{app}"),
                name: dir.file_name()?.to_string_lossy().into_owned(),
                source: "epic",
                cover: String::new(),
                icon: "EpicGamesLauncher".into(),
                last: 0,
                cmd: v(&["xdg-open", &format!("com.epicgames.launcher://apps/{ns}%3A{item}%3A{app}?action=launch&silent=true")]),
            })
        })
        .collect()
}

// ---------------------------------------------------------------- Lutris / Minecraft

fn lutris() -> Vec<Game> {
    let dir = home().join(".local/share/lutris");
    let db = dir.join("pga.db");
    if !db.exists() {
        return vec![];
    }
    let sql = "select id, slug, coalesce(lastplayed,0), name from games where installed=1";
    let Ok(o) = Command::new("sqlite3").args(["-readonly", "-separator", "\t"]).arg(&db).arg(sql).output() else { return vec![] };
    String::from_utf8_lossy(&o.stdout)
        .lines()
        .filter_map(|l| {
            let mut c = l.splitn(4, '\t');
            let (id, slug, last, name) = (c.next()?, c.next()?, c.next()?, c.next()?);
            let cover = dir.join("coverart").join(format!("{slug}.jpg"));
            Some(Game {
                id: format!("lutris:{id}"),
                name: name.into(),
                source: "lutris",
                cover: if cover.exists() { path_str(cover) } else { String::new() },
                icon: format!("lutris_{slug}"),
                last: last.parse().unwrap_or(0),
                cmd: v(&["lutris", &format!("lutris:rungameid/{id}")]),
            })
        })
        .collect()
}

fn prism() -> Vec<Game> {
    let mut out = vec![];
    for (dir, base) in [
        (".var/app/org.prismlauncher.PrismLauncher/data/PrismLauncher", vec!["flatpak", "run", "org.prismlauncher.PrismLauncher"]),
        (".local/share/PrismLauncher", vec!["prismlauncher"]),
    ] {
        for i in entries(&home().join(dir).join("instances")) {
            let cfg = read(&i.join("instance.cfg"));
            let get = |k: &str| cfg.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix('=')).map(|s| s.trim().to_string());
            let Some(id) = i.file_name().map(|n| n.to_string_lossy().into_owned()).filter(|_| !cfg.is_empty()) else { continue };
            let icon = i.join("minecraft/icon.png");
            let mut cmd = v(&base);
            cmd.extend(v(&["-l", &id]));
            out.push(Game {
                id: format!("prism:{id}"),
                name: format!("Minecraft · {}", get("name").unwrap_or_else(|| id.clone())),
                source: "prism",
                cover: if icon.exists() { path_str(icon) } else { String::new() },
                icon: "org.prismlauncher.PrismLauncher".into(),
                last: get("lastLaunchTime").and_then(|t| t.parse::<u64>().ok()).unwrap_or(0) / 1000,
                cmd,
            });
        }
    }
    out
}

// ---------------------------------------------------------------- accesos directos (.desktop)

struct Entry {
    file: PathBuf,
    id: String,
    name: String,
    icon: String,
    exec: String,
    game: bool,
}

fn desktop_entries() -> Vec<Entry> {
    let (mut out, mut seen) = (vec![], HashSet::new());
    let dirs = [
        home().join(".local/share/applications"),
        home().join(".local/share/flatpak/exports/share/applications"),
        "/var/lib/flatpak/exports/share/applications".into(),
        "/usr/share/applications".into(),
    ];
    for f in dirs.iter().flat_map(|d| entries(d)).filter(|p| p.extension().is_some_and(|e| e == "desktop")) {
        let id = f.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        // Algunos accesos de EmuDeck llevan sangría: se recorta cada línea.
        let mut m = BTreeMap::new();
        let mut main = false;
        for l in read(&f).lines().map(str::trim) {
            if l.starts_with('[') {
                main = l == "[Desktop Entry]";
            } else if let (true, Some((k, val))) = (main, l.split_once('=')) {
                m.entry(k.trim().to_string()).or_insert_with(|| val.trim().to_string());
            }
        }
        let get = |k: &str| m.get(k).cloned().unwrap_or_default();
        if get("Exec").is_empty() || get("NoDisplay") == "true" || get("Hidden") == "true" || !seen.insert(id.clone()) {
            continue;
        }
        let name = m.get("Name[es]").cloned().unwrap_or_else(|| get("Name"));
        out.push(Entry {
            id,
            name: name.trim_end_matches(" AppImage").to_string(),
            icon: get("Icon"),
            exec: get("Exec"),
            game: get("Categories").split(';').any(|c| c == "Game"),
            file: f,
        });
    }
    out
}

const EMULATORS: &[&str] = &[
    "azahar", "cemu", "duckstation", "es-de", "emudeck", "pcsx2", "rpcs3", "ryujinx", "vita3k", "shadps4", "xenia", "xemu", "melonds",
    "dolphin-emu", "retroarch", "ppsspp", "primehack", "mame", "model 2 emulator",
];
/// Categoría «Game» pero no son juegos.
const NOT_GAMES: &[&str] = &[
    "protonplus", "goverlay", "joy2con", "r2modman", "nomm", "heroic", "lutris", "prismlauncher", "epic-games-launcher", "vinegar", "steam",
    "limo",
];

fn desktop_games(es: &[Entry]) -> Vec<Game> {
    es.iter()
        .filter(|e| e.game && !e.exec.contains("steam://"))
        .filter_map(|e| {
            let low = e.id.to_lowercase();
            let source = if low.contains("sober") {
                "roblox"
            } else if EMULATORS.iter().any(|x| low.contains(x)) {
                "emuladores"
            } else if NOT_GAMES.iter().any(|x| low.contains(x)) {
                return None;
            } else {
                "otros"
            };
            Some(Game {
                id: format!("app:{}", e.id),
                name: if source == "roblox" { "Roblox".into() } else { e.name.clone() },
                source,
                cover: String::new(),
                icon: e.icon.clone(),
                last: 0,
                cmd: v(&["kioclient", "exec", &path_str(e.file.clone())]),
            })
        })
        .collect()
}

fn launchers(es: &[Entry]) -> Vec<Launcher> {
    const WANTED: &[(&str, &str, &str)] = &[
        ("steam", "Steam", "Tiendas"),
        ("com.heroicgameslauncher.hgl", "Heroic", "Tiendas"),
        ("epic-games-launcher", "Epic Games", "Tiendas"),
        ("net.lutris.Lutris", "Lutris", "Tiendas"),
        ("org.prismlauncher.PrismLauncher", "Prism Launcher", "Tiendas"),
        ("org.vinegarhq.Sober", "Roblox", "Tiendas"),
        ("Waydroid", "Waydroid", "Tiendas"),
        ("ES-DE", "ES-DE", "Emulación"),
        ("EmuDeck", "EmuDeck", "Emulación"),
        ("org.libretro.RetroArch", "RetroArch", "Emulación"),
        ("RPCS3", "RPCS3", "Emulación"),
        ("PCSX2-QT", "PCSX2", "Emulación"),
        ("DuckStation", "DuckStation", "Emulación"),
        ("org.ppsspp.PPSSPP", "PPSSPP", "Emulación"),
        ("Vita3K", "Vita3K", "Emulación"),
        ("ShadPS4", "ShadPS4", "Emulación"),
        ("org.DolphinEmu.dolphin-emu", "Dolphin", "Emulación"),
        ("Cemu", "Cemu", "Emulación"),
        ("Ryujinx", "Ryujinx", "Emulación"),
        ("Azahar", "Azahar", "Emulación"),
        ("net.kuribo64.melonDS", "melonDS", "Emulación"),
        ("xenia", "Xenia", "Emulación"),
        ("app.xemu.xemu", "xemu", "Emulación"),
        ("com.vysp3r.ProtonPlus", "ProtonPlus", "Herramientas"),
        ("io.github.ebkr.r2modman", "r2modman", "Herramientas"),
        ("io.github.benjamimgois.goverlay", "GOverlay", "Herramientas"),
    ];
    WANTED
        .iter()
        .filter_map(|(id, name, group)| {
            let e = es.iter().find(|e| e.id == *id)?;
            // EmuDeck guarda los emuladores en un disco externo: si no está montado, no se ofrecen.
            let target = e.exec.trim_matches('"').split(['"', ' ']).next().unwrap_or("");
            if target.starts_with('/') && !Path::new(target).exists() {
                return None;
            }
            Some(Launcher { id: format!("launcher:{id}"), name: name.to_string(), icon: e.icon.clone(), group, cmd: v(&["kioclient", "exec", &path_str(e.file.clone())]) })
        })
        .collect()
}

// ---------------------------------------------------------------- historial propio

fn history_file() -> PathBuf {
    home().join(".local/state/juegos/historial.json")
}

fn all(es: &[Entry]) -> Vec<Game> {
    let mut g = steam();
    g.extend(heroic());
    g.extend(epic());
    g.extend(lutris());
    g.extend(prism());
    g.extend(desktop_games(es));
    // Emuladores cuyo programa está en un disco sin montar.
    g.retain(|x| {
        let Some(e) = x.id.strip_prefix("app:").and_then(|id| es.iter().find(|e| e.id == id)) else { return true };
        let t = e.exec.trim_matches('"').split(['"', ' ']).next().unwrap_or("");
        !t.starts_with('/') || Path::new(t).exists()
    });
    let h = json(&history_file());
    for x in &mut g {
        x.last = x.last.max(h[&x.id].as_u64().unwrap_or(0));
    }
    g.sort_by_key(|x| x.name.to_lowercase());
    g
}

// ---------------------------------------------------------------- ProtonDB

/// Tiendas cuyos juegos suelen ser de Windows: las demás (Minecraft, Roblox, emuladores…) no se consultan.
const CON_PROTON: &[&str] = &["steam", "heroic", "epic", "lutris"];
const HORA: u64 = 3600;

fn protondb_file() -> PathBuf {
    home().join(".cache/escritorios/protondb.json")
}
fn ahora() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Descarga un JSON con curl. `Err` si no hay red; `Ok(None)` si la página no existe (404 y compañía).
fn bajar(url: &str) -> Result<Option<Value>> {
    let o = Command::new("curl")
        .args(["-sSL", "--max-time", "8", "-A", "selector-escritorios", "-w", "\n%{http_code}", url])
        .output()
        .context("no pude ejecutar curl")?;
    let s = String::from_utf8_lossy(&o.stdout);
    let (cuerpo, codigo) = s.trim_end().rsplit_once('\n').unwrap_or(("", s.trim()));
    match codigo.parse::<u16>().unwrap_or(0) {
        0 => bail!("sin conexión"),
        200 => Ok(serde_json::from_str(cuerpo).ok()),
        c if c >= 500 || c == 429 => bail!("el servidor respondió {c}"),
        _ => Ok(None),
    }
}

fn por_ciento(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}
/// Nombre reducido a letras y números, para comparar «DOOM Eternal™» con «Doom Eternal».
fn simple(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// Busca en la tienda de Steam el juego con ese nombre; solo vale si el nombre coincide.
fn appid_por_nombre(nombre: &str) -> Result<Option<String>> {
    let url = format!("https://store.steampowered.com/api/storesearch/?term={}&l=english&cc=US", por_ciento(nombre));
    let Some(v) = bajar(&url)? else { return Ok(None) };
    let buscado = simple(nombre);
    Ok(v["items"].as_array().into_iter().flatten().find(|i| simple(i["name"].as_str().unwrap_or("")) == buscado).map(|i| valor(&i["id"])))
}
fn valor(v: &Value) -> String {
    v.as_str().map(String::from).unwrap_or_else(|| v.to_string())
}

/// Nota de ProtonDB y si Steam lo publica para Linux.
fn consultar(appid: &str) -> Result<Value> {
    let s = bajar(&format!("https://www.protondb.com/api/v1/reports/summaries/{appid}.json"))?.unwrap_or(Value::Null);
    let nativo = bajar(&format!("https://store.steampowered.com/api/appdetails?appids={appid}&filters=platforms"))
        .ok()
        .flatten()
        .and_then(|v| v[appid]["data"]["platforms"]["linux"].as_bool())
        .unwrap_or(false);
    Ok(serde_json::json!({
        "appid": appid,
        "tier": s["tier"].as_str().unwrap_or(""),
        "trending": s["trendingTier"].as_str().unwrap_or(""),
        "score": s["score"].as_f64().unwrap_or(0.0),
        "total": s["total"].as_u64().unwrap_or(0),
        "confianza": s["confidence"].as_str().unwrap_or(""),
        "nativo": nativo,
        "t": ahora(),
    }))
}

/// Lo guardado sirve 3 días; si ni siquiera se encontró el juego en Steam, una semana.
fn vigente(c: &Value) -> bool {
    let vida = if c["appid"].as_str().unwrap_or("").is_empty() { 7 * 24 * HORA } else { 3 * 24 * HORA };
    ahora().saturating_sub(c["t"].as_u64().unwrap_or(0)) < vida
}

fn protondb(ids: &[String]) -> Result<()> {
    let games = all(&desktop_entries());
    let mut cache = json(&protondb_file());
    if !cache.is_object() {
        cache = Value::Object(Default::default());
    }
    let mut out = serde_json::Map::new();
    let mut cambios = false;
    for id in ids {
        if cache.get(id).is_some_and(vigente) {
            out.insert(id.clone(), cache[id].clone());
            continue;
        }
        let Some(g) = games.iter().find(|g| &g.id == id) else { continue };
        if !CON_PROTON.contains(&g.source) {
            continue;
        }
        let appid = match id.strip_prefix("steam:") {
            Some(a) => Some(a.to_string()),
            None => match appid_por_nombre(&g.name) {
                Ok(a) => a,
                Err(e) => {
                    eprintln!("{id}: {e:#}");
                    continue;
                }
            },
        };
        let r = match appid {
            Some(a) => match consultar(&a) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("{id}: {e:#}");
                    continue;
                }
            },
            None => serde_json::json!({ "appid": "", "tier": "", "t": ahora() }),
        };
        cache[id] = r.clone();
        out.insert(id.clone(), r);
        cambios = true;
    }
    if cambios {
        fs::create_dir_all(protondb_file().parent().unwrap())?;
        fs::write(protondb_file(), serde_json::to_string(&cache)?)?;
    }
    println!("{}", Value::Object(out));
    Ok(())
}

fn launch(id: &str) -> Result<()> {
    let es = desktop_entries();
    let cmd = if id.starts_with("launcher:") {
        launchers(&es).into_iter().find(|l| l.id == id).map(|l| l.cmd)
    } else {
        all(&es).into_iter().find(|g| g.id == id).map(|g| g.cmd)
    }
    .with_context(|| format!("no encuentro «{id}»"))?;
    // Fuera del grupo de plasmashell: si no, al cambiar de escritorio se cerraría el juego.
    let ok = Command::new("systemd-run").args(["--user", "--collect", "--quiet", "--expand-environment=no", "--"]).args(&cmd).status()?.success();
    if !ok {
        bail!("no se pudo abrir «{id}»");
    }
    if !id.starts_with("launcher:") {
        let mut h = json(&history_file());
        if !h.is_object() {
            h = Value::Object(Default::default());
        }
        h[id] = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs().into();
        fs::create_dir_all(history_file().parent().unwrap())?;
        fs::write(history_file(), serde_json::to_string(&h)?)?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.first().map(String::as_str) {
        Some("lista") => {
            let es = desktop_entries();
            let games = all(&es);
            let sources: Vec<Source> = SOURCES
                .iter()
                .map(|(id, name, icon)| Source { id, name, icon: icon.to_string(), count: games.iter().filter(|g| g.source == *id).count() })
                // Epic se muestra aunque no liste juegos: sirve para abrir su launcher.
                .filter(|s| s.count > 0 || (s.id == "epic" && es.iter().any(|e| e.id == "epic-games-launcher")))
                .collect();
            // lo que ya se sabe de ProtonDB viaja con la lista (sin tocar la red)
            let cache = json(&protondb_file());
            let mut games = serde_json::to_value(&games)?;
            for g in games.as_array_mut().into_iter().flatten() {
                if let Some(c) = g["id"].as_str().and_then(|id| cache.get(id)).filter(|c| !c["appid"].as_str().unwrap_or("").is_empty()) {
                    g["proton"] = c.clone();
                }
            }
            println!("{}", serde_json::json!({ "games": games, "sources": sources, "launchers": launchers(&es) }));
            Ok(())
        }
        Some("lanzar") => launch(a.get(1).context("falta el id")?),
        Some("protondb") if a.len() > 1 => protondb(&a[1..]),
        _ => {
            println!("Uso: juegos lista | juegos lanzar <id> | juegos protondb <id>…");
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vdf() {
        let t = "\"AppState\"\n{\n\t\"appid\"\t\t\"42\"\n\t\"name\"\t\t\"Di \\\"hola\\\"\"\n}";
        assert_eq!(vdf_pairs(t), [("appid".into(), "42".into()), ("name".into(), "Di \"hola\"".into())]);
    }

    #[test]
    fn nombres_y_urls() {
        assert_eq!(simple("DOOM Eternal™"), "doometernal");
        assert_eq!(simple("Hollow Knight: Silksong"), simple("Hollow Knight Silksong"));
        assert_eq!(por_ciento("Half-Life 2: Ep"), "Half-Life%202%3A%20Ep");
    }

    #[test]
    fn caducidad() {
        assert!(vigente(&serde_json::json!({ "appid": "1", "t": ahora() - 3600 })));
        assert!(!vigente(&serde_json::json!({ "appid": "1", "t": ahora() - 4 * 86400 })));
        assert!(vigente(&serde_json::json!({ "appid": "", "t": ahora() - 4 * 86400 })));
    }

    #[test]
    fn herramientas_de_steam() {
        assert!(is_steam_tool("1", "Proton 10.0"));
        assert!(is_steam_tool("228980", "x"));
        assert!(!is_steam_tool("400", "Portal"));
    }
}
