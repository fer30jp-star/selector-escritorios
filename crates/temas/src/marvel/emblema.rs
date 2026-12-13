//! Emblemas de los héroes: dibujos geométricos propios, descritos en `emblemas.txt`.

use anyhow::{bail, Context as _, Result};
use cairo::{Context, FillRule, Operator};

use crate::comun::{polar, P};

#[derive(Clone, Copy, Debug)]
enum Paso {
    M(P),
    L(P),
    C(P, P, P),
    Z,
}
use Paso::{C, L, M, Z};

/// Una capa: un trazo que se suma al dibujo o lo recorta.
pub struct Capa {
    recorta: bool,
    pasos: Vec<Paso>,
}

fn poligono(v: impl IntoIterator<Item = P>) -> Vec<Paso> {
    let mut t: Vec<Paso> = v.into_iter().enumerate().map(|(i, p)| if i == 0 { M(p) } else { L(p) }).collect();
    t.push(Z);
    t
}

fn elipse(x: f64, y: f64, rx: f64, ry: f64, giro: f64) -> Vec<Paso> {
    const K: f64 = 0.552_284_75;
    let (s, c) = giro.to_radians().sin_cos();
    let p = |a: f64, b: f64| (x + a * rx * c - b * ry * s, y + a * rx * s + b * ry * c);
    vec![
        M(p(1., 0.)),
        C(p(1., K), p(K, 1.), p(0., 1.)),
        C(p(-K, 1.), p(-1., K), p(-1., 0.)),
        C(p(-1., -K), p(-K, -1.), p(0., -1.)),
        C(p(K, -1.), p(1., -K), p(1., 0.)),
        Z,
    ]
}

fn regular(x: f64, y: f64, r: f64, lados: f64, giro: f64) -> Vec<Paso> {
    poligono((0..lados as u32).map(|i| polar(x, y, r, giro + 360.0 / lados * f64::from(i))))
}

/// Trazo SVG con M, L, Q y Z absolutos.
fn trazo(t: &str) -> Result<Vec<Paso>> {
    let (mut v, mut aqui) = (vec![], (0.0, 0.0));
    let mut resto = t.trim();
    while let Some(orden) = resto.chars().next() {
        let fin = resto[1..].find(|c: char| c.is_ascii_alphabetic()).map_or(resto.len(), |i| i + 1);
        let n = numeros(&resto[1..fin])?;
        resto = resto[fin..].trim_start();
        match (orden, &n[..]) {
            ('M', &[x, y]) => { aqui = (x, y); v.push(M(aqui)) }
            ('L', &[x, y]) => { aqui = (x, y); v.push(L(aqui)) }
            ('Q', &[a, b, x, y]) => {
                let dos = |p: P| (p.0 + (a - p.0) * 2. / 3., p.1 + (b - p.1) * 2. / 3.);
                v.push(C(dos(aqui), dos((x, y)), (x, y)));
                aqui = (x, y);
            }
            ('Z', []) => v.push(Z),
            _ => bail!("trazo que no entiendo: {t}"),
        }
    }
    Ok(v)
}

fn numeros(t: &str) -> Result<Vec<f64>> {
    t.split_whitespace().map(|n| n.parse().with_context(|| format!("«{n}» no es un número"))).collect()
}

fn pieza(t: &str) -> Result<Vec<Paso>> {
    let (que, datos) = t.split_at(1);
    if que == "S" {
        return trazo(datos);
    }
    let n = numeros(datos)?;
    Ok(match (que, &n[..]) {
        ("O", &[x, y, r]) => elipse(x, y, r, r, 0.),
        ("E", &[x, y, rx, ry, g]) => elipse(x, y, rx, ry, g),
        ("R", &[x, y, rx, ry, g, w]) => [elipse(x, y, rx, ry, g), elipse(x, y, rx - w, ry - w, g)].concat(),
        ("N", &[x, y, r, l, g]) => regular(x, y, r, l, g),
        ("H", &[x, y, r, l, g, w]) => [regular(x, y, r, l, g), regular(x, y, r - w, l, g)].concat(),
        ("G", &[x, y, n, a, b, g]) => poligono((0..2 * n as u32).map(|i| polar(x, y, if i % 2 == 0 { a } else { b }, g + 180.0 / n * f64::from(i)))),
        ("B", &[x, y, x2, y2, w]) => {
            let k = w / 2.0 / (x2 - x).hypot(y2 - y);
            let (a, b) = ((y - y2) * k, (x2 - x) * k);
            poligono([(x + a, y + b), (x2 + a, y2 + b), (x2 - a, y2 - b), (x - a, y - b)])
        }
        ("P", v) if v.len() >= 6 && v.len() % 2 == 0 => poligono(v.chunks(2).map(|p| (p[0], p[1]))),
        _ => bail!("pieza que no entiendo: {t}"),
    })
}

fn espejo(v: &[Paso]) -> Vec<Paso> {
    let e = |p: P| (100.0 - p.0, p.1);
    v.iter().map(|p| match *p { M(a) => M(e(a)), L(a) => L(e(a)), C(a, b, c) => C(e(a), e(b), e(c)), Z => Z }).collect()
}

/// Lee las piezas de un emblema, separadas por «;».
pub fn leer(t: &str) -> Result<Vec<Capa>> {
    let mut v = vec![];
    for x in t.split(';').map(str::trim).filter(|x| !x.is_empty()) {
        let cuerpo = x.trim_start_matches(['x', '-']);
        let marcas = &x[..x.len() - cuerpo.len()];
        let recorta = marcas.contains('-');
        let pasos = pieza(cuerpo)?;
        if marcas.contains('x') {
            v.push(Capa { recorta, pasos: espejo(&pasos) });
        }
        v.push(Capa { recorta, pasos });
    }
    Ok(v)
}

impl Capa {
    /// `["+" o "-", trazo SVG]`, como lo dibujan los widgets.
    pub fn json(&self) -> serde_json::Value {
        let f = |p: &P| format!("{:.1} {:.1}", p.0, p.1);
        let d: String = self.pasos.iter().map(|p| match p {
            M(a) => format!("M{}", f(a)),
            L(a) => format!("L{}", f(a)),
            C(a, b, c) => format!("C{} {} {}", f(a), f(b), f(c)),
            Z => "Z".into(),
        }).collect();
        serde_json::json!([if self.recorta { "-" } else { "+" }, d])
    }
}

/// Pinta el emblema centrado en (x, y) con ese lado y la tinta que ya tenga el lienzo.
pub fn pintar(c: &Context, capas: &[Capa], (x, y): P, lado: f64, [r, g, b]: [f64; 3], a: f64) -> Result<()> {
    c.save()?;
    c.push_group();
    c.translate(x - lado / 2.0, y - lado / 2.0);
    c.scale(lado / 100.0, lado / 100.0);
    c.set_fill_rule(FillRule::EvenOdd);
    c.set_source_rgb(r, g, b);
    for k in capas {
        c.set_operator(if k.recorta { Operator::DestOut } else { Operator::Over });
        c.new_path();
        for p in &k.pasos {
            match *p {
                M((x, y)) => c.move_to(x, y),
                L((x, y)) => c.line_to(x, y),
                C(a, b, d) => c.curve_to(a.0, a.1, b.0, b.1, d.0, d.1),
                Z => c.close_path(),
            }
        }
        c.fill()?;
    }
    c.pop_group_to_source()?;
    c.paint_with_alpha(a)?;
    c.restore()?;
    Ok(())
}
