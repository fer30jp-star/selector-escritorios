//! Tema Naruto: pergamino, cinta de la banda ninja, cursor kunai, Konsole y pantalla de arranque.

use std::f64::consts::PI;
use std::fmt::Write as _;

use anyhow::Result;
use cairo::{Context, LineCap, LineJoin};

use crate::comun::*;

const NARANJA: &str = "#ff7a00";
const TINTA: &str = "#241a12";
const PAPEL: &str = "#efe0bd";
const PAPEL2: &str = "#dcc896";
const MARINO: &str = "#1d3557";
const ACERO: &str = "#c3cad0";
const MADERA: &str = "#6b3a1e";
const ROJO: &str = "#c8202f";
const HOJA: &str = "#5f8f3e";
const CREMA: &str = "#f7ecd2";
const OCRE: &str = "#b54f00";

pub fn generar() -> Result<()> {
    let s = compartido()?;
    escribir(s.join("color-schemes/Naruto.colors"), esquema_apps())?;
    plasma()?;
    ventanas()?;
    cursor()?;

    let base = ["#1b1512", "#d7393e", "#7fb35a", "#f2b632", "#4f86c6", "#a978c9", "#4fb0a5", "#f0e2c0"];
    let vivos = ["#6a5a48", "#ff5a5f", "#9fd37a", "#ffcf5c", "#78aeea", "#c79be3", "#74d1c5", "#fff6e0"];
    let mut k = consola("Background", "#16110e") + &consola("BackgroundIntense", "#211a15") + &consola("Foreground", "#f0e2c0") + &consola("ForegroundIntense", NARANJA);
    for i in 0..8 {
        k += &consola(&format!("Color{i}"), base[i]);
        k += &consola(&format!("Color{i}Intense"), vivos[i]);
    }
    escribir(s.join("konsole/Naruto.colorscheme"), k + "[General]\nDescription=Naruto\nOpacity=0.92\nBlur=true\n")?;
    escribir(s.join("konsole/Naruto.profile"), "[Appearance]\nColorScheme=Naruto\n\n[General]\nName=Naruto\nParent=FALLBACK/\n")?;

    let l = s.join("plasma/look-and-feel/Naruto");
    escribir(l.join("metadata.json"), meta_apariencia("Naruto", "Naruto"))?;
    escribir(
        l.join("contents/defaults"),
        "[kdeglobals][General]\nColorScheme=Naruto\n\n[plasmarc][Theme]\nname=Naruto\n\n[kcminputrc][Mouse]\ncursorTheme=Naruto-cursors\n\n[kwinrc][org.kde.kdecoration2]\nlibrary=org.kde.kwin.aurorae.v2\ntheme=__aurorae__svg__Naruto\n\n[KSplash]\nTheme=Naruto\n",
    )?;
    escribir(l.join("contents/splash/Splash.qml"), include_str!("arranque/naruto.qml"))?;
    println!("tema Naruto ok");
    Ok(())
}

// ---------------------------------------------------------------- colores

/// `resto`: activo, enlace y positivo.
fn grupo(fondo: &str, otro: &str, letra: &str, suave: &str, [activo, enlace, bien]: [&str; 3]) -> String {
    lineas_color(&[
        ("BackgroundNormal", fondo), ("BackgroundAlternate", otro), ("DecorationFocus", NARANJA), ("DecorationHover", "#ff9a3c"),
        ("ForegroundNormal", letra), ("ForegroundInactive", suave), ("ForegroundActive", activo), ("ForegroundLink", enlace),
        ("ForegroundVisited", "#b08968"), ("ForegroundNegative", "#e5484d"), ("ForegroundNeutral", "#f2b632"), ("ForegroundPositive", bien),
    ])
}

/// Tinta oscura y naranja.
fn oscuro(a: &str, b: &str) -> String {
    grupo(a, b, CREMA, "#a5967c", [NARANJA, "#e8862a", "#7fb35a"])
}

/// Pergamino con letra de tinta.
fn claro(a: &str, b: &str) -> String {
    grupo(a, b, TINTA, "#7a6448", [OCRE, "#a8480a", "#3f7a2a"])
}

fn esquema([ventana, vista, boton, globo, complemento, cabecera]: [String; 6]) -> String {
    let sel = grupo("#d85f00", "#b54f00", "#fff6e4", "#ffe0bd", ["#ffffff", "#ffffff", "#7fb35a"]);
    let mut t = EFECTOS.to_string();
    for (k, v) in [("Window", ventana), ("View", vista), ("Button", boton), ("Selection", sel), ("Tooltip", globo), ("Complementary", complemento), ("Header", cabecera)] {
        let _ = write!(t, "[Colors:{k}]\n{v}\n\n");
    }
    let _ = write!(
        t,
        "[General]\nColorScheme=Naruto\nName=Naruto\nshadeSortColumn=true\n\n[KDE]\ncontrast=6\n\n[WM]\nactiveBackground={}\nactiveBlend={}\nactiveForeground={}\ninactiveBackground=38,32,27\ninactiveBlend=38,32,27\ninactiveForeground=150,138,120\n",
        rgb(MARINO),
        rgb(NARANJA),
        rgb(CREMA)
    );
    t
}

fn esquema_apps() -> String {
    esquema([
        oscuro("#211a15", "#2b221b"),
        oscuro("#181310", "#211a15"),
        oscuro("#332820", "#423329"),
        oscuro("#181310", "#2b221b"),
        oscuro("#181310", "#211a15"),
        oscuro("#1a2a42", "#22334d"),
    ])
}

fn esquema_plasma() -> String {
    esquema([claro(PAPEL, PAPEL2), claro(CREMA, PAPEL), claro(PAPEL2, "#cdb880"), claro(CREMA, PAPEL), oscuro("#211a15", "#2b221b"), claro(PAPEL, PAPEL2)])
}

// ---------------------------------------------------------------- tema de Plasma

const W: f64 = 160.0;
const H: f64 = 80.0;

/// El mismo margen por los cuatro lados.
fn r(a: f64) -> Esquinas {
    [(a, a); 4]
}

/// Pergamino: varillas de madera arriba y abajo, papel en medio.
fn pergamino(k: f64) -> Vec<Capa<'static>> {
    let mut v = vec![
        ("#4a2a14", 1.0, q(3., k - 1., 3., k - 1., 3., k - 1., 3., k - 1.)),
        (PAPEL2, 1.0, q(4., k - 1., 4., k - 1., 4., k - 1., 4., k - 1.)),
        (PAPEL, 1.0, q(7., k + 2., 7., k + 2., 7., k + 2., 7., k + 2.)),
    ];
    for y in [0.0, H - k] {
        for (c, a, b) in [("#3a1d0e", 0.0, k), (MADERA, 1.0, k - 1.0), ("#8f5430", 2.5, k * 0.5), ("#a9683e", 3.5, k * 0.34)] {
            v.push((c, 1.0, q(0., y + a, 0., y + a, 0., H - y - b, 0., H - y - b)));
        }
        // remates de las varillas
        for x in [0.0, W - 7.0] {
            v.push(("#b8862f", 1.0, q(x, y, W - x - 7., y, W - x - 7., H - y - k, x, H - y - k)));
            v.push(("#e3b75a", 1.0, q(x + 2., y + 2., W - x - 5., y + 2., W - x - 5., H - y - k + 4., x + 2., H - y - k + 4.)));
        }
    }
    v
}

/// Pergamino desenrollado en horizontal: varillas a izquierda y derecha.
fn pergamino_tumbado(k: f64) -> Vec<Capa<'static>> {
    let m = k - 1.0;
    let mut v = vec![
        (PAPEL2, 1.0, q(m, 2., m, 2., m, 2., m, 2.)),
        (PAPEL, 1.0, q(m, 4., m, 4., m, 4., m, 4.)),
        ("#4a2a14", 1.0, q(m, 2., m, 2., m, H - 3., m, H - 3.)),
        ("#4a2a14", 1.0, q(m, H - 3., m, H - 3., m, 2., m, 2.)),
    ];
    for x in [0.0, W - k] {
        for (c, a, b) in [("#3a1d0e", 0.0, k), (MADERA, 1.0, k - 1.0), ("#8f5430", 2.5, k * 0.6), ("#a9683e", 4.0, k * 0.4)] {
            v.push((c, 1.0, q(x + a, 0., W - x - b, 0., W - x - b, 0., x + a, 0.)));
        }
        for y in [0.0, H - 6.0] {
            v.push(("#d9a441", 1.0, q(x + 1., y, W - x - k + 1., y, W - x - k + 1., H - y - 6., x + 1., H - y - 6.)));
        }
    }
    v
}

fn plasma() -> Result<()> {
    let d = compartido()?.join("plasma/desktoptheme/Naruto");
    escribir(d.join("colors"), esquema_plasma())?;
    escribir(d.join("metadata.json"), meta_plasma("Naruto", "Naruto"))?;
    let en = |carpetas: &[&str], f: &str| carpetas.iter().map(|x| d.join(format!("{x}{f}.svgz"))).collect::<Vec<_>>();
    const TODAS: [&str; 3] = ["", "solid/", "translucent/"];
    type Marco<'a> = (&'a str, &'a [Capa<'a>]);
    let lista = |rutas: Vec<_>, b, m, marcos: &[Marco]| {
        let mut s = Svg::medida(W as i64, H as i64);
        for (n, capas) in marcos {
            s.marco(n, capas, b, Some(m));
        }
        s.guardar(&rutas)
    };

    let hoja = pergamino(12.0);
    let (b, m) = ([16, 18, 16, 18], [18, 22, 18, 22]);
    for f in ["dialogs/background", "widgets/background"] {
        lista(en(&TODAS, f), b, m, &[("", &hoja)])?;
    }
    // en los globos el papel deja ver un poco lo de detrás
    let fina: Vec<Capa> = hoja.iter().map(|&(c, a, e)| (c, if [PAPEL, PAPEL2].contains(&c) { 0.86 } else { a }, e)).collect();
    lista(en(&["", "translucent/"], "dialogs/background"), b, m, &[("", &fina)])?;
    lista(en(&[""], "widgets/translucentbackground"), b, m, &[("", &hoja)])?;
    lista(
        en(&TODAS, "widgets/tooltip"),
        [8; 4],
        [10, 8, 10, 8],
        &[("", &[("#4a2a14", 1.0, r(0.)), (CREMA, 1.0, r(2.)), (PAPEL2, 1.0, r(3.)), (CREMA, 1.0, r(4.))])],
    )?;

    // paneles: el papel corre en horizontal (arriba/abajo) o en vertical (lados)
    let (tumbado, de_pie) = (pergamino_tumbado(14.0), pergamino(14.0));
    let mut s = Svg::medida(W as i64, H as i64);
    for p in ["", "north", "south"] {
        s.marco(p, &tumbado, [20, 8, 20, 8], Some([20, 4, 20, 4]));
    }
    for p in ["west", "east"] {
        s.marco(p, &de_pie, [16, 20, 16, 20], Some([6, 20, 6, 20]));
    }
    s.guardar(&en(&TODAS, "widgets/panel-background"))?;

    let b = [6; 4];
    let tareas: [Marco; 6] = [
        ("normal", &[]),
        ("minimized", &[]),
        ("hover", &[(NARANJA, 0.3, r(1.))]),
        ("focus", &[(OCRE, 1.0, r(1.)), ("#ff9a3c", 1.0, r(3.))]),
        ("attention", &[(ROJO, 0.8, r(1.))]),
        ("progress", &[(HOJA, 0.5, r(1.))]),
    ];
    let mut s = Svg::medida(W as i64, H as i64);
    for (n, capas) in tareas {
        s.marco(n, capas, b, Some([4; 4]));
    }
    for e in ["north", "south", "east", "west"] {
        for (n, capas) in &tareas[..5] {
            s.marco(&format!("{e}-{n}"), capas, b, Some([4; 4]));
        }
    }
    s.guardar(&en(&[""], "widgets/tasks"))?;

    let m = [6, 4, 6, 4];
    lista(
        en(&[""], "widgets/viewitem"),
        b,
        m,
        &[
            ("normal", &[]),
            ("hover", &[(NARANJA, 0.28, r(0.))]),
            ("selected", &[(OCRE, 0.9, r(0.)), ("#ffb066", 1.0, r(1.5))]),
            ("selected+hover", &[(OCRE, 1.0, r(0.)), ("#ffc080", 1.0, r(1.5))]),
        ],
    )?;
    lista(
        en(&[""], "widgets/listitem"),
        b,
        m,
        &[
            ("normal", &[]),
            ("hover", &[(NARANJA, 0.25, r(0.))]),
            ("pressed", &[(NARANJA, 0.5, r(0.))]),
            ("section", &[(MADERA, 0.18, r(0.))]),
            ("active", &[(NARANJA, 0.4, r(0.))]),
        ],
    )?;
    lista(
        en(&[""], "widgets/button"),
        b,
        [8, 4, 8, 4],
        &[
            ("normal", &[(MADERA, 1.0, r(0.)), (CREMA, 1.0, r(1.5))]),
            ("pressed", &[(MADERA, 1.0, r(0.)), ("#ffb066", 1.0, r(1.5))]),
            ("hover", &[(OCRE, 1.0, r(0.)), ("#ffd9a8", 1.0, r(2.))]),
            ("focus", &[(OCRE, 1.0, r(0.)), (CREMA, 1.0, r(2.))]),
            ("toolbutton-hover", &[(NARANJA, 0.35, r(0.))]),
            ("toolbutton-pressed", &[(NARANJA, 0.6, r(0.))]),
            ("toolbutton-focus", &[(OCRE, 0.8, r(0.)), (CREMA, 1.0, r(1.5))]),
        ],
    )?;
    lista(
        en(&[""], "widgets/lineedit"),
        b,
        [6; 4],
        &[
            ("base", &[(MADERA, 1.0, r(0.)), (CREMA, 1.0, r(1.5))]),
            ("hover", &[(OCRE, 1.0, r(0.)), (CREMA, 1.0, r(1.5))]),
            ("focus", &[(NARANJA, 1.0, r(0.)), (CREMA, 1.0, r(1.5))]),
        ],
    )?;
    let mut s = Svg::medida(W as i64, H as i64);
    s.marco("header", &[(MADERA, 0.5, q(0., H - 2., 0., H - 2., 0., 0., 0., 0.))], b, Some([6, 6, 6, 8]));
    s.marco("footer", &[(MADERA, 0.5, q(0., 0., 0., 0., 0., H - 2., 0., H - 2.))], b, Some([6, 8, 6, 6]));
    s.guardar(&en(&[""], "widgets/plasmoidheading"))
}

// ---------------------------------------------------------------- ventanas: cinta de la banda ninja

const T: i64 = 34;

fn decoracion(pre: &str, tela: &str, filo: &str) -> String {
    let mut t = String::new();
    let mut celda = |n: &str, x: i64, y: i64, w: i64, h: i64, cuerpo: String| {
        let _ = write!(t, r#"<g id="{pre}-{n}"><rect x="{x}" y="{y}" width="{w}" height="{h}" fill="{tela}"/>{cuerpo}</g>"#);
    };
    let barra = |x: i64, w: i64| {
        format!(
            r##"<rect x="{x}" y="0" width="{w}" height="5" fill="#fff" fill-opacity=".07"/><rect x="{x}" y="{}" width="{w}" height="1" fill="#000" fill-opacity=".3"/><rect x="{x}" y="{}" width="{w}" height="3" fill="{filo}"/>"##,
            T - 7,
            T - 3
        )
    };
    for (n, x, w) in [("topleft", 0, 2), ("top", 200, 100), ("topright", 398, 2)] {
        celda(n, x, 0, w, T, barra(x, w));
    }
    for (n, x) in [("left", 0), ("right", 398)] {
        celda(n, x, T, 2, 100, format!(r#"<rect x="{x}" y="{T}" width="2" height="100" fill="{filo}"/>"#));
    }
    celda("center", 200, T, 100, 100, String::new());
    let y = T + 100;
    for (n, x, w) in [("bottomleft", 0, 2), ("bottom", 200, 100), ("bottomright", 398, 2)] {
        celda(n, x, y, w, 3, format!(r#"<rect x="{x}" y="{y}" width="{w}" height="3" fill="{filo}"/>"#));
    }
    t
}

/// Placa de acero con remaches, como la de la banda.
fn boton(nombre: &str, vivo: &str, dibujo: impl Fn(&str) -> String) -> Result<()> {
    let mut t = String::from(r#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="50" viewBox="0 0 200 50">"#);
    let estados = [("active", ACERO, TINTA), ("inactive", "#5d564d", "#2b2520"), ("hover", vivo, "#fff8e8"), ("pressed", TINTA, vivo), ("deactivated", "#443d35", "#2b2520")];
    for (k, (estado, fondo, letra)) in estados.into_iter().enumerate() {
        let _ = write!(
            t,
            r##"<g id="{estado}-center" transform="translate({},0)"><rect width="24" height="24" fill="#000" fill-opacity="0"/><rect x="1" y="1" width="22" height="22" rx="5" fill="#0d1726"/><rect x="2" y="2" width="20" height="20" rx="4" fill="{fondo}"/><rect x="3" y="3" width="18" height="8" rx="3" fill="#fff" fill-opacity=".22"/>{}</g>"##,
            k * 30,
            dibujo(letra)
        );
    }
    escribir(compartido()?.join(format!("aurorae/themes/Naruto/{nombre}.svg")), t + "</svg>")
}

fn puntos(v: impl Iterator<Item = (f64, f64)>) -> String {
    v.map(|(r, a)| format!("{:.2},{:.2}", 12.0 + r * a.cos(), 12.0 + r * a.sin())).collect::<Vec<_>>().join(" ")
}

fn shuriken(f: &str) -> String {
    let p = puntos((0..8).map(|i| (if i % 2 == 0 { 8.6 } else { 3.0 }, PI / 4.0 + f64::from(i) * PI / 4.0)));
    format!(r#"<path fill-rule="evenodd" fill="{f}" d="M{p} Z M13.8,12 a1.8,1.8 0 1,0 -3.6,0 a1.8,1.8 0 1,0 3.6,0 Z"/>"#)
}

fn espiral(f: &str, r: f64, vueltas: f64) -> String {
    let p = puntos((0..61).map(f64::from).map(|i| (r * i / 60.0, i / 60.0 * vueltas * 2.0 * PI)));
    format!(r#"<path d="M{p}" fill="none" stroke="{f}" stroke-width="2" stroke-linecap="round"/>"#)
}

fn ventanas() -> Result<()> {
    let a = compartido()?.join("aurorae/themes/Naruto");
    let (activa, apagada) = ((MARINO, NARANJA), ("#2b2520", "#5a4c3c"));
    let mut t = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="400" height="500" viewBox="0 0 400 500">{}<g transform="translate(0,160)">{}</g>"#,
        decoracion("decoration", activa.0, activa.1),
        decoracion("decoration-inactive", apagada.0, apagada.1)
    );
    for (pre, y, (tela, filo)) in [("decoration-maximized", 330, activa), ("decoration-maximized-inactive", 390, apagada)] {
        let _ = write!(
            t,
            r#"<g id="{pre}-center" transform="translate(0,{y})"><rect width="400" height="{T}" fill="{tela}"/><rect y="{}" width="400" height="2" fill="{filo}"/></g>"#,
            T - 2
        );
    }
    escribir(a.join("decoration.svg"), t + &estirados() + "</svg>")?;
    boton("close", ROJO, shuriken)?;
    boton("maximize", NARANJA, |f| espiral(f, 7.0, 2.2))?;
    boton("restore", NARANJA, |f| espiral(f, 5.5, 1.6))?;
    boton("minimize", HOJA, |f| {
        format!(
            r#"<polygon points="4,12 11,8.500 13,11 13,13 11,15.500" fill="{f}"/><rect x="13" y="11.200" width="4" height="1.600" fill="{f}"/><circle cx="18.500" cy="12" r="1.600" fill="none" stroke="{f}" stroke-width="1.200"/>"#
        )
    })?;
    boton("keepabove", NARANJA, |f| format!(r#"<polygon points="12,6 18,17 6,17" fill="{f}"/>"#))?;
    boton("keepbelow", NARANJA, |f| format!(r#"<polygon points="12,18 18,7 6,7" fill="{f}"/>"#))?;
    boton("alldesktops", NARANJA, |f| format!(r#"<circle cx="12" cy="12" r="4" fill="{f}"/>"#))?;
    escribir(a.join("metadata.desktop"), desktop_ventanas("Naruto", "Naruto"))?;
    escribir(a.join("metadata.json"), meta_ventanas("Naruto", "Naruto"))?;
    escribir(a.join("Narutorc"), aurorae_rc("247,236,210", "150,138,120"))
}

// ---------------------------------------------------------------- cursor: kunai

fn kunai(c1: &'static str, c2: &'static str, filo: &'static str) -> impl Fn(&Context) -> Result<()> {
    move |x| {
        x.set_line_join(LineJoin::Round);
        x.set_line_cap(LineCap::Round);
        let hoja: [P; 4] = [(1.5, 1.5), (16., 7.5), (15., 15.), (7.5, 16.)];
        // mango y sus vueltas de cuerda
        for (c, g) in [(filo, 6.4), ("#f4ead2", 3.6)] {
            x.move_to(14.5, 14.5);
            x.line_to(23.0, 23.0);
            tinta(x, c);
            x.set_line_width(g);
            x.stroke()?;
        }
        x.set_line_width(0.9);
        tinta(x, "#8a6b3f");
        for k in 0..4 {
            let a = 16.5 + f64::from(k) * 2.0;
            x.move_to(a - 1.6, a + 1.2);
            x.line_to(a + 1.2, a - 1.6);
            x.stroke()?;
        }
        // argolla
        for (c, g) in [(filo, 4.6), (c2, 2.0)] {
            x.new_path();
            x.arc(27.0, 27.0, 3.6, 0.0, 7.0);
            tinta(x, c);
            x.set_line_width(g);
            x.stroke()?;
        }
        ruta(x, &hoja);
        tinta(x, filo);
        x.set_line_width(2.6);
        x.stroke_preserve()?;
        tinta(x, c2);
        x.fill()?;
        ruta(x, &[(1.5, 1.5), (16., 7.5), (12., 12.)]);
        tinta(x, c1);
        x.fill()?;
        Ok(())
    }
}

fn cursor() -> Result<()> {
    let flecha = xcursor(kunai("#5c6670", "#2c3238", "#fff4dc"), (2.0, 2.0))?;
    let mano = xcursor(kunai("#ff9a3c", "#e05e00", "#241a12"), (2.0, 2.0))?;
    instalar_cursor("Naruto-cursors", "Naruto", "", &flecha, &mano)
}
