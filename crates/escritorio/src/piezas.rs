//! Encender y apagar widgets y ajustar barras, editando los archivos de un perfil (con Plasma parado si está en uso).

use crate::ini::Ini;
use anyhow::{bail, Result};
use serde_json::{json, Map, Value};

pub struct Pieza {
    pub id: &'static str,
    nombre: &'static str,
    descripcion: &'static str,
    grupo: &'static str,
    /// Tamaño en el escritorio; `None` si va en la barra, junto al menú.
    tam: Option<(i32, i32)>,
}

const fn p(id: &'static str, nombre: &'static str, descripcion: &'static str, grupo: &'static str, tam: Option<(i32, i32)>) -> Pieza {
    Pieza { id, nombre, descripcion, grupo, tam }
}

pub const PIEZAS: &[Pieza] = &[
    p("corredor", "Mascota del CPU", "Corre más cuanto más trabaja tu equipo", "Barra", None),
    p("heroe@barra", "Héroe en la barra", "Elige héroe desde la barra", "Barra", None),
    p("sonido@barra", "Sonido en la barra", "Lo que suena, en vivo; la rueda cambia el volumen", "Barra", None),
    p("juegos", "Juegos", "Todos tus juegos, por tienda", "Barra", None),
    p("launchers", "Lanzadores", "Steam, Heroic, Epic y compañía", "Barra", None),
    p("waywallen", "Fondos", "Cambia los fondos animados", "Barra", None),
    p("espacios", "Espacios", "Tus escritorios virtuales", "Barra", None),
    p("tablero", "Tablero y marco", "Panel que baja desde arriba y marco de cristal", "Barra", None),
    p("sistema", "Estado del equipo", "Barras de CPU, gráfica, memoria y red", "Equipo", Some((400, 304))),
    p("hud", "Panel tecnológico", "Anillos y gráfica en vivo", "Equipo", Some((416, 400))),
    p("radar", "Radar", "Pentágono de atributos", "Equipo", Some((336, 352))),
    p("chakra", "Sharingan", "Gira según el uso del procesador", "Equipo", Some((400, 192))),
    p("sonido", "Barra de sonido", "Seis formas a elegir, con volumen", "Escritorio", Some((480, 224))),
    p("musica", "Música", "Carátula y controles", "Escritorio", Some((432, 192))),
    p("acciones", "Acciones rápidas", "Bloquear, capturar, silenciar…", "Escritorio", Some((464, 352))),
    p("calendario", "Calendario", "Fecha, hora y tus plazos", "Escritorio", Some((560, 288))),
    p("kakejiku", "Pergamino del día", "Fecha y hora en vertical", "Escritorio", Some((208, 464))),
    p("heroe", "Héroe", "Elige entre 100 héroes; cambia colores y fondo", "Escritorio", Some((352, 416))),
    p("plazo", "Cuenta atrás", "Días para tu próxima fecha", "Escritorio", Some((336, 192))),
    p("temporizador", "Temporizador", "Concentración y descanso", "Escritorio", Some((336, 256))),
    p("misiones", "Misiones", "Pendientes con experiencia", "Escritorio", Some((400, 448))),
    p("notas", "Notas", "Un cuaderno a mano", "Escritorio", Some((336, 304))),
];

/// Los dos archivos de Plasma de un perfil, más lo que se recuerda de los widgets apagados.
pub struct Perfil {
    pub widgets: Ini,
    pub paneles: Ini,
    pub memoria: Map<String, Value>,
}

struct Applet {
    cont: String,
    id: String,
    plugin: String,
}

fn base(id: &str) -> &str {
    id.split('@').next().unwrap()
}

impl Perfil {
    fn applets(&self) -> Vec<Applet> {
        let mut v = vec![];
        for (h, _) in &self.widgets.sections {
            let parts: Vec<&str> = h.trim_matches(['[', ']']).split("][").collect();
            if let ["Containments", c, "Applets", a] = parts[..] {
                let plugin = self.widgets.get(h, "plugin").unwrap_or("").to_string();
                v.push(Applet { cont: c.into(), id: a.into(), plugin });
            }
        }
        v
    }

    fn cont(c: &str) -> String {
        format!("[Containments][{c}]")
    }

    /// Estética del perfil, según su menú: p5, p3, nar, cae, mar o esc.
    pub fn tema(&self) -> String {
        self.applets().iter().find_map(|a| a.plugin.strip_suffix(".menu")).unwrap_or("esc").to_string()
    }

    /// Barras principales (las que llevan el menú) y el widget del menú en cada una.
    fn barras(&self) -> Vec<(String, String)> {
        let menus = ["org.kde.plasma.kickoff", "org.kde.plasma.kicker", "org.kde.plasma.kickerdash"];
        let v = self.applets();
        v.iter().filter(|a| a.plugin.ends_with(".menu") || menus.contains(&a.plugin.as_str())).map(|a| (a.cont.clone(), a.id.clone())).collect()
    }

    /// Escritorio del monitor principal.
    fn escritorio(&self) -> Option<String> {
        let mut best: Option<(bool, String)> = None;
        for (h, _) in &self.widgets.sections {
            let parts: Vec<&str> = h.trim_matches(['[', ']']).split("][").collect();
            let ["Containments", c] = parts[..] else { continue };
            let plugin = self.widgets.get(h, "plugin").unwrap_or("");
            if !matches!(plugin, "org.kde.plasma.folder" | "org.kde.desktopcontainment") || self.widgets.get(h, "lastScreen") != Some("0") {
                continue;
            }
            let used = self.widgets.get(h, "ItemGeometriesHorizontal").is_some_and(|s| !s.is_empty());
            if best.as_ref().is_none_or(|b| !b.0 && used) {
                best = Some((used, c.to_string()));
            }
        }
        best.map(|b| b.1)
    }

    fn plugin(&self, pieza: &Pieza) -> String {
        format!("{}.{}", self.tema(), base(pieza.id))
    }

    /// Los widgets encendidos que corresponden a una pieza, sea cual sea su estética.
    fn puestos(&self, pieza: &Pieza) -> Vec<Applet> {
        let barras: Vec<String> = self.barras().into_iter().map(|b| b.0).collect();
        let en_barra = pieza.tam.is_none();
        self.applets()
            .into_iter()
            .filter(|a| {
                let ok = a.plugin.split_once('.').is_some_and(|(t, n)| matches!(t, "p5" | "p3" | "nar" | "esc" | "cae" | "mar") && n == base(pieza.id));
                ok && (!matches!(base(pieza.id), "sonido" | "heroe") || barras.contains(&a.cont) == en_barra)
            })
            .collect()
    }

    fn quitar(&mut self, a: &Applet) {
        let h = format!("{}[Applets][{}]", Self::cont(&a.cont), a.id);
        self.widgets.sections.retain(|(s, _)| *s != h && !s.starts_with(&format!("{h}[")));
        let g = format!("{}[General]", Self::cont(&a.cont));
        if let Some(o) = self.widgets.get(&g, "AppletOrder").map(String::from) {
            let o: Vec<&str> = o.split(';').filter(|x| !x.is_empty() && *x != a.id).collect();
            self.widgets.set(&g, "AppletOrder", Some(&o.join(";")));
        }
        for k in self.geometrias(&a.cont) {
            let v = self.widgets.get(&Self::cont(&a.cont), &k).unwrap_or("").to_string();
            let pre = format!("Applet-{}:", a.id);
            let v: String = v.split(';').filter(|x| !x.is_empty() && !x.starts_with(&pre)).map(|x| format!("{x};")).collect();
            self.widgets.set(&Self::cont(&a.cont), &k, Some(&v));
        }
    }

    fn geometrias(&self, c: &str) -> Vec<String> {
        let h = Self::cont(c);
        let Some((_, ls)) = self.widgets.sections.iter().find(|(s, _)| *s == h) else { return vec![] };
        ls.iter().filter_map(|l| l.split_once('=')).map(|(k, _)| k.to_string()).filter(|k| k.starts_with("ItemGeometries")).collect()
    }

    /// Rectángulos ocupados en el escritorio.
    fn ocupado(&self, c: &str) -> Vec<(String, [i32; 4])> {
        let h = Self::cont(c);
        let raw = self.widgets.get(&h, "ItemGeometriesHorizontal").unwrap_or("");
        raw.split(';')
            .filter_map(|x| {
                let (id, g) = x.strip_prefix("Applet-")?.split_once(':')?;
                let n: Vec<i32> = g.split(',').filter_map(|v| v.parse().ok()).collect();
                (n.len() >= 4).then(|| (id.to_string(), [n[0], n[1], n[2], n[3]]))
            })
            .collect()
    }

    /// Primer hueco libre, de derecha a izquierda (los iconos suelen estar a la izquierda).
    fn hueco(&self, c: &str, (w, h): (i32, i32)) -> (i32, i32) {
        let oc = self.ocupado(c);
        for x in (1..=(1904 - w) / 16).rev() {
            for y in 4..=((1008 - h) / 16).max(4) {
                let (x, y) = (x * 16, y * 16);
                let libre = oc.iter().all(|(_, o)| x + w <= o[0] || o[0] + o[2] <= x || y + h <= o[1] || o[1] + o[3] <= y);
                if libre {
                    return (x, y);
                }
            }
        }
        (64, 96)
    }

    fn nuevo_id(&self) -> String {
        let max = self.widgets.sections.iter().flat_map(|(h, _)| h.trim_matches(['[', ']']).split("][")).filter_map(|x| x.parse::<u64>().ok()).max();
        (max.unwrap_or(0) + 1).to_string()
    }

    pub fn encender(&mut self, pieza: &Pieza) -> Result<()> {
        if !self.puestos(pieza).is_empty() {
            return Ok(());
        }
        let plugin = self.plugin(pieza);
        let sitios: Vec<(String, Option<String>)> = if pieza.tam.is_none() {
            self.barras().into_iter().map(|(c, m)| (c, Some(m))).collect()
        } else {
            self.escritorio().map(|c| (c, None)).into_iter().collect()
        };
        if sitios.is_empty() {
            bail!("no encuentro dónde poner «{}»", pieza.nombre);
        }
        let mem = self.memoria.remove(pieza.id).unwrap_or_default();
        for (c, menu) in sitios {
            let id = self.nuevo_id();
            let h = format!("{}[Applets][{id}]", Self::cont(&c));
            self.widgets.set(&h, "immutability", Some("1"));
            self.widgets.set(&h, "plugin", Some(&plugin));
            for (sub, ls) in mem["conf"].as_object().into_iter().flatten() {
                let ls = ls.as_array().into_iter().flatten().filter_map(|l| l.as_str().map(String::from)).collect();
                self.widgets.sections.push((format!("{h}{sub}"), ls));
            }
            match (menu, pieza.tam) {
                (Some(menu), _) => {
                    let g = format!("{}[General]", Self::cont(&c));
                    let mut o: Vec<String> =
                        self.widgets.get(&g, "AppletOrder").unwrap_or("").split(';').filter(|x| !x.is_empty()).map(String::from).collect();
                    let i = o.iter().position(|x| *x == menu).map_or(o.len(), |i| i + 1);
                    o.insert(i, id);
                    self.widgets.set(&g, "AppletOrder", Some(&o.join(";")));
                }
                (None, Some(tam)) => {
                    let (x, y) = self.hueco(&c, tam);
                    let geo = match mem["geo"].as_str() {
                        Some(g) => g.to_string(),
                        None => format!("{x},{y},{},{},0", tam.0, tam.1),
                    };
                    let mut keys = self.geometrias(&c);
                    if !keys.iter().any(|k| k == "ItemGeometriesHorizontal") {
                        keys.push("ItemGeometriesHorizontal".into());
                    }
                    for k in keys {
                        let v = format!("{}Applet-{id}:{geo};", self.widgets.get(&Self::cont(&c), &k).unwrap_or(""));
                        self.widgets.set(&Self::cont(&c), &k, Some(&v));
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Lo apaga, pero recuerda su sitio y sus ajustes para cuando vuelva.
    pub fn apagar(&mut self, pieza: &Pieza) {
        for (i, a) in self.puestos(pieza).into_iter().enumerate() {
            if i == 0 {
                let h = format!("{}[Applets][{}]", Self::cont(&a.cont), a.id);
                let conf: Map<String, Value> =
                    self.widgets.sections.iter().filter_map(|(s, ls)| Some((s.strip_prefix(&h).filter(|x| !x.is_empty())?.to_string(), json!(ls)))).collect();
                let geo = self.ocupado(&a.cont).into_iter().find(|o| o.0 == a.id).map(|o| format!("{},{},{},{},0", o.1[0], o.1[1], o.1[2], o.1[3]));
                self.memoria.insert(pieza.id.into(), json!({"conf": conf, "geo": geo}));
            }
            self.quitar(&a);
        }
    }

    fn barra_get(&self, key: &str) -> Option<String> {
        let (c, _) = self.barras().into_iter().next()?;
        let h = format!("[PlasmaViews][Panel {c}]");
        if key == "thickness" {
            return self.paneles.get(&format!("{h}[Defaults]"), key).map(String::from);
        }
        self.paneles.get(&h, key).map(String::from)
    }

    fn barra_set(&mut self, key: &str, v: &str) {
        for (c, _) in self.barras() {
            let h = format!("[PlasmaViews][Panel {c}]{}", if key == "thickness" { "[Defaults]" } else { "" });
            self.paneles.set(&h, key, Some(v));
        }
    }

    pub fn estado(&self, instalado: impl Fn(&str) -> bool) -> Value {
        let piezas: Vec<Value> = PIEZAS
            .iter()
            .filter(|p| !self.puestos(p).is_empty() || instalado(&self.plugin(p)))
            .map(|p| json!({"id": p.id, "nombre": p.nombre, "descripcion": p.descripcion, "grupo": p.grupo, "activa": !self.puestos(p).is_empty()}))
            .collect();
        let grosor: i32 = self.barra_get("thickness").and_then(|s| s.parse().ok()).unwrap_or(44);
        json!({
            "piezas": piezas,
            "ocultar": match self.barra_get("panelVisibility").as_deref() { Some("1") => "ocultar", Some("2") => "esquivar", _ => "siempre" },
            "flotante": self.barra_get("floating").as_deref() != Some("0"),
            "grosor": grosor,
        })
    }

    /// Aplica un cambio «clave=valor».
    pub fn cambiar(&mut self, orden: &str) -> Result<()> {
        let Some((k, v)) = orden.split_once('=') else { bail!("cambio no válido: {orden}") };
        match k {
            "ocultar" => match v {
                "siempre" => self.barra_set("panelVisibility", "0"),
                "ocultar" => self.barra_set("panelVisibility", "1"),
                "esquivar" => self.barra_set("panelVisibility", "2"),
                _ => bail!("valor no válido: {v}"),
            },
            "flotante" => self.barra_set("floating", if v == "1" { "1" } else { "0" }),
            "grosor" => {
                let n: i32 = v.parse()?;
                self.barra_set("thickness", &n.clamp(28, 80).to_string());
            }
            _ => {
                let Some(p) = PIEZAS.iter().find(|p| p.id == k) else { bail!("no existe la pieza «{k}»") };
                if v == "1" {
                    self.encender(p)?;
                } else {
                    self.apagar(p);
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: &str = "[Containments][1]\nItemGeometriesHorizontal=Applet-5:16,64,560,288,0;\nlastScreen=0\nplugin=org.kde.plasma.folder\n\n\
[Containments][1][Applets][5]\nplugin=p5.calendario\n\n[Containments][2]\nplugin=org.kde.panel\n\n[Containments][2][Applets][6]\nplugin=p5.menu\n\n\
[Containments][2][Applets][7]\nplugin=org.kde.plasma.volume\n\n[Containments][2][General]\nAppletOrder=6;7\n";

    fn perfil() -> Perfil {
        Perfil { widgets: Ini::parse(W), paneles: Ini::parse("[PlasmaViews][Panel 2]\nfloating=0\n"), memoria: Map::new() }
    }

    #[test]
    fn en_la_barra_va_junto_al_menu() {
        let mut p = perfil();
        p.cambiar("corredor=1").unwrap();
        assert_eq!(p.widgets.get("[Containments][2][General]", "AppletOrder"), Some("6;8;7"));
        assert_eq!(p.widgets.get("[Containments][2][Applets][8]", "plugin"), Some("p5.corredor"));
        p.cambiar("corredor=1").unwrap(); // repetir no duplica
        p.cambiar("corredor=0").unwrap();
        assert_eq!(p.widgets.render(), Ini::parse(W).render());
    }

    #[test]
    fn apagar_y_encender_conserva_sitio_y_ajustes() {
        let mut p = perfil();
        p.cambiar("notas=1").unwrap();
        let h = "[Containments][1][Applets][8]";
        p.widgets.set(&format!("{h}[Configuration][General]"), "texto", Some("hola"));
        let g = p.widgets.get("[Containments][1]", "ItemGeometriesHorizontal").unwrap().to_string();
        p.cambiar("notas=0").unwrap();
        assert!(!p.widgets.render().contains("hola"));
        p.cambiar("notas=1").unwrap();
        assert_eq!(p.widgets.get(&format!("{h}[Configuration][General]"), "texto"), Some("hola"));
        assert_eq!(p.widgets.get("[Containments][1]", "ItemGeometriesHorizontal"), Some(g.as_str()));
    }

    #[test]
    fn los_widgets_no_se_enciman() {
        let mut p = perfil();
        for k in ["sistema=1", "hud=1", "musica=1", "notas=1", "sonido=1"] {
            p.cambiar(k).unwrap();
        }
        let o = p.ocupado("1");
        assert_eq!(o.len(), 6);
        for (i, (_, a)) in o.iter().enumerate() {
            for (_, b) in &o[i + 1..] {
                assert!(a[0] + a[2] <= b[0] || b[0] + b[2] <= a[0] || a[1] + a[3] <= b[1] || b[1] + b[3] <= a[1]);
            }
        }
    }

    #[test]
    fn sonido_en_barra_y_escritorio_son_independientes() {
        let mut p = perfil();
        p.cambiar("sonido@barra=1").unwrap();
        p.cambiar("sonido=1").unwrap();
        p.cambiar("sonido=0").unwrap();
        let e = p.estado(|_| true);
        let on = |id: &str| e["piezas"].as_array().unwrap().iter().find(|x| x["id"] == id).unwrap()["activa"] == true;
        assert!(on("sonido@barra") && !on("sonido") && on("calendario"));
    }

    #[test]
    fn barra() {
        let mut p = perfil();
        p.cambiar("ocultar=ocultar").unwrap();
        p.cambiar("flotante=1").unwrap();
        p.cambiar("grosor=999").unwrap();
        let e = p.estado(|_| false);
        assert_eq!((e["ocultar"].as_str(), e["flotante"].as_bool(), e["grosor"].as_i64()), (Some("ocultar"), Some(true), Some(80)));
        assert!(p.cambiar("rara=1").is_err() && p.cambiar("ocultar=x").is_err());
    }
}
