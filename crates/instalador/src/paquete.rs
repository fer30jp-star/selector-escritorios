//! Paquete para instalar en otro equipo con KDE Plasma 6, sin datos personales y sin necesidad de Rust.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{bail, Context, Result};

use crate::{exigir, poner, Casa, PROGRAMAS};

const NOMBRE: &str = "selector-escritorios";
/// Lo que se lleva del proyecto; solo lo que está en git.
const LLEVA: [&str; 6] = ["README.md", "LICENSE", "herramientas/icono.svg", "plasmoides", "perfiles", "fuentes"];
const IMAGENES: [&str; 8] = [
    "persona5-take-your-heart", "persona5-phantom-city", "persona3-luna", "persona3-hora-oscura", "persona3-agua", "naruto-konoha", "caelestia-cristal", "caelestia-noche",
];

/// Carpeta de trabajo que se borra sola.
struct Temporal(PathBuf);

impl Drop for Temporal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn crear(f: &Path) -> Result<()> {
    if !f.join("Cargo.toml").is_file() {
        bail!("empaquetar solo funciona desde el proyecto, no desde un paquete");
    }
    let c = Casa::new()?;
    // Sin las rutas (ni el nombre) de quien compila
    let banderas = format!("--remap-path-prefix={}=casa", c.raiz.display());
    exigir(Command::new("cargo").args(["build", "--release", "--target-dir", "target/paquete"]).env("RUSTFLAGS", banderas).current_dir(f))?;
    let hechos = f.join("target/paquete/release");

    let t = Temporal(f.join(format!("target/paquete-{}", std::process::id())));
    let p = t.0.join(NOMBRE);
    for d in ["bin", "imagenes"] {
        fs::create_dir_all(p.join(d))?;
    }
    let o = Command::new("git").args(["ls-files", "-z", "--"]).args(LLEVA).current_dir(f).output().context("no pude ejecutar git")?;
    if !o.status.success() {
        bail!("git ls-files falló: {}", String::from_utf8_lossy(&o.stderr).trim());
    }
    for a in String::from_utf8(o.stdout)?.split('\0').filter(|a| !a.is_empty()) {
        let destino = p.join(a);
        fs::create_dir_all(destino.parent().context("archivo sin carpeta")?)?;
        fs::copy(f.join(a), destino).with_context(|| format!("no pude copiar {a}"))?;
    }
    for b in PROGRAMAS {
        poner(&hechos.join(b), &p.join("bin").join(b), 0o755)?;
    }
    for b in ["instalar", "desinstalar"] {
        poner(&hechos.join("instalador"), &p.join(b), 0o755)?;
    }
    for i in IMAGENES {
        let i = format!("{i}.png");
        fs::copy(c.raiz.join("Pictures/Wallpapers").join(&i), p.join("imagenes").join(&i)).with_context(|| format!("falta el fondo {i}: hazlo con «temas fondos»"))?;
    }
    fs::create_dir_all(f.join("dist"))?;
    let salida = f.join("dist").join(format!("{NOMBRE}.tar.gz"));
    exigir(Command::new("tar").arg("-C").arg(&t.0).args(["--owner=0", "--group=0", "-czf"]).arg(&salida).arg(NOMBRE))?;
    println!("{} ({:.1} MB)", salida.display(), fs::metadata(&salida)?.len() as f64 / 1e6);
    Ok(())
}
