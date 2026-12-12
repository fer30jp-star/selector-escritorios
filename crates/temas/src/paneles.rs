//! Edición de los archivos de Plasma: plasma-org.kde.plasma.desktop-appletsrc (paneles y widgets) y demás INI de KDE.

use anyhow::{Context as _, Result};
use regex::Regex;

/// Archivo INI como lista de (cabecera literal, líneas).
pub struct Ini(pub Vec<(String, Vec<String>)>);

/// Cabecera de un contenedor (escritorio o panel).
pub fn cont(c: &str) -> String {
    format!("[Containments][{c}]")
}

pub fn applet(c: &str, a: &str) -> String {
    format!("[Containments][{c}][Applets][{a}]")
}

fn general(c: &str) -> String {
    cont(c) + "[General]"
}

/// Un widget: en qué contenedor está, su número y qué es.
#[derive(Clone, PartialEq, Debug)]
pub struct Applet {
    pub cont: String,
    pub id: String,
    pub plugin: String,
}

impl Ini {
    pub fn leer(t: &str) -> Self {
        let mut s = vec![(String::new(), vec![])];
        for l in t.lines() {
            if l.starts_with('[') {
                s.push((l.to_string(), vec![]));
            } else if !l.trim().is_empty() {
                if let Some(u) = s.last_mut() {
                    u.1.push(l.to_string());
                }
            }
        }
        Ini(s)
    }

    pub fn texto(&self) -> String {
        let partes: Vec<String> = self
            .0
            .iter()
            .filter(|(h, b)| !b.is_empty() || !h.is_empty())
            .map(|(h, b)| if h.is_empty() { b.join("\n") } else { std::iter::once(h).chain(b).cloned().collect::<Vec<_>>().join("\n") })
            .collect();
        partes.join("\n\n") + "\n"
    }

    /// Líneas de una sección; la crea al final si no existe.
    pub fn seccion(&mut self, h: &str) -> &mut Vec<String> {
        let i = self.0.iter().position(|(x, _)| x == h).unwrap_or_else(|| {
            self.0.push((h.to_string(), vec![]));
            self.0.len() - 1
        });
        &mut self.0[i].1
    }

    pub fn poner(&mut self, h: &str, k: &str, v: &str) {
        let b = self.seccion(h);
        let nueva = format!("{k}={v}");
        match b.iter_mut().find(|l| l.split('=').next() == Some(k)) {
            Some(l) => *l = nueva,
            None => b.push(nueva),
        }
    }

    pub fn dar(&self, h: &str, k: &str) -> Option<&str> {
        self.0.iter().filter(|(x, _)| x == h).flat_map(|(_, b)| b).find_map(|l| {
            let (a, v) = l.split_once('=').unwrap_or((l, ""));
            (a == k).then_some(v)
        })
    }

    pub fn applets(&self) -> Vec<Applet> {
        self.0
            .iter()
            .filter_map(|(h, _)| {
                let (c, a) = h.strip_prefix("[Containments][")?.strip_suffix(']')?.split_once("][Applets][")?;
                let numero = |x: &str| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit());
                (numero(c) && numero(a)).then(|| Applet { cont: c.into(), id: a.into(), plugin: self.dar(h, "plugin").unwrap_or_default().into() })
            })
            .collect()
    }

    /// El número más alto usado por un contenedor o un widget.
    pub fn maximo(&self) -> u64 {
        self.0
            .iter()
            .flat_map(|(h, _)| h.split("][").zip(h.split("][").skip(1)))
            .filter(|(a, _)| ["Applets", "Containments"].contains(&a.trim_start_matches('[')))
            .filter_map(|(_, n)| n.trim_end_matches(']').parse().ok())
            .max()
            .unwrap_or(0)
    }

    fn orden(&self, c: &str) -> Vec<String> {
        self.dar(&general(c), "AppletOrder").unwrap_or_default().split(';').filter(|x| !x.is_empty()).map(String::from).collect()
    }

    pub fn ordenar(&mut self, c: &str, orden: &[String]) {
        self.poner(&general(c), "AppletOrder", &orden.join(";"));
    }

    /// Quita un widget con toda su configuración.
    pub fn quitar(&mut self, c: &str, a: &str) {
        let pre = applet(c, a);
        self.0.retain(|(h, _)| !h.starts_with(&pre));
        if let Some(o) = self.dar(&general(c), "AppletOrder").filter(|o| !o.is_empty()) {
            let o: Vec<String> = o.split(';').filter(|x| *x != a).map(String::from).collect();
            self.ordenar(c, &o);
        }
    }

    /// Añade la sección de un widget nuevo, sin tocar el orden del panel.
    pub fn crear(&mut self, c: &str, plugin: &str) -> String {
        let n = (self.maximo() + 1).to_string();
        self.0.push((applet(c, &n), vec!["immutability=1".into(), format!("plugin={plugin}")]));
        n
    }

    /// Añade un widget a un panel, detrás de `tras` o al final.
    pub fn anadir(&mut self, c: &str, plugin: &str, tras: Option<&str>) -> String {
        let n = self.crear(c, plugin);
        let mut o = self.orden(c);
        let i = tras.and_then(|t| o.iter().position(|x| x == t)).map_or(o.len(), |i| i + 1);
        o.insert(i, n.clone());
        self.ordenar(c, &o);
        n
    }

    /// Cambia los colores de las aplicaciones por los de un esquema.
    pub fn colores(&mut self, esquema: &Ini) -> Result<()> {
        let re = Regex::new(r"^\[(Colors:|ColorEffects:|WM\])")?;
        self.0.retain(|(h, _)| !re.is_match(h));
        self.0.extend(esquema.0.iter().filter(|(h, _)| re.is_match(h)).cloned());
        Ok(())
    }
}

// ---------------------------------------------------------------- barras ocultas de Caelestia

/// Lado (Plasma: 3 arriba, 4 abajo, 6 derecha), forma (2 horizontal, 3 vertical), alineación (1 izq., 2 der., 132 centro) y widgets.
const EXTRA: [(&str, &str, &str, &[&str]); 3] = [
    ("6", "3", "132", &["cae.apps"]),
    (
        "3", "2", "2",
        &[
            "cae.acciones", "org.kde.plasma.colorpicker", "org.kde.plasma.clipboard", "org.kde.plasma.networkmanagement",
            "org.kde.plasma.bluetooth", "org.kde.plasma.volume", "org.kde.plasma.notifications",
        ],
    ),
    ("4", "2", "1", &["cae.musica", "cae.temporizador", "cae.plazo", "cae.misiones", "cae.notas", "org.kde.plasma.calculator"]),
];

/// Caelestia: oculta sola la barra izquierda y añade en cada monitor barras ocultas y cortas (se asoman al tocar su
/// tramo del borde): «Apps» a la derecha, ajustes rápidos arriba y utilidades abajo. Se puede repetir: no duplica.
pub fn barras_ocultas(s: &mut Ini, sh: &mut Ini) {
    let unicos = |mut v: Vec<String>| {
        v.sort();
        v.dedup();
        v
    };
    let barras = unicos(s.applets().into_iter().filter(|a| a.plugin == "cae.menu").map(|a| a.cont).collect());
    for c in &barras {
        sh.poner(&format!("[PlasmaViews][Panel {c}]"), "panelVisibility", "1"); // se oculta sola; Personalizar la deja fija
    }
    let pantallas = unicos(barras.iter().map(|c| s.dar(&cont(c), "lastScreen").filter(|x| !x.is_empty()).unwrap_or("0").to_string()).collect());
    for pantalla in &pantallas {
        for (lado, forma, alinea, widgets) in EXTRA {
            let esta = |a: &Applet| a.plugin == widgets[0] && s.dar(&cont(&a.cont), "lastScreen") == Some(pantalla) && s.dar(&cont(&a.cont), "location") == Some(lado);
            if s.applets().iter().any(esta) {
                continue;
            }
            let n = (s.maximo() + 1).to_string();
            for (k, v) in [
                ("activityId", ""), ("formfactor", forma), ("immutability", "1"), ("lastScreen", pantalla), ("location", lado),
                ("plugin", "org.kde.panel"), ("wallpaperplugin", "org.kde.image"),
            ] {
                s.poner(&cont(&n), k, v);
            }
            for w in widgets {
                s.anadir(&n, w, None);
            }
            let v = format!("[PlasmaViews][Panel {n}]");
            for (k, x) in [("alignment", alinea), ("floating", "1"), ("floatingApplets", "0"), ("panelLengthMode", "1"), ("panelVisibility", "1"), ("shell", "org.kde.plasma.desktop")] {
                sh.poner(&v, k, x);
            }
            sh.poner(&(v + "[Defaults]"), "thickness", if forma == "2" { "46" } else { "52" });
        }
    }
}

/// Añade los paneles que falten de juegos, lanzadores y fondos junto al menú. Devuelve cuántos.
pub fn integrar(s: &mut Ini) -> usize {
    let todos = s.applets();
    let mut k = 0;
    for m in todos.iter().filter(|a| a.plugin.ends_with(".menu") || ["org.kde.plasma.kickoff", "org.kde.plasma.kicker", "org.kde.plasma.kickerdash"].contains(&a.plugin.as_str())) {
        let mut antes = m.id.clone();
        for w in ["waywallen", "juegos", "launchers"] {
            if !todos.iter().any(|a| a.cont == m.cont && a.plugin.rsplit('.').next() == Some(w)) {
                antes = s.anadir(&m.cont, &format!("esc.{w}"), Some(&antes));
                k += 1;
            }
        }
    }
    k
}

/// Primer widget que cumple algo, o un error que dice cuál falta.
pub fn buscar(v: &[Applet], que: &str, f: impl Fn(&Applet) -> bool) -> Result<Applet> {
    v.iter().find(|a| f(a)).cloned().with_context(|| format!("el perfil de partida no tiene {que}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "[Containments][2]\nlocation=4\n\n[Containments][2][Applets][3]\nplugin=x.menu\n\n[Containments][2][Applets][12][Configuration]\na=b=c\n\n[Containments][2][General]\nAppletOrder=3;12\n";

    #[test]
    fn ida_y_vuelta() {
        assert_eq!(Ini::leer(A).texto(), A);
        // una sección vacía se conserva, al contrario que en `escritorio`
        assert_eq!(Ini::leer("[a]\n\n\n[b]\nc=1\n").texto(), "[a]\n\n[b]\nc=1\n");
    }

    #[test]
    fn poner_y_quitar() {
        let mut s = Ini::leer(A);
        assert_eq!(s.maximo(), 12);
        assert_eq!(s.dar("[Containments][2][Applets][12][Configuration]", "a"), Some("b=c"));
        assert_eq!(s.anadir("2", "y", Some("3")), "13");
        assert_eq!(s.dar("[Containments][2][General]", "AppletOrder"), Some("3;13;12"));
        s.quitar("2", "12");
        assert_eq!(s.dar("[Containments][2][General]", "AppletOrder"), Some("3;13"));
        assert_eq!(s.applets().len(), 2);
    }

    #[test]
    fn integrar_no_duplica() {
        let mut s = Ini::leer(A);
        assert_eq!(integrar(&mut s), 3);
        assert_eq!(integrar(&mut s), 0);
    }
}
