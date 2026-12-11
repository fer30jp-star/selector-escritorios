//! Cambio de escritorio dentro de Tessel (el escritorio de Nobara).
//!
//! Tessel no tiene paneles ni widgets de terceros: un perfil es su `tessel.json`
//! (lo genera `herramientas/a_tessel.py` desde el perfil de KDE):
//!   dock    claves que se mezclan en `~/.config/tessel/dock/config.json`
//!   gtk     claves de `org.gnome.desktop.interface`
//!   fondos  conector -> {archivo, tipo}; los pone `tessel-shell set` (imagen o video con mpvpaper)

use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::{bail, Context, Result};
use serde_json::{Map, Value};

/// ¿La sesión actual es Tessel?
pub fn activo() -> bool {
    std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|v| v.split(':').any(|d| d.eq_ignore_ascii_case("tessel")))
}

fn dock_config() -> PathBuf {
    super::config().join("tessel/dock/config.json")
}

/// Mezcla `cambios` sobre la configuración del dock sin tocar el resto de claves.
pub fn mezclar(actual: &str, cambios: &Map<String, Value>) -> Result<String> {
    let mut cfg = match serde_json::from_str::<Value>(actual) {
        Ok(Value::Object(m)) => m,
        _ if actual.trim().is_empty() => Map::new(),
        _ => bail!("la configuración del dock de Tessel no es JSON válido; no la toco"),
    };
    for (k, v) in cambios {
        cfg.insert(k.clone(), v.clone());
    }
    Ok(serde_json::to_string_pretty(&Value::Object(cfg))? + "\n")
}

/// Valor de gsettings: números tal cual, texto entre comillas simples.
pub fn gvariant(v: &Value) -> Option<String> {
    match v {
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        Value::String(s) => Some(format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'"))),
        _ => None,
    }
}

/// Archivo que se puede poner de fondo para un monitor (o el de respaldo del perfil).
pub fn fondo(f: &Value, respaldo: Option<&str>) -> Option<String> {
    let archivo = f.get("archivo").and_then(Value::as_str).filter(|a| Path::new(a).is_file());
    archivo.or(respaldo.filter(|a| Path::new(a).is_file())).map(str::to_owned)
}

pub fn usar(name: &str) -> Result<()> {
    super::check_name(name)?;
    let path = super::profile(name).join("tessel.json");
    let t: Value = serde_json::from_str(&super::read(&path))
        .with_context(|| format!("el perfil «{name}» no tiene versión para Tessel (corre herramientas/a_tessel.py en KDE)"))?;
    let cur = super::current();
    if cur == name {
        println!("Ya estás en «{name}».");
        return Ok(());
    }
    let reloj = Instant::now();
    if let Some(dock) = t.get("dock").and_then(Value::as_object) {
        let p = dock_config();
        std::fs::create_dir_all(p.parent().unwrap())?;
        super::write(&p, &mezclar(&super::read(&p), dock)?)?;
        // El dock también pinta las barras de título y el tema GTK con estos colores.
        if !super::run("systemctl", &["--user", "restart", "tessel-dock.service"]) {
            eprintln!("aviso: no se pudo reiniciar tessel-dock; los colores cambiarán al volver a entrar");
        }
    }
    if let Some(gtk) = t.get("gtk").and_then(Value::as_object) {
        for (k, v) in gtk {
            if let Some(v) = gvariant(v) {
                super::run("gsettings", &["set", "org.gnome.desktop.interface", k, &v]);
            }
        }
    }
    let respaldo = t.get("imagen").and_then(Value::as_str);
    if let Some(fondos) = t.get("fondos").and_then(Value::as_object) {
        for (monitor, f) in fondos {
            match fondo(f, respaldo) {
                Some(a) if super::run("tessel-shell", &["set", "--monitor", monitor, "--file", &a, "--mode", "Fill"]) => {}
                Some(_) => eprintln!("aviso: tessel-shell no puso el fondo de {monitor}"),
                None => eprintln!("aviso: falta el fondo de {monitor} (¿disco sin montar?)"),
            }
        }
    }
    super::set_current(name)?;
    println!("Escritorio «{name}» listo en Tessel en {:.1} s.", reloj.elapsed().as_secs_f32());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn mezcla_sin_perder_claves() {
        let cambios = json!({"accent_color": "#1e9bff", "match_wallpaper": false});
        let out = mezclar(r##"{"pins": ["firefox"], "accent_color": "#000000"}"##, cambios.as_object().unwrap()).unwrap();
        let v: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v["pins"][0], "firefox");
        assert_eq!(v["accent_color"], "#1e9bff");
        assert_eq!(v["match_wallpaper"], false);
        assert!(mezclar("", cambios.as_object().unwrap()).is_ok());
        assert!(mezclar("{roto", cambios.as_object().unwrap()).is_err());
    }

    #[test]
    fn gsettings_con_comillas() {
        assert_eq!(gvariant(&json!(48)).unwrap(), "48");
        assert_eq!(gvariant(&json!("Tela 'x'")).unwrap(), r"'Tela \'x\''");
        assert!(gvariant(&json!(null)).is_none());
    }

    #[test]
    fn fondo_de_respaldo() {
        let falta = json!({"archivo": "/no/existe.mp4"});
        assert_eq!(fondo(&falta, Some("/etc/hostname")).as_deref(), Some("/etc/hostname"));
        assert!(fondo(&falta, None).is_none());
    }
}
