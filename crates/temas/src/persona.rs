//! Temas Persona 5 y Persona 3. El segundo es el primero pasado a azul de medianoche, agua y luna, con
//! botones de ventana, Konsole y pantalla de arranque propios. El de Marvel es el primero con los colores del héroe.

use std::fmt::Write as _;

use anyhow::Result;
use cairo::{Context, LineJoin};

use crate::comun::*;
use crate::marvel::{Paleta, PAPEL};

const ROJO: &str = "#e60012";
const NEGRO: &str = "#0b0b0b";
const BLANCO: &str = "#f6f4ef";
const ORO: &str = "#ffcf3f";

/// Rojo → azul eléctrico, negro → azul de medianoche, blanco → blanco frío, dorado → luz de luna.
const AZULES: [(&str, &str); 35] = [
    ("#e60012", "#1e9bff"), ("#0b0b0b", "#06102a"), ("#f6f4ef", "#eaf6ff"), ("#ffcf3f", "#fff0a0"),
    ("#101010", "#0a1634"), ("#191919", "#0f1f45"), ("#151515", "#0c1a3c"), ("#1d1d1d", "#13265a"), ("#2a2a2a", "#1a3170"),
    ("#0d0d0d", "#081230"), ("#1a1a1a", "#0e1c40"), ("#b3000f", "#0b6fd6"), ("#ffd0d4", "#cfeaff"), ("#ff4a58", "#5cc8ff"),
    ("#ff5a66", "#6fd0ff"), ("#ff1f3d", "#40b8ff"), ("#c98a8f", "#8fb6d9"), ("#9a9590", "#8aa0c4"), ("#8f000c", "#0a4fa8"),
    ("#5a5652", "#3d5688"), ("#3a3a3a", "#22345e"), ("#777777", "#6d7fa6"), ("#777", "#6d7fa6"), ("#444444", "#2c3d66"),
    ("#4a4744", "#2e4170"), ("#d8d2c6", "#c9dcf2"), ("#f0ece2", "#e4f0fb"), ("#b9b4ab", "#a9c0dd"), ("#ff8a9a", "#9ad9ff"),
    ("#ff4a6a", "#4fb4ff"), ("#ffe08a", "#fff4b8"), ("#c9303c", "#2f7fd6"), ("#7bd88f", "#7be0c0"), ("#ffffff", "#ffffff"),
    ("#000000", "#000000"),
];

#[derive(Clone, Copy, PartialEq)]
pub enum Juego {
    P5,
    P3,
    /// Un héroe de Marvel.
    M(&'static Paleta),
}

impl Juego {
    /// Un color de Persona 5, pasado a la paleta del juego.
    fn c(self, h: &'static str) -> &'static str {
        match self {
            Juego::P5 => h,
            Juego::P3 => AZULES.iter().find(|(a, _)| *a == h).map_or(h, |(_, b)| b),
            Juego::M(p) => p.c(h),
        }
    }

    fn id(self) -> &'static str {
        match self {
            Juego::P5 => "Persona5",
            Juego::P3 => "Persona3",
            Juego::M(p) => &p.tema,
        }
    }

    fn nombre(self) -> &'static str {
        match self {
            Juego::P5 => "Persona 5",
            Juego::P3 => "Persona 3",
            Juego::M(p) => &p.nombre,
        }
    }
}

pub fn generar(j: Juego) -> Result<()> {
    let s = compartido()?;
    let (id, nombre) = (j.id(), j.nombre());
    let esquema = esquema(j);
    escribir(s.join(format!("color-schemes/{id}.colors")), &esquema)?;
    plasma(j, &esquema)?;
    ventanas(j)?;
    cursor(j)?;
    konsole(j)?;

    let l = s.join(format!("plasma/look-and-feel/{id}"));
    escribir(l.join("metadata.json"), meta_apariencia(id, nombre))?;
    escribir(
        l.join("contents/defaults"),
        format!(
            "[kdeglobals][General]\nColorScheme={id}\n\n[kdeglobals][Icons]\nTheme=Tela-circle-black-light\n\n[plasmarc][Theme]\nname={id}\n\n[kcminputrc][Mouse]\ncursorTheme={id}-cursors\n\n[kwinrc][org.kde.kdecoration2]\nlibrary=org.kde.kwin.aurorae.v2\ntheme=__aurorae__svg__{id}\n\n[KSplash]\nTheme={id}\n"
        ),
    )?;
    let (arranque, hecho) = match j {
        Juego::P5 => (ARRANQUE_P5.to_string(), "tema ok".to_string()),
        Juego::P3 => (ARRANQUE_P3.to_string(), "tema Persona 3 ok".to_string()),
        Juego::M(p) => (arranque_marvel(p), format!("tema {nombre} ok")),
    };
    escribir(l.join("contents/splash/Splash.qml"), arranque)?;
    println!("{hecho}");
    Ok(())
}

// ---------------------------------------------------------------- colores

fn grupo(j: Juego, fondo: &'static str, otro: &'static str, [letra, suave, activo, enlace]: [&'static str; 4]) -> String {
    let c = |h| j.c(h);
    lineas_color(&[
        ("BackgroundNormal", c(fondo)), ("BackgroundAlternate", c(otro)), ("DecorationFocus", c(ROJO)), ("DecorationHover", c("#ff1f3d")),
        ("ForegroundNormal", c(letra)), ("ForegroundInactive", c(suave)), ("ForegroundActive", c(activo)), ("ForegroundLink", c(enlace)),
        ("ForegroundVisited", c("#c98a8f")), ("ForegroundNegative", c("#ff4a58")), ("ForegroundNeutral", c(ORO)), ("ForegroundPositive", c("#7bd88f")),
    ])
}

fn esquema(j: Juego) -> String {
    let normal = |a, b| grupo(j, a, b, [BLANCO, "#9a9590", "#ff4a58", "#ff5a66"]);
    let mut t = EFECTOS.to_string();
    for (k, v) in [
        ("Window", normal("#101010", "#191919")),
        ("View", normal(NEGRO, "#151515")),
        ("Button", normal("#1d1d1d", "#2a2a2a")),
        ("Selection", grupo(j, ROJO, "#b3000f", [BLANCO, "#ffd0d4", BLANCO, BLANCO])),
        ("Tooltip", normal(NEGRO, "#191919")),
        ("Complementary", normal(NEGRO, "#191919")),
        ("Header", normal("#0d0d0d", "#151515")),
    ] {
        let _ = write!(t, "[Colors:{k}]\n{v}\n\n");
    }
    let (id, nombre) = (j.id(), j.nombre());
    let _ = write!(
        t,
        "[General]\nColorScheme={id}\nName={nombre}\nshadeSortColumn=true\n\n[KDE]\ncontrast=6\n\n[WM]\nactiveBackground={}\nactiveBlend={}\nactiveForeground={}\ninactiveBackground=20,20,20\ninactiveBlend=20,20,20\ninactiveForeground=140,135,130\n",
        rgb(j.c(NEGRO)),
        rgb(j.c(ROJO)),
        rgb(j.c(BLANCO))
    );
    t
}

// ---------------------------------------------------------------- tema de Plasma

fn plasma(j: Juego, esquema: &str) -> Result<()> {
    let d = compartido()?.join(format!("plasma/desktoptheme/{}", j.id()));
    let (rojo, negro, blanco, oro) = (j.c(ROJO), j.c(NEGRO), j.c(BLANCO), j.c(ORO));
    let (borde, vivo) = (j.c("#5a5652"), j.c("#ff1f3d"));
    let en = |carpetas: &[&str], f: &str| carpetas.iter().map(|x| d.join(format!("{x}{f}.svgz"))).collect::<Vec<_>>();
    const TODAS: [&str; 3] = ["", "solid/", "translucent/"];
    escribir(d.join("metadata.json"), meta_plasma(j.id(), j.nombre()))?;
    escribir(d.join("colors"), esquema)?;

    // diálogos y popups: marco blanco inclinado, filo rojo, negro dentro
    let dialogo = |op| {
        [
            (blanco, 1.0, q(2., 7., 0., 0., 5., 0., 0., 5.)),
            (rojo, 1.0, q(4., 10., 3., 3., 8., 3., 3., 8.)),
            (negro, op, q(7., 11., 5., 6., 9., 5., 5., 10.)),
        ]
    };
    let cuadro = |op, rutas: Vec<_>| {
        let mut s = Svg::new();
        s.marco("", &dialogo(op), [14; 4], Some([14; 4]));
        s.guardar(&rutas)
    };
    cuadro(1.0, en(&["solid/"], "dialogs/background"))?;
    // en los globos el negro deja ver un poco lo de detrás
    cuadro(0.84, en(&["", "translucent/"], "dialogs/background"))?;
    cuadro(1.0, [en(&TODAS, "widgets/background"), en(&[""], "widgets/translucentbackground")].concat())?;
    let mut s = Svg::new();
    s.marco("", &[(blanco, 1.0, q(3., 0., 0., 3., 4., 0., 0., 2.)), (negro, 1.0, q(5., 2., 2., 5., 6., 2., 2., 4.))], [9; 4], Some([10, 9, 10, 9]));
    s.guardar(&en(&TODAS, "widgets/tooltip"))?;

    // paneles: lámina negra con filo rojo y borde blanco, bordes en diagonal
    let arriba = [(rojo, 1.0, q(0., 0., 0., 0., 16., 0., 9., 0.)), (blanco, 1.0, q(4., 0., 4., 0., 19., 2., 12., 3.)), (negro, 1.0, q(6., 0., 6., 0., 20., 4., 13., 5.))];
    let abajo = [(rojo, 1.0, q(9., 0., 16., 0., 0., 0., 0., 0.)), (blanco, 1.0, q(12., 3., 19., 2., 4., 0., 4., 0.)), (negro, 1.0, q(13., 5., 20., 4., 6., 0., 6., 0.))];
    let mut s = Svg::new();
    for (n, capas) in [("", &abajo), ("north", &arriba), ("south", &abajo)] {
        s.marco(n, capas, [24, 8, 24, 8], Some([16, 4, 16, 4]));
    }
    s.guardar(&en(&TODAS, "widgets/panel-background"))?;

    type Estado<'a> = (&'a str, &'a [Capa<'a>], Option<[i64; 4]>);
    let uno = |f: &str, b: [i64; 4], lista: &[Estado]| {
        let mut s = Svg::new();
        for (n, capas, m) in lista {
            s.marco(n, capas, b, *m);
        }
        s.guardar(&en(&[""], f))
    };
    // tareas
    let m = Some([5, 3, 5, 3]);
    let hueco = q(8., 2., 2., 2., 8., 2., 2., 2.);
    let lleno = q(7., 0., 0., 0., 7., 0., 0., 0.);
    uno(
        "widgets/tasks",
        [9, 3, 9, 3],
        &[
            ("normal", &[], m),
            ("minimized", &[], m),
            ("hover", &[(blanco, 0.95, q(7., 1., 0., 1., 7., 1., 0., 1.)), (negro, 1.0, q(8., 3., 2., 3., 8., 3., 2., 3.))], m),
            ("focus", &[(blanco, 1.0, lleno), (rojo, 1.0, hueco)], m),
            ("attention", &[(oro, 1.0, lleno), (negro, 1.0, hueco)], m),
            ("progress", &[(rojo, 0.55, q(7., 1., 0., 1., 7., 1., 0., 1.))], m),
        ],
    )?;
    // elementos seleccionados
    let v = [10, 4, 10, 4];
    let m = Some([6, 4, 6, 4]);
    let tira = q(6., 1., 0., 0., 6., 0., 0., 1.);
    let canto = q(6., 0., 0., 1., 6., 0., 0., 1.);
    let dentro = q(7., 2., 2., 2., 8., 2., 2., 2.);
    uno(
        "widgets/viewitem",
        v,
        &[
            ("normal", &[], m),
            ("hover", &[(rojo, 0.75, tira)], m),
            ("selected", &[(blanco, 1.0, canto), (rojo, 1.0, dentro)], m),
            ("selected+hover", &[(blanco, 1.0, canto), (vivo, 1.0, dentro)], m),
        ],
    )?;
    uno(
        "widgets/listitem",
        v,
        &[
            ("normal", &[], m),
            ("hover", &[(rojo, 0.75, tira)], m),
            ("pressed", &[(rojo, 1.0, tira)], m),
            ("section", &[(rojo, 0.4, tira)], m),
            ("active", &[(rojo, 1.0, tira)], m),
        ],
    )?;
    let fuera = q(5., 0., 0., 0., 5., 0., 0., 0.);
    let medio = q(6., 1.5, 1.5, 1.5, 6., 1.5, 1.5, 1.5);
    let ancho = Some([8, 4, 8, 4]);
    uno(
        "widgets/button",
        v,
        &[
            ("normal", &[(borde, 1.0, fuera), (j.c("#1d1d1d"), 1.0, medio)], ancho),
            ("pressed", &[(blanco, 1.0, fuera), (j.c("#8f000c"), 1.0, medio)], ancho),
            ("hover", &[(blanco, 1.0, fuera), (rojo, 1.0, medio)], None),
            ("focus", &[(blanco, 1.0, fuera), (rojo, 1.0, medio)], None),
            ("toolbutton-hover", &[(rojo, 0.85, fuera)], m),
            ("toolbutton-pressed", &[(rojo, 1.0, fuera)], m),
            ("toolbutton-focus", &[(blanco, 0.9, fuera), (rojo, 1.0, q(6., 1., 1., 1., 6., 1., 1., 1.))], None),
        ],
    )?;
    let recto = |n: f64| [(n, n); 4];
    uno(
        "widgets/lineedit",
        [6; 4],
        &[
            ("base", &[(borde, 1.0, recto(0.)), (negro, 1.0, recto(1.))], Some([6; 4])),
            ("hover", &[(blanco, 1.0, recto(0.)), (negro, 1.0, recto(1.))], None),
            ("focus", &[(rojo, 1.0, recto(0.)), (negro, 1.0, recto(2.))], None),
        ],
    )?;
    uno(
        "widgets/plasmoidheading",
        [8; 4],
        &[
            ("header", &[(rojo, 1.0, q(0., 0., 0., 0., 0., 0., 0., 7.))], Some([6, 6, 6, 8])),
            ("footer", &[(j.c("#1a1a1a"), 1.0, q(0., 7., 0., 0., 0., 0., 0., 0.))], Some([6, 8, 6, 6])),
        ],
    )
}

// ---------------------------------------------------------------- ventanas (Aurorae)

const T: i64 = 34;

/// Estrella de cinco puntas como lista de puntos de SVG.
fn estrella(cx: f64, cy: f64, fuera: f64, dentro: f64, giro: f64) -> String {
    (0..10)
        .map(|k| {
            let (x, y) = polar(cx, cy, if k % 2 == 0 { fuera } else { dentro }, giro + 36.0 * f64::from(k));
            format!("{x:.2},{y:.2}")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn decoracion(j: Juego, pre: &str, activa: bool) -> String {
    let filo = if activa { j.c(ROJO) } else { j.c("#3a3a3a") };
    let claro = if activa { j.c(BLANCO) } else { j.c("#777777") };
    let negro = j.c(NEGRO);
    let mut t = String::new();
    let mut celda = |n: &str, x: i64, y: i64, w: i64, h: i64, cuerpo: String| {
        let _ = write!(t, r#"<g id="{pre}-{n}"><rect x="{x}" y="{y}" width="{w}" height="{h}" fill="{negro}"/>{cuerpo}</g>"#);
    };
    let (raya, b) = (T - 3, T + 100);
    celda("topleft", 0, 0, 2, T, format!(r#"<rect width="2" height="{T}" fill="{filo}"/>"#));
    celda(
        "top", 200, 0, 100, T,
        format!(
            r#"<polygon points="200,0 234,0 231.500,{T} 200,{T}" fill="{filo}"/><polygon points="234,0 235,0 232.500,{T} 231.500,{T}" fill="{claro}"/><rect x="200" y="{raya}" width="100" height="3" fill="{filo}"/>"#
        ),
    );
    celda("topright", 398, 0, 2, T, format!(r#"<rect x="398" width="2" height="{T}" fill="{filo}"/>"#));
    for (n, x) in [("left", 0), ("right", 398)] {
        celda(n, x, T, 2, 100, format!(r#"<rect x="{x}" y="{T}" width="2" height="100" fill="{filo}"/>"#));
    }
    celda("center", 200, T, 100, 100, String::new());
    for (n, x, w) in [("bottomleft", 0, 2), ("bottom", 200, 100), ("bottomright", 398, 2)] {
        celda(n, x, b, w, 3, format!(r#"<rect x="{x}" y="{b}" width="{w}" height="3" fill="{filo}"/>"#));
    }
    t
}

fn boton(j: Juego, nombre: &str, dibujo: impl Fn(&str) -> String) -> Result<()> {
    let (rojo, negro, blanco) = (j.c(ROJO), j.c(NEGRO), j.c(BLANCO));
    let mut t = String::from(r#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="50" viewBox="0 0 200 50">"#);
    let estados = [("active", negro, blanco), ("inactive", negro, j.c("#777777")), ("hover", rojo, blanco), ("pressed", blanco, negro), ("deactivated", negro, j.c("#444444"))];
    for (k, (estado, fondo, letra)) in estados.into_iter().enumerate() {
        let _ = write!(
            t,
            r##"<g id="{estado}-center" transform="translate({},0)"><rect width="24" height="24" fill="#000" fill-opacity="0"/><polygon points="5,1 24,1 19,23 0,23" fill="{letra}"/><polygon points="6.6,2.6 22.2,2.6 17.7,21.4 1.8,21.4" fill="{fondo}"/>{}</g>"##,
            k * 30,
            dibujo(letra)
        );
    }
    escribir(compartido()?.join(format!("aurorae/themes/{}/{nombre}.svg", j.id())), t + "</svg>")
}

/// Luna creciente de radio `r`.
fn luna(f: &str, r: f64) -> String {
    // {:?} escribe los decimales como Python: siempre con punto
    format!(r#"<path fill-rule="evenodd" fill="{f}" d="M12,{0:?} a{r:?},{r:?} 0 1,0 0.01,0 Z M15.2,{1:?} a{2:?},{2:?} 0 1,1 -0.01,0 Z"/>"#, 12.0 - r, 12.0 - r - 0.6, r * 0.86)
}

fn ventanas(j: Juego) -> Result<()> {
    let a = compartido()?.join(format!("aurorae/themes/{}", j.id()));
    let mut t = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="400" height="500" viewBox="0 0 400 500">{}<g transform="translate(0,160)">{}</g>"#,
        decoracion(j, "decoration", true),
        decoracion(j, "decoration-inactive", false)
    );
    for (pre, y, filo, claro) in [("decoration-maximized", 330, ROJO, BLANCO), ("decoration-maximized-inactive", 390, "#3a3a3a", "#777777")] {
        let (filo, claro) = (j.c(filo), j.c(claro));
        let _ = write!(
            t,
            r#"<g id="{pre}-center" transform="translate(0,{y})"><rect width="400" height="{T}" fill="{}"/><polygon points="0,0 130,0 122,{T} 0,{T}" fill="{filo}"/><polygon points="130,0 134,0 126,{T} 122,{T}" fill="{claro}"/><rect y="{}" width="400" height="2" fill="{filo}"/></g>"#,
            j.c(NEGRO),
            T - 2
        );
    }
    escribir(a.join("decoration.svg"), t + &estirados() + "</svg>")?;

    boton(j, "close", |f| format!(r#"<path d="M7.5,6.5 L10,6 L12.4,10 L16,6 L17.5,7 L13.6,12 L16.6,17 L14,18 L11.8,14 L7.6,18.2 L6.2,17 L10.6,12 Z" fill="{f}"/>"#))?;
    boton(j, "minimize", |f| format!(r#"<polygon points="6.5,13 18.5,11.6 17.6,15.6 5.6,16.4" fill="{f}"/>"#))?;
    boton(j, "keepbelow", |f| format!(r#"<polygon points="11.4,18 18,8 6.8,8" fill="{f}"/>"#))?;
    boton(j, "alldesktops", |f| format!(r#"<circle cx="12" cy="12" r="4" fill="{f}"/>"#))?;
    match j {
        Juego::P5 | Juego::M(_) => {
            boton(j, "maximize", |f| format!(r#"<polygon points="{}" fill="{f}"/>"#, estrella(12.0, 12.4, 7.6, 3.2, -90.0)))?;
            boton(j, "restore", |f| format!(r#"<polygon points="{}" fill="{f}"/>"#, estrella(12.0, 12.4, 6.0, 4.2, 90.0)))?;
            boton(j, "keepabove", |f| format!(r#"<polygon points="12.6,6 17.6,16 6,16" fill="{f}"/>"#))?;
        }
        Juego::P3 => {
            boton(j, "maximize", |f| luna(f, 7.4))?;
            boton(j, "restore", |f| luna(f, 5.6))?;
            // reloj
            boton(j, "keepabove", |f| {
                format!(r#"<circle cx="12" cy="12" r="6.4" fill="none" stroke="{f}" stroke-width="1.8"/><path d="M12,8 L12,12 L15,13.6" fill="none" stroke="{f}" stroke-width="1.8" stroke-linecap="round"/>"#)
            })?;
        }
    }
    escribir(a.join("metadata.desktop"), desktop_ventanas(j.id(), j.nombre()))?;
    escribir(a.join("metadata.json"), meta_ventanas(j.id(), j.nombre()))?;
    let rc = match j {
        Juego::P5 => aurorae_rc("246,244,239", "140,135,130"),
        Juego::P3 => aurorae_rc("234,246,255", "109,127,166"),
        Juego::M(_) => aurorae_rc(&rgb(PAPEL), &rgb(j.c("#777777"))),
    };
    escribir(a.join(format!("{}rc", j.id())), rc)
}

// ---------------------------------------------------------------- cursor

const FLECHA: [P; 7] = [(2., 1.), (27., 17.), (16.5, 18.5), (21., 29.), (15.5, 31.), (11.5, 20.5), (4., 27.)];
const MANO: [P; 11] = [(1., 3.), (23., 10.), (19., 13.), (30., 20.), (22., 20.5), (27., 31.), (18., 23.5), (12., 30.), (11., 19.), (3., 17.5), (8.5, 13.)];

fn cursor(j: Juego) -> Result<()> {
    let (rojo, negro, blanco) = (j.c(ROJO), j.c(NEGRO), j.c(BLANCO));
    let dibujar = |p: &'static [P], relleno: &'static str, sombra: &'static str| {
        move |c: &Context| -> Result<()> {
            c.set_line_join(LineJoin::Miter);
            let corrido: Vec<P> = p.iter().map(|(x, y)| (x + 2.0, y + 1.5)).collect();
            ruta(c, &corrido);
            tinta(c, sombra);
            c.fill()?;
            ruta(c, p);
            for (color, grosor) in [(negro, 3.4), (blanco, 1.7)] {
                tinta(c, color);
                c.set_line_width(grosor);
                c.stroke_preserve()?;
            }
            tinta(c, relleno);
            c.fill()?;
            Ok(())
        }
    };
    let flecha = xcursor(dibujar(&FLECHA, negro, rojo), (2.0, 1.0))?;
    let mano = xcursor(dibujar(&MANO, rojo, negro), (1.0, 3.0))?;
    instalar_cursor(&format!("{}-cursors", j.id()), j.nombre(), &format!("Comment=Cursor {}\n", j.nombre()), &flecha, &mano)
}

// ---------------------------------------------------------------- Konsole

fn konsole(j: Juego) -> Result<()> {
    let (id, nombre) = (j.id(), j.nombre());
    let (base, vivos, fondo2, opacidad) = match j {
        Juego::P5 => (
            [NEGRO, ROJO, "#b9b4ab", ORO, "#8f000c", "#ff4a6a", "#d8d2c6", BLANCO],
            ["#4a4744", "#ff1f3d", "#ffffff", "#ffe08a", "#c9303c", "#ff8a9a", "#f0ece2", "#ffffff"],
            "#1a1a1a",
            "0.92",
        ),
        // noche y la Hora Oscura (verde)
        Juego::P3 => (
            ["#06102a", "#ff5470", "#3dffa2", "#fff0a0", "#1e9bff", "#9a7cff", "#5ce1ff", "#dbeaff"],
            ["#2e4170", "#ff8aa0", "#8affc6", "#fff7c8", "#6fc2ff", "#c2adff", "#9cefff", "#ffffff"],
            "#0c1a3c",
            "0.9",
        ),
        // los colores de siempre, para que la consola se lea igual con cualquier héroe
        Juego::M(p) => (
            [&p.negro, "#ff5f66", "#6fd38a", &p.segundo, "#5aa9ff", "#d08cff", "#5fd7e0", PAPEL],
            [j.c("#777777"), "#ff8a90", "#a0e8b0", "#ffe9a0", "#8fc6ff", "#e2b8ff", "#9cecf0", "#ffffff"],
            j.c("#1a1a1a"),
            "0.93",
        ),
    };
    let mut k = consola("Background", j.c(NEGRO)) + &consola("BackgroundIntense", fondo2) + &consola("Foreground", j.c(BLANCO)) + &consola("ForegroundIntense", "#ffffff");
    for i in 0..8 {
        k += &consola(&format!("Color{i}"), base[i]);
        k += &consola(&format!("Color{i}Intense"), vivos[i]);
    }
    let d = compartido()?.join("konsole");
    escribir(d.join(format!("{id}.colorscheme")), k + &format!("[General]\nDescription={nombre}\nOpacity={opacidad}\nBlur=true\n"))?;
    escribir(d.join(format!("{id}.profile")), format!("[Appearance]\nColorScheme={id}\n\n[General]\nName={nombre}\nParent=FALLBACK/\n"))
}

// ---------------------------------------------------------------- pantalla de arranque (KSplash solo admite QML)

const ARRANQUE_P5: &str = include_str!("arranque/persona5.qml");
const ARRANQUE_P3: &str = include_str!("arranque/persona3.qml");

fn arranque_marvel(p: &Paleta) -> String {
    include_str!("arranque/marvel.qml")
        .replace("@color", &p.color)
        .replace("@hondo", p.c("#8f000c"))
        .replace("@negro", &p.negro)
        .replace("@papel", PAPEL)
        .replace("@segundo", &p.segundo)
        .replace("@nombre", &p.nombre.to_uppercase())
}
