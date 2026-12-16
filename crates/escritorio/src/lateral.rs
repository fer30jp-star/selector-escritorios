//! La barra lateral (un panel vertical con el widget `<tema>.lateral`) y el modo de dibujo de Plasma.
//!
//! La barra se maneja con los guiones de Plasma (`evaluateScript`), así que los cambios se ven al momento
//! y se guardan con el perfil como cualquier otro panel.
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use anyhow::{bail, Context, Result};

use crate::{config, root, run, write};

/// Widgets que pueden ir en la barra o en el escritorio.
const MOVIBLES: &[&str] = &["sistema", "radar", "hud", "musica", "sonido", "tiempo", "temporizador", "plazo", "misiones", "acciones", "recientes", "notas", "corredor"];

/// Ayudas comunes de los guiones: la estética del escritorio puesto y la barra, si ya existe.
const COMUN: &str = r#"
var pre = (function () {
    var t = [];
    panels().forEach(function (p) { p.widgets().forEach(function (w) { t.push(w.type) }) });
    desktops().forEach(function (d) { d.widgets().forEach(function (w) { t.push(w.type) }) });
    for (var i = 0; i < t.length; i++) { var m = /^(p5|p3|nar|esc|cae|mar)\.[a-z]+$/.exec(t[i]); if (m) return m[1] }
    return "esc";
})();
function barra() {
    var ps = panels();
    for (var i = 0; i < ps.length; i++) { var ws = ps[i].widgets(); for (var k = 0; k < ws.length; k++) if (/\.lateral$/.test(ws[k].type)) return ps[i] }
    return null;
}
function escritorio() { return desktopForScreen(0) || desktops()[0] }
function alEscritorio(t, n) { var d = escritorio(); if (d.widgets(t).length === 0) d.addWidget(t, 64, 64 + 56 * n, 240, 48) }
"#;

/// Pasa un guion a plasmashell y devuelve lo que imprima.
fn guion(cuerpo: &str) -> Result<String> {
    let js = format!("{COMUN}\n{cuerpo}");
    let o = Command::new("qdbus")
        .args(["org.kde.plasmashell", "/PlasmaShell", "org.kde.PlasmaShell.evaluateScript", &js])
        .output()
        .context("no pude ejecutar qdbus")?;
    let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
    if !o.status.success() {
        bail!("Plasma no aceptó el cambio: {}", String::from_utf8_lossy(&o.stderr).trim());
    }
    if let Some(e) = s.lines().find_map(|l| l.strip_prefix("ERROR: ")) {
        bail!("{e}");
    }
    Ok(s)
}

fn movible(w: &str) -> Result<&str> {
    MOVIBLES.iter().find(|m| **m == w).copied().with_context(|| format!("«{w}» no se puede mover; estos sí: {}", MOVIBLES.join(", ")))
}

pub fn lateral(a: &[String]) -> Result<()> {
    let que = a.first().map(String::as_str).unwrap_or("estado");
    let w = || a.get(1).context("falta el widget").and_then(|w| movible(w));
    let js = match que {
        "estado" => r#"var b = barra();
print(JSON.stringify({ estetica: pre, lado: !b ? "" : b.location === "left" ? "izquierda" : "derecha",
    ocultar: !b ? "" : b.hiding === "autohide" ? "siempre" : b.hiding === "dodgewindows" ? "ventanas" : "nunca",
    widgets: !b ? [] : b.widgets().map(function (w) { return w.type.replace(/^[a-z0-9]+\./, "") }).filter(function (x) { return x !== "lateral" }) }))"#
            .to_string(),
        "izquierda" | "derecha" => format!(
            r#"var b = barra();
if (!b) {{ b = new Panel; b.addWidget(pre + ".lateral"); b.hiding = "autohide" }}
b.location = "{}"; b.height = 250; b.floating = true; b.lengthMode = "fit"; b.alignment = "center";
print("ok")"#,
            if que == "izquierda" { "left" } else { "right" }
        ),
        "ocultar" => {
            let h = match a.get(1).map(String::as_str) {
                Some("siempre") => "autohide",
                Some("ventanas") => "dodgewindows",
                Some("nunca") => "none",
                _ => bail!("uso: escritorio lateral ocultar siempre|ventanas|nunca"),
            };
            format!(
                r#"var b = barra();
if (!b) print("ERROR: primero crea la barra: escritorio lateral izquierda|derecha");
else {{ b.hiding = "{h}"; print("ok") }}"#
            )
        }
        "quitar" => r#"var b = barra();
if (b) {
    var n = 0;
    b.widgets().forEach(function (w) { if (!/\.lateral$/.test(w.type)) alEscritorio(w.type, n++) });
    b.remove();
}
print("ok")"#
            .to_string(),
        "poner" => format!(
            r#"var b = barra(), t = pre + ".{}";
if (!b) print("ERROR: primero crea la barra: escritorio lateral izquierda|derecha");
else {{ if (b.widgets(t).length === 0) {{ desktops().forEach(function (d) {{ d.widgets(t).forEach(function (x) {{ x.remove() }}) }}); b.addWidget(t) }} print("ok") }}"#,
            w()?
        ),
        "sacar" => format!(
            r#"var b = barra(), t = pre + ".{}";
if (b) b.widgets(t).forEach(function (x) {{ x.remove() }});
alEscritorio(t, 0);
print("ok")"#,
            w()?
        ),
        _ => bail!("uso: escritorio lateral [estado | izquierda | derecha | quitar | ocultar siempre|ventanas|nunca | poner <widget> | sacar <widget>]"),
    };
    let s = guion(&js)?;
    if que == "estado" {
        println!("{}", s.lines().last().unwrap_or("{}"));
    }
    Ok(())
}

// ---------------------------------------------------------------- dibujo con la gráfica o solo con la CPU

fn ajuste_servicio() -> PathBuf {
    config().join("systemd/user/plasma-plasmashell.service.d/50-escritorios-grafica.conf")
}

/// `escritorio grafica` dice el modo; `gpu` o `cpu` lo cambia (se aplica al reiniciar Plasma).
pub fn grafica(modo: Option<&str>) -> Result<()> {
    let f = ajuste_servicio();
    let marca = root().join("grafica");
    match modo {
        None => {
            println!("{}", if f.is_file() { "cpu" } else { "gpu" });
            return Ok(());
        }
        Some("cpu") => {
            fs::create_dir_all(f.parent().context("ruta sin carpeta")?)?;
            write(
                &f,
                "# Puesto por `escritorio grafica cpu`: Plasma dibuja sin la gráfica, solo con CPU y RAM.\n\
                 # Para volver: escritorio grafica gpu\n[Service]\nEnvironment=QT_QUICK_BACKEND=software\nEnvironment=QSG_RENDER_LOOP=basic\n",
            )?;
            fs::create_dir_all(root())?;
            write(&marca, "cpu\n")?;
        }
        Some("gpu") => {
            for p in [&f, &marca] {
                if p.exists() {
                    fs::remove_file(p).with_context(|| format!("borrar {}", p.display()))?;
                }
            }
        }
        Some(m) => bail!("modo «{m}» desconocido: usa gpu o cpu"),
    }
    run("systemctl", &["--user", "daemon-reload"]);
    println!("Hecho. Se aplica al reiniciar Plasma: systemctl --user restart plasma-plasmashell.service");
    Ok(())
}
