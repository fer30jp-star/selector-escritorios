//! Temas Caelestia (cristal claro) y Caelestia-Oscuro (cristal negro).

use std::fmt::{self, Write as _};

use anyhow::Result;
use cairo::{Context, LinearGradient, LineJoin};

use crate::comun::*;

struct Paleta {
    id: &'static str,
    nombre: &'static str,
    texto: &'static str,
    suave: &'static str,
    acento: &'static str,
    cian: &'static str,
    rosa: &'static str,
    lila: &'static str,
    rojo: &'static str,
    ambar: &'static str,
    verde: &'static str,
    /// Fondos, del más hondo al más alto.
    fondo: [&'static str; 4],
    sel: &'static str,
    sobresel: &'static str,
    vidrio: &'static str,
    canto: &'static str,
    alfa: f64,
    brillo: f64,
    contraste: f64,
    intensidad: f64,
    barra: &'static str,
    abarra: f64,
    cursor: [&'static str; 3],
    consola: &'static str,
    aconsola: f64,
    /// Negro y blanco de la consola.
    ansi: [&'static str; 2],
}

const CLARO: Paleta = Paleta {
    id: "Caelestia",
    nombre: "Caelestia",
    texto: "#1d2033",
    suave: "#5d6380",
    acento: "#4b5bd6",
    cian: "#157f9c",
    rosa: "#c2558f",
    lila: "#7d6fe0",
    rojo: "#cf3b52",
    ambar: "#a86a00",
    verde: "#26865a",
    fondo: ["#fafbff", "#eef1fc", "#e1e6f7", "#d3daf0"],
    sel: "#4b5bd6",
    sobresel: "#ffffff",
    vidrio: "#eef2ff",
    canto: "#ffffff",
    alfa: 0.58,
    brillo: 0.75,
    contraste: 0.25,
    intensidad: 1.15,
    barra: "#eef2ff",
    abarra: 0.86,
    cursor: ["#ffffff", "#dfe6ff", "#39406b"],
    consola: "#f2f5ff",
    aconsola: 0.8,
    ansi: ["#2a2e45", "#8087a5"],
};

const OSCURO: Paleta = Paleta {
    id: "Caelestia-Oscuro",
    nombre: "Caelestia oscuro",
    texto: "#ece9f4",
    suave: "#8f8c9e",
    acento: "#b9b4ff",
    cian: "#84dcec",
    rosa: "#f3a6cf",
    lila: "#b9b4ff",
    rojo: "#ff7a8c",
    ambar: "#f5cf86",
    verde: "#8fe0b0",
    fondo: ["#060608", "#0c0c10", "#17171d", "#24242d"],
    sel: "#4a4590",
    sobresel: "#ffffff",
    vidrio: "#050507",
    canto: "#ffffff",
    alfa: 0.66,
    brillo: 0.16,
    contraste: 0.2,
    intensidad: 0.8,
    barra: "#08080b",
    abarra: 0.88,
    cursor: ["#23232c", "#050507", "#f2f0fa"],
    consola: "#050507",
    aconsola: 0.72,
    ansi: ["#1b1b22", "#d8d5e2"],
};

pub fn generar() -> Result<()> {
    tema(&CLARO)?;
    tema(&OSCURO)
}

fn tema(p: &Paleta) -> Result<()> {
    let s = compartido()?;
    let (n, nombre) = (p.id, p.nombre);
    escribir(s.join(format!("color-schemes/{n}.colors")), esquema(p))?;
    plasma(p)?;
    ventanas(p)?;

    let [c1, c2, borde] = p.cursor;
    let flecha = xcursor(flecha(c1, c2, borde), (2.0, 2.0))?;
    let mano = xcursor(self::flecha(p.lila, p.cian, borde), (2.0, 2.0))?;
    instalar_cursor(&format!("{n}-cursors"), nombre, "", &flecha, &mano)?;

    let mut k = consola("Background", p.consola) + &consola("BackgroundIntense", p.fondo[2]) + &consola("Foreground", p.texto) + &consola("ForegroundIntense", p.acento);
    for (i, h) in [p.ansi[0], p.rojo, p.verde, p.ambar, p.lila, p.rosa, p.cian, p.ansi[1]].into_iter().enumerate() {
        k += &consola(&format!("Color{i}"), h);
        k += &consola(&format!("Color{i}Intense"), &mezcla(h, p.texto, 0.28));
    }
    escribir(s.join(format!("konsole/{n}.colorscheme")), k + &format!("[General]\nDescription={nombre}\nOpacity={}\nBlur=true\n", p.aconsola))?;
    escribir(s.join(format!("konsole/{n}.profile")), format!("[Appearance]\nColorScheme={n}\n\n[General]\nName={n}\nParent=FALLBACK/\n"))?;

    let l = s.join(format!("plasma/look-and-feel/{n}"));
    escribir(l.join("metadata.json"), meta_apariencia(n, nombre))?;
    escribir(
        l.join("contents/defaults"),
        format!(
            "[kdeglobals][General]\nColorScheme={n}\n\n[plasmarc][Theme]\nname={n}\n\n[kcminputrc][Mouse]\ncursorTheme={n}-cursors\n\n[kwinrc][org.kde.kdecoration2]\nlibrary=org.kde.kwin.aurorae.v2\ntheme=__aurorae__svg__{n}\n\n[KSplash]\nTheme={n}\n"
        ),
    )?;
    let mut arranque = include_str!("arranque/caelestia.qml").to_string();
    for (a, b) in [("@FONDO0@", p.fondo[0]), ("@FONDO2@", p.fondo[2]), ("@LILA@", p.lila), ("@CIAN@", p.cian), ("@ROSA@", p.rosa), ("@ACENTO@", p.acento)] {
        arranque = arranque.replace(a, b);
    }
    escribir(l.join("contents/splash/Splash.qml"), arranque)?;
    println!("tema {n} ok");
    Ok(())
}

// ---------------------------------------------------------------- colores

fn esquema(p: &Paleta) -> String {
    let (ac, tx) = (p.acento, p.texto);
    let realce = mezcla(ac, tx, 0.2);
    let grupo = |fondo, otro, letra, suave| {
        lineas_color(&[
            ("BackgroundNormal", fondo), ("BackgroundAlternate", otro), ("DecorationFocus", ac), ("DecorationHover", &realce),
            ("ForegroundNormal", letra), ("ForegroundInactive", suave), ("ForegroundActive", ac), ("ForegroundLink", p.cian),
            ("ForegroundVisited", p.rosa), ("ForegroundNegative", p.rojo), ("ForegroundNeutral", p.ambar), ("ForegroundPositive", p.verde),
        ])
    };
    let [f0, f1, f2, f3] = p.fondo;
    let mut t = EFECTOS.to_string();
    for (k, v) in [
        ("Window", grupo(f1, f2, tx, p.suave)),
        ("View", grupo(f0, f1, tx, p.suave)),
        ("Button", grupo(f2, f3, tx, p.suave)),
        ("Selection", grupo(p.sel, p.sel, p.sobresel, p.sobresel)),
        ("Tooltip", grupo(f0, f1, tx, p.suave)),
        ("Complementary", grupo("#0b0b0f", "#141419", "#e9e6f2", "#9794a6")),
        ("Header", grupo(f1, f2, tx, p.suave)),
    ] {
        let _ = write!(t, "[Colors:{k}]\n{v}\n\n");
    }
    let (f1, n) = (rgb(f1), p.id);
    let _ = write!(
        t,
        "[General]\nColorScheme={n}\nName={}\nshadeSortColumn=true\n\n[KDE]\ncontrast=4\n\n[WM]\nactiveBackground={f1}\nactiveBlend={}\nactiveForeground={}\ninactiveBackground={f1}\ninactiveBlend={f1}\ninactiveForeground={}\n",
        p.nombre,
        rgb(ac),
        rgb(tx),
        rgb(p.suave)
    );
    t
}

// ---------------------------------------------------------------- marcos redondeados en 9 piezas

const W: i64 = 160;

/// Capa de cristal: color, opacidad, hundido, radio y grosor del borde (0 si es relleno).
type Vidrio<'a> = (&'a str, f64, i64, i64, f64);

/// Número que se escribe como en Python: los enteros sin punto y los decimales siempre con él.
#[derive(Clone, Copy)]
enum Num {
    E(i64),
    D(f64),
}

impl Num {
    fn f(self) -> f64 {
        match self {
            Num::E(n) => n as f64,
            Num::D(n) => n,
        }
    }
}

impl fmt::Display for Num {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Num::E(n) => write!(f, "{n}"),
            Num::D(n) => write!(f, "{n:?}"),
        }
    }
}

/// Añade un marco de esquinas redondeadas con bordes de `c` por los cuatro lados.
fn marco(s: &mut Svg, prefijo: &str, capas: &[Vidrio], c: i64, margenes: [i64; 4]) {
    use Num::{D, E};
    let pre = if prefijo.is_empty() { String::new() } else { format!("{prefijo}-") };
    let cortes = [0, c, W - c, W];
    for (j, fila) in PIEZAS.iter().enumerate() {
        for (i, nombre) in fila.iter().enumerate() {
            let (x0, x1, y0, y1) = (cortes[i], cortes[i + 1], cortes[j], cortes[j + 1]);
            let mut g = s.abrir(&pre, nombre, x0, y0, x1, y1);
            for &(color, op, n, r, lw) in capas {
                let n2 = n as f64 + lw / 2.0;
                let k = if c as f64 - n2 < r as f64 { D(c as f64 - n2) } else { E(r) };
                if i != 1 && j != 1 {
                    let eje = |dir: bool| {
                        move |v: Num| match (dir, v) {
                            (true, v) => v,
                            (false, E(v)) => E(W - v),
                            (false, D(v)) => D(W as f64 - v),
                        }
                    };
                    let (x, y) = (eje(i == 0), eje(j == 0));
                    let giro = u8::from((i == 0) == (j == 0));
                    let fin = D(n2 + k.f());
                    let arco = format!("L{},{} A{k},{k} 0 0 {giro} {},{}", x(D(n2)), y(fin), x(fin), y(D(n2)));
                    let _ = if lw != 0.0 {
                        write!(
                            g,
                            r#"<path d="M{},{} {arco} L{},{}" fill="none" stroke="{color}" stroke-opacity="{op}" stroke-width="{lw}"/>"#,
                            x(D(n2)), y(E(c)), x(E(c)), y(D(n2))
                        )
                    } else {
                        write!(
                            g,
                            r#"<path d="M{},{} {arco} L{},{} L{},{} Z" fill="{color}" fill-opacity="{op}"/>"#,
                            x(E(n)), y(E(c)), x(E(c)), y(E(n)), x(E(c)), y(E(c))
                        )
                    };
                } else {
                    let hundir = |k: usize, lado: usize| if k == lado { n as f64 } else { 0.0 };
                    let (mut a0, mut a1) = (x0 as f64 + hundir(i, 0), x1 as f64 - hundir(i, 2));
                    let (mut b0, mut b1) = (y0 as f64 + hundir(j, 0), y1 as f64 - hundir(j, 2));
                    if lw != 0.0 {
                        match (i, j) {
                            (0, _) => a1 = a0 + lw,
                            (2, _) => a0 = a1 - lw,
                            (_, 0) => b1 = b0 + lw,
                            (_, 2) => b0 = b1 - lw,
                            _ => continue,
                        }
                    }
                    let _ = write!(g, r#"<rect x="{a0}" y="{b0}" width="{}" height="{}" fill="{color}" fill-opacity="{op}"/>"#, a1 - a0, b1 - b0);
                }
            }
            s.pieza(&g);
        }
    }
    s.cerrar(&pre, Some(margenes));
}

// ---------------------------------------------------------------- tema de Plasma (toma los colores del esquema)

fn plasma(p: &Paleta) -> Result<()> {
    let d = compartido()?.join(format!("plasma/desktoptheme/{}", p.id));
    escribir(d.join("metadata.json"), meta_plasma(p.id, p.nombre))?;
    escribir(
        d.join("plasmarc"),
        format!(
            "[AdaptiveTransparency]\nenabled=true\n\n[BlurBehindEffect]\nenabled=true\n\n[ContrastEffect]\nenabled=true\ncontrast={}\nintensity={}\nsaturation=1.6\n",
            p.contraste, p.intensidad
        ),
    )?;
    let (tx, ac, brillo) = (p.texto, p.acento, p.brillo);
    let nuevo = || Svg::medida(W, W);
    let cuerpo = |a, r| [(p.vidrio, a, 0, r, 0.0), (p.canto, brillo, 0, r, 1.0), (p.canto, brillo * 0.35, 1, r - 1, 1.0)];
    // cada fondo va en tres versiones: normal, opaca (sin desenfoque) y translúcida
    let guarda = |f: &str, hace: &dyn Fn(&mut Svg, f64)| {
        [("", p.alfa), ("solid/", 0.97), ("translucent/", p.alfa)].into_iter().try_for_each(|(x, a)| {
            let mut s = nuevo();
            hace(&mut s, a);
            s.guardar(&[d.join(format!("{x}{f}.svgz"))])
        })
    };
    guarda("dialogs/background", &|s, a| marco(s, "", &cuerpo(a, 22), 26, [14; 4]))?;
    guarda("widgets/background", &|s, a| marco(s, "", &cuerpo(a, 22), 26, [14; 4]))?;
    guarda("widgets/tooltip", &|s, a| marco(s, "", &cuerpo(a.max(0.8), 14), 18, [10, 8, 10, 8]))?;
    let mut s = nuevo();
    marco(&mut s, "", &cuerpo(p.alfa * 0.8, 22), 26, [14; 4]);
    s.guardar(&[d.join("widgets/translucentbackground.svgz")])?;
    guarda("widgets/panel-background", &|s, a| {
        for n in ["", "north", "south"] {
            marco(s, n, &cuerpo(a, 22), 26, [8, 5, 8, 5]);
        }
        // sin borde: se funde con el marco de la pantalla
        for n in ["west", "east"] {
            marco(s, n, &[(p.vidrio, a, 0, 22, 0.0)], 26, [5, 8, 5, 8]);
        }
    })?;

    type Estado<'a> = (&'a str, &'a [Vidrio<'a>]);
    let juego = |f: &str, lista: &[Estado], b: i64, m: [i64; 4], prefijos: &[&str]| {
        let mut s = nuevo();
        for e in prefijos {
            for (n, capas) in lista {
                marco(&mut s, &format!("{e}{n}"), capas, b, m);
            }
        }
        s.guardar(&[d.join(format!("{f}.svgz"))])
    };
    let lleno = |c, a| (c, a, 0, 10, 0.0);
    let borde = |c, a, g| (c, a, 0, 10, g);
    let tarea = |c, a| (c, a, 3, 12, 0.0);
    juego(
        "widgets/tasks",
        &[
            ("normal", &[]),
            ("minimized", &[]),
            ("hover", &[tarea(tx, 0.12)]),
            ("focus", &[tarea(ac, 0.34)]),
            ("attention", &[tarea(p.rosa, 0.45)]),
            ("progress", &[tarea(p.cian, 0.4)]),
        ],
        16,
        [5; 4],
        &["", "north-", "south-", "east-", "west-"],
    )?;
    let m = [6, 5, 6, 5];
    juego(
        "widgets/viewitem",
        &[
            ("normal", &[]),
            ("hover", &[lleno(tx, 0.1)]),
            ("selected", &[lleno(ac, 0.3), borde(ac, 0.55, 1.0)]),
            ("selected+hover", &[lleno(ac, 0.4), borde(ac, 0.7, 1.0)]),
        ],
        14,
        m,
        &[""],
    )?;
    juego(
        "widgets/listitem",
        &[("normal", &[]), ("hover", &[lleno(tx, 0.1)]), ("pressed", &[lleno(ac, 0.4)]), ("section", &[lleno(tx, 0.06)]), ("active", &[lleno(ac, 0.28)])],
        14,
        m,
        &[""],
    )?;
    juego(
        "widgets/button",
        &[
            ("normal", &[lleno(tx, 0.09), borde(p.canto, brillo * 0.6, 1.0)]),
            ("pressed", &[lleno(ac, 0.45)]),
            ("hover", &[lleno(tx, 0.16), borde(ac, 0.7, 1.0)]),
            ("focus", &[borde(ac, 0.9, 1.5)]),
            ("toolbutton-hover", &[lleno(tx, 0.12)]),
            ("toolbutton-pressed", &[lleno(ac, 0.4)]),
            ("toolbutton-focus", &[borde(ac, 0.8, 1.5)]),
        ],
        14,
        [8, 5, 8, 5],
        &[""],
    )?;
    juego(
        "widgets/lineedit",
        &[("base", &[lleno(tx, 0.07), borde(p.canto, brillo * 0.6, 1.0)]), ("hover", &[borde(ac, 0.6, 1.0)]), ("focus", &[borde(ac, 0.95, 1.5)])],
        14,
        [8, 6, 8, 6],
        &[""],
    )?;
    juego("widgets/plasmoidheading", &[("header", &[]), ("footer", &[])], 14, [6; 4], &[""])
}

// ---------------------------------------------------------------- ventanas

/// Alto de la barra de título y radio de sus esquinas.
const T: i64 = 32;
const R: i64 = 14;

fn decoracion(p: &Paleta, pre: &str, a: f64, linea: f64) -> String {
    let (c, canto) = (p.barra, p.canto);
    let mut t = String::new();
    let mut celda = |n: &str, x: i64, y: i64, w: i64, h: i64, cuerpo: String| {
        let _ = write!(t, r##"<g id="{pre}-{n}"><rect x="{x}" y="{y}" width="{w}" height="{h}" fill="#000" fill-opacity="0"/>{cuerpo}</g>"##);
    };
    let (r5, q0) = (R as f64 - 0.5, 300);
    let (der, der5) = (q0 + R, (q0 + R) as f64 - 0.5);
    celda(
        "topleft", 0, 0, R, T,
        format!(
            r#"<path d="M0,{T} L0,{R} A{R},{R} 0 0 1 {R},0 L{R},{T} Z" fill="{c}" fill-opacity="{a}"/><path d="M.5,{T} L.5,{R} A{r5},{r5} 0 0 1 {R},.5" fill="none" stroke="{canto}" stroke-opacity="{linea}"/>"#
        ),
    );
    celda(
        "top", 100, 0, 100, T,
        format!(r#"<rect x="100" width="100" height="{T}" fill="{c}" fill-opacity="{a}"/><rect x="100" width="100" height="1" fill="{canto}" fill-opacity="{linea}"/>"#),
    );
    celda(
        "topright", q0, 0, R, T,
        format!(
            r#"<path d="M{der},{T} L{der},{R} A{R},{R} 0 0 0 {q0},0 L{q0},{T} Z" fill="{c}" fill-opacity="{a}"/><path d="M{der5},{T} L{der5},{R} A{r5},{r5} 0 0 0 {q0},.5" fill="none" stroke="{canto}" stroke-opacity="{linea}"/>"#
        ),
    );
    for (n, x) in [("left", 0), ("right", der - 1)] {
        celda(n, x, T, 1, 100, format!(r#"<rect x="{x}" y="{T}" width="1" height="100" fill="{canto}" fill-opacity="{linea}"/>"#));
    }
    celda("center", 100, T, 100, 100, String::new());
    let y = T + 100;
    for (n, x, w) in [("bottomleft", 0, 1), ("bottom", 100, 100), ("bottomright", der - 1, 1)] {
        celda(n, x, y, w, 1, format!(r#"<rect x="{x}" y="{y}" width="{w}" height="1" fill="{canto}" fill-opacity="{linea}"/>"#));
    }
    t
}

fn ventanas(p: &Paleta) -> Result<()> {
    let dir = compartido()?.join(format!("aurorae/themes/{}", p.id));
    let mut t = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="500" height="500" viewBox="0 0 500 500">{}<g transform="translate(0,160)">{}</g>"#,
        decoracion(p, "decoration", p.abarra, p.brillo),
        decoracion(p, "decoration-inactive", p.abarra * 0.8, p.brillo * 0.5)
    );
    for (pre, y) in [("decoration-maximized", 330), ("decoration-maximized-inactive", 390)] {
        let _ = write!(t, r#"<g id="{pre}-center" transform="translate(0,{y})"><rect width="400" height="{T}" fill="{}" fill-opacity="{}"/></g>"#, p.barra, p.abarra);
    }
    escribir(dir.join("decoration.svg"), t + &estirados() + "</svg>")?;

    for (nombre, color, signo) in [
        ("close", p.rosa, "M9.500,9.500 L14.500,14.500 M14.500,9.500 L9.500,14.500"),
        ("maximize", p.cian, "M9.500,14 L12,10 L14.500,14 Z"),
        ("restore", p.cian, "M9.500,10 L12,14 L14.500,10 Z"),
        ("minimize", p.lila, "M9,12 L15,12"),
        ("keepabove", p.verde, "M9,13.500 L12,10 L15,13.500"),
        ("keepbelow", p.verde, "M9,10.500 L12,14 L15,10.500"),
        ("alldesktops", p.ambar, "M12,11 L12,13"),
    ] {
        let apretado = mezcla(color, "#000000", 0.25);
        let mut t = String::from(r#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="50" viewBox="0 0 200 50">"#);
        // el signo solo se ve al pasar el ratón o pulsar
        let estados = [("active", color, 0.95, false), ("inactive", p.texto, 0.22, false), ("hover", color, 1.0, true), ("pressed", &apretado, 1.0, true), ("deactivated", p.texto, 0.1, false)];
        for (k, (estado, c, a, con_signo)) in estados.into_iter().enumerate() {
            let _ = write!(
                t,
                r##"<g id="{estado}-center" transform="translate({},0)"><rect width="24" height="24" fill="#000" fill-opacity="0"/><circle cx="12" cy="12" r="7" fill="{c}" fill-opacity="{a}"/><circle cx="12" cy="12" r="6.500" fill="none" stroke="#fff" stroke-opacity=".28"/>"##,
                k * 30
            );
            if con_signo {
                let _ = write!(t, r##"<path d="{signo}" fill="none" stroke="#101018" stroke-width="1.500" stroke-linecap="round" stroke-linejoin="round"/>"##);
            }
            t += "</g>";
        }
        escribir(dir.join(format!("{nombre}.svg")), t + "</svg>")?;
    }
    escribir(dir.join("metadata.desktop"), desktop_ventanas(p.id, p.nombre))?;
    escribir(dir.join("metadata.json"), meta_ventanas(p.id, p.nombre))?;
    let mut rc = aurorae_rc(&rgb(p.texto), &rgb(p.suave));
    for (a, b) in [("BorderLeft=2", "BorderLeft=1"), ("BorderRight=2", "BorderRight=1"), ("BorderBottom=3", "BorderBottom=1"), ("TitleEdgeBottom=6", "TitleEdgeBottom=4"), ("TitleEdgeBottomMaximized=6", "TitleEdgeBottomMaximized=4")] {
        rc = rc.replace(a, b);
    }
    escribir(dir.join(format!("{}rc", p.id)), rc)
}

// ---------------------------------------------------------------- cursor: flecha de cristal redondeada

fn flecha(c1: &'static str, c2: &'static str, borde: &'static str) -> impl Fn(&Context) -> Result<()> {
    move |x| {
        let p: [P; 4] = [(3., 3.), (3., 24.5), (9., 19.), (19.5, 18.5)];
        x.set_line_join(LineJoin::Round);
        ruta(x, &p);
        x.set_source_rgba(0.0, 0.0, 0.0, 0.3);
        x.set_line_width(5.4);
        x.stroke_preserve()?;
        x.fill()?;
        ruta(x, &p);
        tinta(x, borde);
        x.set_line_width(4.0);
        x.stroke()?;
        let g = LinearGradient::new(3.0, 3.0, 16.0, 24.0);
        for (t, c) in [(0.0, c1), (1.0, c2)] {
            let [r, v, a] = unidad(c);
            g.add_color_stop_rgb(t, r, v, a);
        }
        ruta(x, &p);
        x.set_source(&g)?;
        x.set_line_width(1.8);
        x.stroke_preserve()?;
        x.fill()?;
        Ok(())
    }
}
