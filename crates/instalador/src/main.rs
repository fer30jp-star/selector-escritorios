//! Instala, quita y empaqueta el selector. No necesita sudo.
//!
//! En el paquete se llama `instalar` y `desinstalar`; en el proyecto se usa con `cargo instalar`, etc.

mod paquete;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{bail, Context, Result};

const PROGRAMAS: [&str; 5] = ["escritorio", "juegos", "sonido", "temas", "selector-escritorios"];
const PERFILES: [&str; 6] = ["persona5", "persona3", "naruto", "caelestia", "caelestia-oscuro", "marvel"];
/// Prefijos de los widgets propios.
const WIDGETS: [&str; 6] = ["p5.", "p3.", "nar.", "esc.", "cae.", "mar."];

const AYUDA: &str = "Uso: instalador <orden>

  instalar      compila (si hace falta) e instala el selector, los widgets y los temas; no cambia tu escritorio
  desinstalar   quita la aplicación y sus widgets; los escritorios guardados no se borran
  empaquetar    crea dist/selector-escritorios.tar.gz para otro equipo, sin datos personales";

/// Carpetas del usuario que se usan.
struct Casa {
    raiz: PathBuf,
    programas: PathBuf,
    menu: PathBuf,
    perfiles: PathBuf,
    letras: PathBuf,
}

impl Casa {
    fn new() -> Result<Self> {
        let raiz = PathBuf::from(std::env::var_os("HOME").filter(|h| !h.is_empty()).context("falta la variable HOME")?);
        let datos = raiz.join(".local/share");
        Ok(Casa {
            programas: raiz.join(".local/bin"),
            menu: datos.join("applications"),
            perfiles: datos.join("escritorios"),
            letras: datos.join("fonts/SelectorEscritorios"),
            raiz,
        })
    }
}

/// Carpeta del proyecto o del paquete: la primera con `perfiles` y `plasmoides`, subiendo desde el programa.
fn fuente() -> Result<PathBuf> {
    let exe = fs::canonicalize(std::env::current_exe()?)?;
    let aqui = std::env::current_dir().unwrap_or_default();
    exe.ancestors()
        .skip(1)
        .chain(aqui.ancestors())
        .find(|d| d.join("perfiles").is_dir() && d.join("plasmoides").is_dir())
        .map(Path::to_path_buf)
        .context("no encuentro los archivos del selector: ejecútalo desde su carpeta")
}

fn hay(programa: &str) -> bool {
    let ejecutable = |p: PathBuf| p.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0);
    std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).any(|d| ejecutable(d.join(programa)))
}

/// Ejecuta y exige que salga bien.
fn exigir(c: &mut Command) -> Result<()> {
    let nombre = c.get_program().to_string_lossy().into_owned();
    let s = c.status().with_context(|| format!("no pude ejecutar {nombre}"))?;
    if !s.success() {
        bail!("{nombre} falló ({s})");
    }
    Ok(())
}

/// Ejecuta sin mostrar nada; dice si salió bien.
fn callado(c: &mut Command) -> bool {
    c.stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
}

fn archivos(d: &Path) -> Result<Vec<PathBuf>> {
    let mut v = fs::read_dir(d).with_context(|| format!("no pude leer {}", d.display()))?.map(|e| Ok(e?.path())).collect::<Result<Vec<_>>>()?;
    v.sort();
    Ok(v)
}

/// Copia con esos permisos y la pone en su sitio de golpe, aunque el programa esté en marcha.
fn poner(de: &Path, a: &Path, modo: u32) -> Result<()> {
    let nombre = a.file_name().context("destino sin nombre")?.to_string_lossy();
    let nuevo = a.with_file_name(format!(".{nombre}.nuevo"));
    fs::copy(de, &nuevo).with_context(|| format!("no pude copiar {}", de.display()))?;
    fs::set_permissions(&nuevo, fs::Permissions::from_mode(modo))?;
    fs::rename(&nuevo, a).with_context(|| format!("no pude escribir {}", a.display()))
}

// ---------------------------------------------------------------- instalar

fn instalar() -> Result<()> {
    let (f, c) = (fuente()?, Casa::new()?);
    let hechos = f.join("bin").is_dir(); // el paquete trae los programas hechos
    let mut falta: Vec<&str> = ["plasmashell", "kpackagetool6", "python3", "qdbus"].into_iter().filter(|p| !hay(p)).collect();
    if !hechos && !hay("cargo") {
        falta.push("cargo");
    }
    if !falta.is_empty() {
        bail!("Falta instalar: {}", falta.join(" "));
    }
    let listos = if hechos {
        f.join("bin")
    } else {
        exigir(Command::new("cargo").args(["build", "--release"]).current_dir(&f))?;
        f.join("target/release")
    };
    let fondos = c.raiz.join("Pictures/Wallpapers");
    for d in [&c.programas, &c.menu, &c.perfiles, &c.letras, &fondos] {
        fs::create_dir_all(d).with_context(|| format!("no pude crear {}", d.display()))?;
    }
    letras(&f, &c)?;
    if f.join("imagenes").is_dir() {
        for i in archivos(&f.join("imagenes"))? {
            let a = fondos.join(i.file_name().context("imagen sin nombre")?);
            if !a.exists() {
                fs::copy(&i, a)?;
            }
        }
    }
    for p in PROGRAMAS {
        poner(&listos.join(p), &c.programas.join(p), 0o755)?;
    }
    widgets(&f.join("plasmoides"))?;

    poner(&f.join("herramientas/icono.svg"), &c.perfiles.join("icono.svg"), 0o644)?;
    entrada(&c, "selector-escritorios", "Selector de escritorios", "Elige entre tus escritorios", "selector-escritorios", "Meta+Alt+E")?;
    entrada(&c, "escritorio-alternar", "Escritorio anterior", "Vuelve al último escritorio usado", "escritorio alternar", "Meta+Alt+5")?;
    callado(&mut Command::new("kbuildsycoca6"));
    let escritorio = c.programas.join("escritorio");
    if !c.perfiles.join("original").is_dir() {
        // tu escritorio de siempre, por si quieres volver
        exigir(Command::new(&escritorio).args(["guardar", "original"]))?;
    }
    exigir(Command::new(c.programas.join("temas")).args(["generar", "todos"]))?;
    // los fondos de los héroes se dibujan aquí mismo (unos segundos); los que ya estén no se repiten
    exigir(Command::new(c.programas.join("temas")).args(["fondos", "marvel"]))?;
    for p in PERFILES {
        if !c.perfiles.join(p).is_dir() {
            exigir(Command::new(&escritorio).arg("importar").arg(f.join(format!("perfiles/{p}.escritorio"))))?;
        }
    }
    println!("Listo. Abre «Selector de escritorios» en el menú, o pulsa Meta+Alt+E.");
    Ok(())
}

/// Genera los widgets, les copia las piezas comunes y los instala o actualiza.
fn widgets(d: &Path) -> Result<()> {
    // Los generadores desaparecen cuando los widgets dejen de ser QML (etapa 4)
    for g in ["derivar.py", "widgets.py"] {
        exigir(Command::new("python3").arg(g).current_dir(d))?;
    }
    for t in ["p5", "p3", "nar", "cae", "mar"] {
        let pantalla = "contents/ui/JuegosPantalla.qml";
        fs::copy(d.join(format!("{t}.juegos")).join(pantalla), d.join(format!("{t}.menu")).join(pantalla)).with_context(|| format!("no pude completar {t}.menu"))?;
    }
    let todos = archivos(d)?;
    for prefijo in WIDGETS {
        for p in todos.iter().filter(|p| p.join("metadata.json").is_file()) {
            let nombre = p.file_name().unwrap_or_default().to_string_lossy();
            if !nombre.starts_with(prefijo) {
                continue;
            }
            // primero lo común a todos y después lo de su estética, que puede sustituirlo
            for comun in ["comun".to_string(), format!("comun-{}", prefijo.trim_end_matches('.'))] {
                let de = d.join(&comun);
                if !de.is_dir() {
                    continue;
                }
                for a in archivos(&de)?.into_iter().filter(|a| a.is_file() && (["comun-cae", "comun-mar"].contains(&comun.as_str()) || a.extension().is_some_and(|e| e == "qml"))) {
                    fs::copy(&a, p.join("contents/ui").join(a.file_name().context("pieza sin nombre")?)).with_context(|| format!("no pude completar {nombre}"))?;
                }
            }
            let orden = |accion: &str| {
                let mut c = Command::new("kpackagetool6");
                c.args(["-t", "Plasma/Applet", accion, &*nombre]).current_dir(d);
                c
            };
            if !callado(&mut orden("-u")) {
                exigir(&mut orden("-i"))?;
            }
        }
    }
    Ok(())
}

/// Copia las letras que el sistema aún no tenga.
fn letras(f: &Path, c: &Casa) -> Result<()> {
    let o = Command::new("fc-list").output().context("no pude ejecutar fc-list")?;
    let puestas = String::from_utf8_lossy(&o.stdout).into_owned();
    for t in archivos(&f.join("fuentes"))?.into_iter().filter(|t| t.extension().is_some_and(|e| e == "ttf")) {
        let nombre = t.file_name().context("letra sin nombre")?;
        if !puestas.contains(&format!("/{}:", nombre.to_string_lossy())) {
            fs::copy(&t, c.letras.join(nombre))?;
        }
    }
    callado(Command::new("fc-cache").arg("-f"));
    Ok(())
}

/// Entrada del menú de aplicaciones, con su atajo.
fn entrada(c: &Casa, archivo: &str, nombre: &str, comentario: &str, orden: &str, atajo: &str) -> Result<()> {
    let t = format!(
        "[Desktop Entry]
Type=Application
Name={nombre}
Comment={comentario}
Exec={}/{orden}
Icon={}/icono.svg
Categories=Utility;Settings;
Keywords=escritorio;tema;persona;persona3;naruto;caelestia;marvel;heroe;
Terminal=false
StartupNotify=false
X-KDE-Shortcuts={atajo}
",
        c.programas.display(),
        c.perfiles.display()
    );
    let p = c.menu.join(format!("{archivo}.desktop"));
    fs::write(&p, t).with_context(|| format!("no pude escribir {}", p.display()))
}

// ---------------------------------------------------------------- desinstalar

fn desinstalar() -> Result<()> {
    let c = Casa::new()?;
    let o = Command::new(c.programas.join("escritorio")).arg("actual").output();
    if !o.is_ok_and(|o| String::from_utf8_lossy(&o.stdout).trim() == "original") {
        bail!("Primero entra al escritorio «original»: escritorio usar original");
    }
    for p in archivos(&c.raiz.join(".local/share/plasma/plasmoids")).unwrap_or_default() {
        let nombre = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
        // solo los nuestros: otro autor puede usar el mismo prefijo
        let nuestro = fs::read_to_string(p.join("metadata.json")).is_ok_and(|t| t.contains("Selector de escritorios"));
        if nuestro && WIDGETS.iter().any(|w| nombre.starts_with(w)) && !callado(Command::new("kpackagetool6").args(["-t", "Plasma/Applet", "-r", &nombre])) {
            eprintln!("Aviso: no pude quitar el widget {nombre}");
        }
    }
    let menus = ["selector-escritorios", "escritorio-alternar"].map(|m| c.menu.join(format!("{m}.desktop")));
    for p in PROGRAMAS.iter().map(|p| c.programas.join(p)).chain(menus) {
        if p.symlink_metadata().is_ok() {
            fs::remove_file(&p).with_context(|| format!("no pude quitar {}", p.display()))?;
        }
    }
    if c.letras.is_dir() {
        fs::remove_dir_all(&c.letras)?;
    }
    println!("Quitado. Tus escritorios guardados siguen en {}", c.perfiles.display());
    Ok(())
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    // en el paquete, la orden es el propio nombre del programa
    let nombre = a.first().and_then(|p| Path::new(p).file_name()).unwrap_or_default().to_string_lossy().into_owned();
    let orden = if ["instalar", "desinstalar"].contains(&nombre.as_str()) { Some(nombre) } else { a.get(1).cloned() };
    let r = match orden.as_deref() {
        Some("instalar") => instalar(),
        Some("desinstalar") => desinstalar(),
        Some("empaquetar") => fuente().and_then(|f| paquete::crear(&f)),
        _ => {
            println!("{AYUDA}");
            Ok(())
        }
    };
    if let Err(e) = r {
        eprintln!("{e:#}");
        std::process::exit(1);
    }
}
