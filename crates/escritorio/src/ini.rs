//! Edición mínima de archivos de KDE (INI), conservando todo lo que no se toca.

#[derive(Default, Clone, PartialEq, Debug)]
pub struct Ini {
    /// (cabecera literal, líneas). La primera sección puede tener cabecera vacía.
    pub sections: Vec<(String, Vec<String>)>,
}

impl Ini {
    pub fn parse(text: &str) -> Self {
        let mut s: Vec<(String, Vec<String>)> = vec![(String::new(), vec![])];
        for l in text.lines() {
            if l.starts_with('[') {
                s.push((l.trim_end().to_string(), vec![]));
            } else if !l.trim().is_empty() {
                s.last_mut().unwrap().1.push(l.to_string());
            }
        }
        Ini { sections: s }
    }

    pub fn render(&self) -> String {
        let mut out = String::new();
        for (h, ls) in &self.sections {
            if ls.is_empty() {
                continue;
            }
            if !out.is_empty() {
                out.push('\n');
            }
            if !h.is_empty() {
                out.push_str(h);
                out.push('\n');
            }
            for l in ls {
                out.push_str(l);
                out.push('\n');
            }
        }
        out
    }

    pub fn get(&self, header: &str, key: &str) -> Option<&str> {
        let (_, ls) = self.sections.iter().find(|(h, _)| h == header)?;
        ls.iter().find_map(|l| l.split_once('=').filter(|(k, _)| k.trim() == key).map(|(_, v)| v))
    }

    pub fn set(&mut self, header: &str, key: &str, value: Option<&str>) {
        if !self.sections.iter().any(|(h, _)| h == header) {
            if value.is_none() {
                return;
            }
            self.sections.push((header.into(), vec![]));
        }
        // KDE marca «clave[$d]» al borrar: taparía el valor por defecto del tema.
        let deleted = format!("{key}[$d]");
        for (h, ls) in &mut self.sections {
            if h == header {
                ls.retain(|l| l.trim_end() != deleted);
            }
        }
        let ls = &mut self.sections.iter_mut().find(|(h, _)| h == header).unwrap().1;
        let pos = ls.iter().position(|l| l.split_once('=').is_some_and(|(k, _)| k.trim() == key));
        match (pos, value) {
            (Some(p), Some(v)) => ls[p] = format!("{key}={v}"),
            (Some(p), None) => {
                ls.remove(p);
            }
            (None, Some(v)) => ls.push(format!("{key}={v}")),
            (None, None) => {}
        }
    }

    /// Sustituye todas las secciones que empiecen por `prefix` por las de `from`.
    pub fn replace_groups(&mut self, prefix: &str, from: &Ini) {
        self.sections.retain(|(h, _)| !h.starts_with(prefix));
        self.sections.extend(from.sections.iter().filter(|(h, _)| h.starts_with(prefix)).cloned());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "[General]\nx=1\ny=a=b\n\n[Colors:View]\nc=1\n";

    #[test]
    fn ida_y_vuelta() {
        assert_eq!(Ini::parse(A).render(), A);
    }

    #[test]
    fn claves() {
        let mut i = Ini::parse(A);
        assert_eq!(i.get("[General]", "y"), Some("a=b"));
        i.set("[General]", "x", None);
        i.set("[Nuevo]", "k", Some("v"));
        i.set("[Otro]", "k", None);
        assert_eq!(i.render(), "[General]\ny=a=b\n\n[Colors:View]\nc=1\n\n[Nuevo]\nk=v\n");
    }

    #[test]
    fn grupos() {
        let mut i = Ini::parse(A);
        i.replace_groups("[Colors:", &Ini::parse("[Colors:View]\nc=2\n[General]\nx=9\n"));
        assert_eq!(i.render(), "[General]\nx=1\ny=a=b\n\n[Colors:View]\nc=2\n");
    }
}
