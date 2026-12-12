//! `temas` genera los temas, los fondos y los perfiles de los escritorios.

mod azar;
mod caelestia;
mod comun;
mod fondos;
mod naruto;
mod paneles;
mod perfiles;
mod persona;

use anyhow::{bail, Result};

const AYUDA: &str = "Uso: temas <orden>

  generar <tema>…             colores, tema de Plasma, ventanas, cursor, Konsole y arranque
  fondos <tema> [novideo]     dibuja sus fondos en ~/Pictures/Wallpapers (los animados necesitan ffmpeg)
  perfil <tema> [--forzar]    crea su perfil: persona5 sale de «original» y los demás de «persona5»
  barra-apps <perfil>…        añade las barras ocultas de Caelestia a un perfil que no esté en uso
  integrar <perfil>           añade juegos, lanzadores y fondos a un perfil que no esté en uso

Temas: persona5 persona3 naruto caelestia (claro y oscuro), o «todos» con generar.";

const TEMAS: [&str; 4] = ["persona5", "persona3", "naruto", "caelestia"];

fn generar(t: &str) -> Result<()> {
    match t {
        "persona5" => persona::generar(persona::Juego::P5),
        "persona3" => persona::generar(persona::Juego::P3),
        "naruto" => naruto::generar(),
        "caelestia" => caelestia::generar(),
        "todos" => TEMAS.into_iter().try_for_each(generar),
        _ => bail!("no conozco el tema «{t}»"),
    }
}

fn fondos(t: &str, resto: &[String]) -> Result<()> {
    use fondos::{caelestia, naruto, persona3, persona5};
    let con_video = !resto.iter().any(|x| x == "novideo");
    match t {
        "persona5" => {
            persona5::imagenes()?;
            if con_video { persona5::animado() } else { Ok(()) }
        }
        "persona3" => {
            persona3::imagenes()?;
            if con_video { persona3::animado() } else { Ok(()) }
        }
        "naruto" => {
            naruto::imagenes()?;
            match resto.iter().find(|x| *x != "novideo") {
                _ if con_video => naruto::animado(),
                Some(p) => naruto::muestra(p.into()),
                None => Ok(()),
            }
        }
        "caelestia" => caelestia::todo(con_video),
        _ => bail!("no conozco el tema «{t}»"),
    }
}

fn correr() -> Result<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let orden: Vec<&str> = a.iter().map(String::as_str).collect();
    match orden[..] {
        ["generar", _, ..] => orden[1..].iter().try_for_each(|t| generar(t)),
        ["fondos", t, ..] => fondos(t, &a[2..]),
        ["perfil", t] => perfiles::crear(t, false),
        ["perfil", t, "--forzar"] | ["perfil", "--forzar", t] => perfiles::crear(t, true),
        ["barra-apps", _, ..] => perfiles::barra_apps(&a[1..]),
        ["integrar", p] => perfiles::integrar(p),
        [] | ["--help" | "-h" | "ayuda", ..] => {
            println!("{AYUDA}");
            Ok(())
        }
        _ => bail!("{AYUDA}"),
    }
}

fn main() {
    if let Err(e) = correr() {
        eprintln!("{e:#}");
        std::process::exit(1);
    }
}
