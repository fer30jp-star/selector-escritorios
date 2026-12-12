//! Repite las órdenes grabadas con los guiones originales de Python (`rust/app-cases`) en un HOME de pruebas
//! y exige la misma salida, el mismo código y la misma huella de cada archivo que dejan.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Read;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

use sha2::{Digest, Sha256};

const FONDOS: [&str; 8] = [
    "persona5-animado", "persona5-take-your-heart", "persona3-animado", "persona3-luna", "naruto-luna", "naruto-konoha", "caelestia-cristal", "caelestia-noche",
];
const PANELES: &str = "plasma-org.kde.plasma.desktop-appletsrc";
/// Perfil «original» inventado: lo mínimo que espera la creación de persona5.
const ORIGINAL: &str = include_str!("original.appletsrc");

struct Casa(PathBuf);

impl Drop for Casa {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn raiz() -> PathBuf {
    fs::canonicalize(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")).unwrap()
}

impl Casa {
    fn new(caso: &str, escritorio: &Path) -> Self {
        let h = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{caso}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&h);
        let c = Casa(h);
        for d in [".local/bin", ".icons", "Pictures/Wallpapers", ".local/share/fonts"] {
            fs::create_dir_all(c.0.join(d)).unwrap();
        }
        for f in fs::read_dir(raiz().join("fuentes")).unwrap().flatten() {
            fs::copy(f.path(), c.0.join(".local/share/fonts").join(f.file_name())).unwrap();
        }
        let lista: Vec<_> = FONDOS.iter().enumerate().map(|(i, n)| format!(r#"{{"name": "{n}", "id": {}, "type": "video"}}"#, i + 10)).collect();
        let wwrs = c.0.join(".local/bin/wwrs");
        fs::write(&wwrs, format!("#!/bin/sh\ncase \"$1\" in\ndisplays) echo '[{{\"key\": \"DP-2\"}}, {{\"key\": \"DP-1\"}}]';;\n*) cat <<F\n[{}]\nF\nesac\n", lista.join(", "))).unwrap();
        fs::set_permissions(&wwrs, fs::Permissions::from_mode(0o755)).unwrap();
        c.perfil("original", PANELES, ORIGINAL);
        c.perfil("original", "plasmashellrc", "[PlasmaViews][Panel 2]\nfloating=0\n\n[PlasmaViews][Panel 2][Defaults]\nthickness=44\n");
        c.perfil("original", "kdeglobals", "[Colors:View]\nBackgroundNormal=1,2,3\n\n[General]\nAccentColor=1,1,1\nColorScheme=Ñandú\n\n[WM]\nactiveFont=x\n");
        c.actual("original\n");
        let publico = raiz().join("perfiles/persona5.escritorio");
        let o = c.correr(escritorio, &["importar", publico.to_str().unwrap()]);
        assert!(o.status.success(), "no pude importar persona5: {}", String::from_utf8_lossy(&o.stderr));
        // `importar` quita p5.waywallen si no hay Waywallen: se repone, y se añaden el clima, el gato y lanzadores
        let v: serde_json::Value = serde_json::from_str(&fs::read_to_string(publico).unwrap()).unwrap();
        let mut t = v["archivos"][PANELES].as_str().unwrap().to_string();
        for (c, n, p) in [
            (127, 901, "Small.Weather.Plasma6"), (127, 902, "org.kde.plasma.catwalk"), (128, 903, "org.kde.plasma.icon"),
            (432, 904, "org.kde.plasma.icon"), (432, 905, "org.ejemplo.otro"),
        ] {
            t += &format!("\n[Containments][{c}][Applets][{n}]\nimmutability=1\nplugin={p}\n");
        }
        t += "\n[Containments][128][Applets][903][Configuration]\nurl=file:///usr/share/applications/org.kde.konsole.desktop\n";
        c.perfil("persona5", PANELES, &t);
        c
    }

    fn perfil(&self, nombre: &str, archivo: &str, texto: &str) {
        let d = self.0.join(".local/share/escritorios").join(nombre).join("archivos");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join(archivo), texto).unwrap();
    }

    fn actual(&self, nombre: &str) {
        fs::write(self.0.join(".local/share/escritorios/actual"), nombre).unwrap();
    }

    fn correr(&self, programa: &Path, args: &[&str]) -> Output {
        Command::new(programa)
            .args(args.iter().map(|a| a.replace('~', self.0.to_str().unwrap())))
            .env("HOME", &self.0)
            .env("XDG_DATA_HOME", self.0.join(".local/share"))
            .env("XDG_CACHE_HOME", self.0.join(".cache"))
            .env("XDG_CONFIG_HOME", self.0.join(".config"))
            .current_dir(&self.0)
            .output()
            .unwrap()
    }

    fn arbol(&self) -> BTreeMap<String, String> {
        let (mut r, mut faltan) = (BTreeMap::new(), vec![self.0.clone()]);
        while let Some(d) = faltan.pop() {
            for e in fs::read_dir(d).unwrap().flatten() {
                let (p, nombre) = (e.path(), e.file_name());
                if e.file_type().unwrap().is_dir() {
                    if nombre != "fonts" && nombre != ".cache" {
                        faltan.push(p);
                    }
                } else {
                    r.insert(p.strip_prefix(&self.0).unwrap().to_str().unwrap().to_string(), self.huella(&p));
                }
            }
        }
        r
    }

    fn huella(&self, p: &Path) -> String {
        let casa = self.0.to_str().unwrap();
        if let Ok(a) = fs::read_link(p) {
            return format!("enlace {}", a.to_str().unwrap().replace(casa, "~"));
        }
        let mut b = fs::read(p).unwrap();
        if p.extension().is_some_and(|e| e == "svgz") {
            let mut t = vec![];
            flate2::read::GzDecoder::new(&b[..]).read_to_end(&mut t).unwrap();
            b = t;
        }
        let (mut limpio, mut i) = (Vec::with_capacity(b.len()), 0);
        while i < b.len() {
            if b[i..].starts_with(casa.as_bytes()) {
                limpio.push(b'~');
                i += casa.len();
            } else {
                limpio.push(b[i]);
                i += 1;
            }
        }
        Sha256::digest(&limpio)[..12].iter().map(|x| format!("{x:02x}")).collect()
    }
}

/// Devuelve en qué se diferencia de lo grabado, si algo cambia.
fn comprobar(nombre: &str, args: &[&str], escritorio: &Path) -> Result<(), String> {
    let temas = Path::new(env!("CARGO_BIN_EXE_temas"));
    let c = Casa::new(nombre, escritorio);
    let previa = |a: &[&str]| assert!(c.correr(temas, a).status.success(), "{nombre}: falló la preparación {a:?}");
    if args.contains(&"+tema") {
        previa(&["generar", args[1]]); // el perfil toma los colores del tema ya instalado
    }
    if args.contains(&"+en-uso") {
        c.actual(args[1]);
    }
    if args.contains(&"+fuera") {
        c.actual("otro");
    }
    if ["barra-apps", "integrar"].contains(&args[0]) && args[1] == "caelestia" {
        previa(&["generar", "caelestia"]);
        previa(&["perfil", "caelestia"]);
    }
    let orden: Vec<&str> = args.iter().copied().filter(|a| !a.starts_with('+')).collect();
    let antes = c.arbol();
    let o = c.correr(temas, &orden);
    let ahora = c.arbol();
    let casa = c.0.to_str().unwrap();
    let mut salida = String::from_utf8(o.stdout).unwrap().replace(casa, "~");
    for p in antes.keys().chain(ahora.keys()).collect::<BTreeSet<_>>() {
        if antes.get(p) != ahora.get(p) {
            salida += &format!("{} {p}\n", ahora.get(p).map_or("BORRADO", String::as_str));
        }
    }
    let errores = String::from_utf8(o.stderr).unwrap().replace(casa, "~");
    let casos = raiz().join("rust/app-cases");
    let grabado = |ext: &str| fs::read_to_string(casos.join(format!("{nombre}.{ext}"))).unwrap_or_default();
    let codigo = grabado("toml").lines().find_map(|l| l.strip_prefix("status.code = ")?.parse().ok()).unwrap_or(0);
    let mut mal = String::new();
    if o.status.code() != Some(codigo) {
        mal += &format!("código {:?}, se esperaba {codigo}\n", o.status.code());
    }
    for (que, hay, quiero) in [("salida", salida, grabado("stdout")), ("errores", errores, grabado("stderr"))] {
        if hay.trim_end() != quiero.trim_end() {
            let (a, b): (BTreeSet<_>, BTreeSet<_>) = (hay.lines().collect(), quiero.lines().collect());
            mal += &format!("{que}: sobra {:?}, falta {:?}\n", a.difference(&b).take(4).collect::<Vec<_>>(), b.difference(&a).take(4).collect::<Vec<_>>());
        }
    }
    if mal.is_empty() { Ok(()) } else { Err(format!("{nombre}: {mal}")) }
}

#[test]
fn igual_que_el_python_original() {
    let exe = Path::new(env!("CARGO_BIN_EXE_temas"));
    let mut cargo = Command::new(env!("CARGO"));
    cargo.args(["build", "-q", "-p", "escritorio"]).current_dir(raiz());
    if exe.parent().unwrap().ends_with("release") {
        cargo.arg("--release");
    }
    assert!(cargo.status().unwrap().success());
    let escritorio = exe.with_file_name("escritorio");

    let lista = fs::read_to_string(raiz().join("rust/pruebas/casos.jsonl")).unwrap();
    let casos: Vec<serde_json::Value> = lista.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(casos.len(), 21);
    let (turno, mal) = (AtomicUsize::new(0), std::sync::Mutex::new(vec![]));
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                while let Some(c) = casos.get(turno.fetch_add(1, Ordering::Relaxed)) {
                    let args: Vec<&str> = c["args"].as_array().unwrap().iter().map(|a| a.as_str().unwrap()).collect();
                    if let Err(e) = comprobar(c["name"].as_str().unwrap(), &args, &escritorio) {
                        mal.lock().unwrap().push(e);
                    }
                }
            });
        }
    });
    let mal = mal.into_inner().unwrap();
    assert!(mal.is_empty(), "{} de {} casos distintos:\n{}", mal.len(), casos.len(), mal.join("\n"));
}
