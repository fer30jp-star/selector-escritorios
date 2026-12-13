//! Captura un perfil en una sesión virtual, sin tocar el escritorio real ni mostrar tus ventanas.

use std::fs;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::Duration;

use anyhow::{bail, Context, Result};

use crate::ini::Ini;
use crate::{config, copy_dir, read, run, WHOLE};

/// Orden interna: lo que se ejecuta dentro de la sesión virtual.
pub const DENTRO: &str = "--dentro-de-la-vista";

/// Carpeta privada que se borra sola.
struct Temporal(PathBuf);

impl Temporal {
    fn new() -> Result<Self> {
        let d = std::env::temp_dir().join(format!("vista-escritorio-{}", std::process::id()));
        // falla si ya existe: nadie puede dejarla preparada antes
        fs::DirBuilder::new().mode(0o700).create(&d).with_context(|| format!("crear {}", d.display()))?;
        Ok(Temporal(d))
    }
}

impl Drop for Temporal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Deja la captura del perfil guardado en `dir` en el archivo `out`; `fondo` es la imagen de detrás.
pub fn capturar(dir: &Path, out: &Path, fondo: Option<&str>) -> Result<()> {
    let t = Temporal::new()?;
    let t = &t.0;
    copy_dir(&dir.join("archivos"), t)?;
    for f in ["kdedefaults", "menus", "kactivitymanagerdrc", "konsolerc"] {
        let de = config().join(f);
        if de.is_dir() {
            copy_dir(&de, &t.join(f))?;
        } else if de.is_file() {
            fs::copy(de, t.join(f))?;
        }
    }
    let paneles = t.join(WHOLE[0]);
    let texto = sin_waywallen(&read(&paneles));
    fs::write(&paneles, fondo.map_or(texto.clone(), |f| con_fondo(&texto, f)))?;
    let kwin = t.join("kwinrc");
    fs::write(&kwin, read(&kwin).lines().map(|l| l.strip_prefix("Active=true").map_or(l.to_string(), |r| format!("Active=false{r}")) + "\n").collect::<String>())?;

    let registro = t.join("registro");
    let comillas = |p: &Path| format!("\"{}\"", p.display());
    let dentro = format!("{} {DENTRO} {} {}", comillas(&std::env::current_exe()?), comillas(out), comillas(&registro));
    let _ = fs::remove_file(out);
    Command::new("timeout")
        .args(["70", "dbus-run-session", "--", "kwin_wayland", "--virtual", "--width", "1920", "--height", "1080", "--no-lockscreen"])
        .args(["--socket", &format!("wayland-vista-{}", std::process::id()), "--exit-with-session", &dentro])
        .env("XDG_CONFIG_HOME", t)
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("DISPLAY")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .context("ejecutar kwin_wayland")?;
    // errores de los widgets propios, para verlos al probarlos a mano
    for l in read(&registro).lines().filter(|l| ["p5.", "p3.", "nar.", "esc.", "cae.", "mar."].iter().any(|w| l.contains(&format!("plasmoids/{w}")))) {
        eprintln!("{l}");
    }
    if !out.metadata().is_ok_and(|m| m.len() > 0) {
        bail!("la sesión virtual no dejó ninguna captura");
    }
    Ok(())
}

/// Dentro de la sesión virtual: abre Plasma, espera a que se dibuje y lo fotografía.
pub fn dentro(out: &str, registro: &str) -> Result<()> {
    for (k, v) in [("QT_FORCE_STDERR_LOGGING", "1"), ("XDG_CURRENT_DESKTOP", "KDE"), ("QT_QPA_PLATFORM", "wayland")] {
        std::env::set_var(k, v);
    }
    run("dbus-update-activation-environment", &["WAYLAND_DISPLAY", "DISPLAY", "QT_QPA_PLATFORM", "XDG_CONFIG_HOME", "XDG_CURRENT_DESKTOP"]);
    let r = fs::File::create(registro)?;
    Command::new("plasmashell").arg("--no-respawn").stdout(r.try_clone()?).stderr(r).spawn().context("abrir plasmashell")?;
    sleep(Duration::from_secs(9));
    let ok = run("spectacle", &["-b", "-n", "-f", "-o", out]);
    sleep(Duration::from_secs(2));
    if !ok {
        bail!("spectacle no pudo hacer la captura");
    }
    Ok(())
}

fn sin_waywallen(t: &str) -> String {
    t.lines().map(|l| l.strip_suffix("=org.waywallen.kde").map_or(l.to_string(), |r| format!("{r}=org.kde.image")) + "\n").collect()
}

/// Pone esa imagen en todos los escritorios (no en los paneles).
fn con_fondo(t: &str, imagen: &str) -> String {
    let mut i = Ini::parse(t);
    let escritorios: Vec<String> = i
        .sections
        .iter()
        .filter(|(h, ls)| {
            let numero = h.strip_prefix("[Containments][").and_then(|h| h.strip_suffix(']'));
            numero.is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit())) && ls.iter().any(|l| l.starts_with("plugin=org.kde.plasma.folder"))
        })
        .map(|(h, _)| format!("{h}[Wallpaper][org.kde.image][General]"))
        .collect();
    for h in escritorios {
        i.sections.retain(|(x, _)| *x != h);
        i.set(&h, "Image", Some(&format!("file://{imagen}")));
    }
    i.render()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fondo_solo_en_escritorios() {
        let t = "[Containments][1]\nplugin=org.kde.plasma.folder\nwallpaperplugin=org.waywallen.kde\n\n[Containments][1][Wallpaper][org.kde.image][General]\nImage=vieja\nOtra=1\n\n[Containments][2]\nplugin=org.kde.panel\n";
        let r = con_fondo(&sin_waywallen(t), "/a b.png");
        assert_eq!(
            r,
            "[Containments][1]\nplugin=org.kde.plasma.folder\nwallpaperplugin=org.kde.image\n\n[Containments][2]\nplugin=org.kde.panel\n\n[Containments][1][Wallpaper][org.kde.image][General]\nImage=file:///a b.png\n"
        );
    }
}
