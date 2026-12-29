//! Selector de escritorios a pantalla completa. Todo el trabajo lo hace la orden `escritorio`.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::OnceLock;

use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CornerRadius, FontData, FontFamily, FontId, Key, Painter, Rect, Sense, Shape, Stroke,
    StrokeKind, ViewportCommand,
};
use serde::Deserialize;

const PAPER: Color32 = Color32::from_rgb(246, 244, 239);
const INK: Color32 = Color32::from_rgb(13, 13, 16);

#[derive(Deserialize, Clone, Default)]
struct Desk {
    name: String,
    title: String,
    subtitle: String,
    accent: String,
    preview: String,
    active: bool,
    protected: bool,
}

impl Desk {
    fn color(&self) -> Color32 {
        Color32::from_hex(&self.accent).unwrap_or(Color32::from_rgb(74, 163, 223))
    }

    /// El aspecto propio de Tessel: no es un perfil de verdad, solo se puede entrar en él.
    fn virtual_(&self) -> bool {
        self.name == TESSEL_ORIGINAL
    }
}

/// Perfil virtual con el Tessel de antes del selector.
const TESSEL_ORIGINAL: &str = "tessel-original";

/// Escritorio en el que corre esta sesión.
#[derive(Clone, Copy, PartialEq)]
enum Sesion {
    Kde,
    Tessel,
    Otra,
}

impl Sesion {
    fn detectar() -> Self {
        let mut nombres = String::new();
        for v in ["XDG_CURRENT_DESKTOP", "XDG_SESSION_DESKTOP", "DESKTOP_SESSION"] {
            nombres.push_str(&std::env::var(v).unwrap_or_default().to_lowercase());
            nombres.push(':');
        }
        // DESKTOP_SESSION puede ser una ruta (…/sessions/tessel); se mira solo el último trozo.
        let tiene = |x: &str| nombres.split([':', ';']).any(|n| n.rsplit('/').next() == Some(x));
        if tiene("tessel") {
            Sesion::Tessel
        } else if tiene("kde") || tiene("plasma") || tiene("plasmawayland") || tiene("plasmax11") {
            Sesion::Kde
        } else {
            Sesion::Otra
        }
    }

    fn nombre(self) -> &'static str {
        match self {
            Sesion::Kde => "KDE PLASMA",
            Sesion::Tessel => "TESSEL",
            Sesion::Otra => "OTRO ESCRITORIO",
        }
    }

    /// Las opciones de la barra y el modo edición solo existen con plasmashell.
    fn plasma(self) -> bool {
        self == Sesion::Kde
    }
}

fn sesion() -> Sesion {
    static S: OnceLock<Sesion> = OnceLock::new();
    *S.get_or_init(Sesion::detectar)
}

#[derive(Deserialize, Clone, Default)]
struct Pieza {
    id: String,
    nombre: String,
    descripcion: String,
    grupo: String,
    activa: bool,
}

#[derive(Deserialize, Clone, Default)]
struct Opciones {
    piezas: Vec<Pieza>,
    ocultar: String,
    flotante: bool,
    grosor: i32,
    deshacer: bool,
}

/// Pantalla «Personalizar»: lo que hay puesto y los cambios aún sin aplicar.
struct Ajustes {
    perfil: String,
    titulo: String,
    activo: bool,
    op: Opciones,
    cambios: BTreeMap<String, String>,
}

impl Ajustes {
    fn cargar(d: &Desk) -> Option<Self> {
        let o = Command::new(tool()).args(["opciones", &d.name]).output().ok().filter(|o| o.status.success())?;
        let op = serde_json::from_slice(&o.stdout).ok()?;
        Some(Self { perfil: d.name.clone(), titulo: d.title.clone(), activo: d.active, op, cambios: BTreeMap::new() })
    }

    /// Anota un cambio, o lo olvida si vuelve a ser lo que ya había.
    fn poner(&mut self, clave: &str, valor: String, antes: String) {
        if valor == antes {
            self.cambios.remove(clave);
        } else {
            self.cambios.insert(clave.into(), valor);
        }
    }

    fn encender(&mut self, p: &Pieza, on: bool) {
        self.poner(&p.id, (on as u8).to_string(), (p.activa as u8).to_string());
    }

    fn encendida(&self, p: &Pieza) -> bool {
        self.cambios.get(&p.id).map_or(p.activa, |v| v == "1")
    }

    fn valor(&self, clave: &str, antes: &str) -> String {
        self.cambios.get(clave).cloned().unwrap_or_else(|| antes.into())
    }
}

/// Lo que traen los botones «Mínimo» y «Recomendado»; lo demás se apaga.
const MINIMO: &[&str] = &["juegos", "launchers", "waywallen"];
const RECOMENDADO: &[&str] =
    &["juegos", "launchers", "waywallen", "corredor", "sonido@barra", "sistema", "musica", "calendario", "kakejiku", "misiones"];

enum Ask {
    /// Copiar el perfil con otro nombre.
    Copy(String),
    Rename(String),
    Delete(String),
}

/// Resultado de una orden en segundo plano.
struct Done {
    message: String,
    ok: bool,
    select: Option<String>,
    refresh_image: Option<String>,
    /// Perfil cuya vista previa hay que rehacer.
    stale: Option<String>,
}

struct App {
    ajustes: Option<Ajustes>,
    desks: Vec<Desk>,
    sel: usize,
    /// Posición animada del carrusel.
    pos: f32,
    ask: Option<Ask>,
    input: String,
    focus_input: bool,
    note: (String, bool),
    busy: usize,
    tx: Sender<Done>,
    rx: Receiver<Done>,
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").expect("HOME"))
}
fn tool() -> PathBuf {
    home().join(".local/bin/escritorio")
}

fn load() -> Vec<Desk> {
    let Ok(o) = Command::new(tool()).args(["lista", "--json"]).output() else { return vec![] };
    let mut v: Vec<Desk> = serde_json::from_slice(&o.stdout).unwrap_or_default();
    if sesion() == Sesion::Tessel && !v.is_empty() {
        // En Tessel manda lo que diga `escritorio actual`.
        let actual = Command::new(tool())
            .arg("actual")
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();
        if !actual.is_empty() {
            for d in &mut v {
                d.active = d.name == actual;
            }
        }
        if !v.iter().any(Desk::virtual_) {
            let vista = home().join(".local/share/escritorios").join(TESSEL_ORIGINAL).join("vista.png");
            v.push(Desk {
                name: TESSEL_ORIGINAL.into(),
                title: "Tessel original".into(),
                subtitle: "Tessel tal como venía, antes del selector".into(),
                accent: "#8a94a6".into(),
                preview: if vista.exists() { vista.display().to_string() } else { String::new() },
                active: actual == TESSEL_ORIGINAL,
                protected: true,
            });
        }
    }
    v.sort_by_key(|d| (!d.protected, d.title.to_lowercase()));
    v
}

/// Nombre válido para un perfil: sin espacios ni signos.
fn slug(s: &str) -> String {
    let t: String = s.trim().to_lowercase().chars().map(|c| if c.is_alphanumeric() || c == '_' { c } else { '-' }).collect();
    t.trim_matches('-').to_string()
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let mut fonts = egui::FontDefinitions::default();
        for (name, file) in [("anton", "Anton-Regular.ttf"), ("bebas", "BebasNeue-Regular.ttf")] {
            if let Ok(b) = std::fs::read(home().join(".local/share/fonts/Persona5").join(file)) {
                fonts.font_data.insert(name.into(), FontData::from_owned(b).into());
                fonts.families.entry(FontFamily::Proportional).or_default().insert(0, name.into());
            }
        }
        cc.egui_ctx.set_fonts(fonts);
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        let (tx, rx) = channel();
        let desks = load();
        let sel = desks.iter().position(|d| d.active).unwrap_or(0);
        let mut app =
            Self { ajustes: None, desks, sel, pos: sel as f32, ask: None, input: String::new(), focus_input: false, note: Default::default(), busy: 0, tx, rx };
        if std::env::args().any(|a| a == "--personalizar") {
            app.ajustes = app.desks.get(sel).and_then(Ajustes::cargar);
        }
        // Los perfiles sin vista previa se capturan solos.
        for n in app.desks.iter().filter(|d| d.preview.is_empty() && !d.virtual_()).map(|d| d.name.clone()).collect::<Vec<_>>() {
            app.refresh(&cc.egui_ctx, &n);
        }
        app
    }

    /// Ejecuta `escritorio <args>` sin congelar la ventana.
    fn work(&mut self, ctx: &egui::Context, args: &[&str], message: String, select: Option<String>, refresh_image: Option<String>) {
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        self.busy += 1;
        std::thread::spawn(move || {
            let (ok, message) = match Command::new(tool()).args(&args).output() {
                Ok(o) if o.status.success() && message.ends_with(':') => (true, format!("{message} {}", String::from_utf8_lossy(&o.stdout).trim())),
                Ok(o) if o.status.success() => (true, message),
                Ok(o) => (false, String::from_utf8_lossy(&o.stderr).trim().trim_start_matches("Error: ").to_string()),
                Err(e) => (false, e.to_string()),
            };
            let stale = (ok && matches!(args[0].as_str(), "ajustar" | "deshacer" | "importar")).then(|| args.get(1).cloned()).flatten();
            let _ = tx.send(Done { message, ok, select, refresh_image, stale });
            ctx.request_repaint();
        });
    }

    fn refresh(&mut self, ctx: &egui::Context, name: &str) {
        self.work(ctx, &["vista", name], format!("Vista de «{name}» lista"), None, Some(name.into()));
    }

    fn enter(&mut self, ctx: &egui::Context) {
        let Some(d) = self.desks.get(self.sel) else { return };
        if !d.active {
            // En su propio servicio: esta ventana se cierra y el cambio sigue.
            let res = Command::new("systemd-run")
                .args(["--user", "--collect", "--quiet", "--"])
                .arg(tool())
                .args(["usar", &d.name])
                .stdin(Stdio::null())
                .status();
            if !res.is_ok_and(|s| s.success()) {
                self.note = ("No se pudo iniciar el cambio".into(), false);
                return;
            }
        }
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }

    fn poll(&mut self, ctx: &egui::Context) {
        while let Ok(d) = self.rx.try_recv() {
            self.busy -= 1;
            self.note = (d.message, d.ok);
            let keep = d.select.filter(|_| d.ok).or_else(|| self.desks.get(self.sel).map(|x| x.name.clone()));
            self.desks = load();
            self.sel = self.desks.iter().position(|x| Some(&x.name) == keep.as_ref()).unwrap_or(0);
            if let Some(n) = d.stale.filter(|n| self.desks.iter().any(|x| x.name == *n)) {
                self.refresh(ctx, &n);
            }
            for n in self.desks.iter().filter(|x| x.preview.is_empty() && !x.virtual_()).map(|x| x.name.clone()).collect::<Vec<_>>() {
                if d.ok && self.busy == 0 {
                    self.refresh(ctx, &n);
                }
            }
            if let Some(x) = d.refresh_image.and_then(|n| self.desks.iter().find(|x| x.name == n)) {
                ctx.forget_image(&uri(x));
            }
        }
    }

    fn keys(&mut self, ctx: &egui::Context) {
        let n = self.desks.len();
        let pressed = |k| ctx.input(|i| i.key_pressed(k));
        if pressed(Key::Escape) {
            if self.ask.take().is_none() && self.ajustes.take().is_none() {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            return;
        }
        if self.ask.is_some() || self.ajustes.is_some() || n == 0 {
            return;
        }
        if pressed(Key::ArrowRight) || pressed(Key::Tab) {
            self.sel = (self.sel + 1) % n;
        }
        if pressed(Key::ArrowLeft) {
            self.sel = (self.sel + n - 1) % n;
        }
        if pressed(Key::Enter) {
            self.enter(ctx);
        }
        if pressed(Key::P) && !self.desks[self.sel].virtual_() {
            self.ajustes = Ajustes::cargar(&self.desks[self.sel]);
        }
        if pressed(Key::F2) {
            self.start(false);
        }
        if pressed(Key::Delete) {
            let d = &self.desks[self.sel];
            if !d.protected && !d.active {
                self.ask = Some(Ask::Delete(d.name.clone()));
            }
        }
    }

    fn start(&mut self, copy: bool) {
        let d = &self.desks[self.sel];
        if d.virtual_() || (!copy && d.protected) {
            return;
        }
        self.input = if copy { format!("{}-copia", d.name) } else { d.name.clone() };
        self.ask = Some(if copy { Ask::Copy(d.name.clone()) } else { Ask::Rename(d.name.clone()) });
        self.focus_input = true;
    }

    fn importar(&mut self, ctx: &egui::Context) {
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        self.busy += 1;
        std::thread::spawn(move || {
            let file = elegir_archivo();
            let done = |message: String, ok, select| Done { message, ok, select, refresh_image: None, stale: None };
            let _ = tx.send(match file {
                None => done(String::new(), true, None),
                Some(f) => match Command::new(tool()).args(["importar", &f]).output() {
                    Ok(o) if o.status.success() => {
                        let n = String::from_utf8_lossy(&o.stdout).trim().to_string();
                        done(format!("«{n}» añadido"), true, Some(n))
                    }
                    Ok(o) => done(String::from_utf8_lossy(&o.stderr).trim().trim_start_matches("Error: ").to_string(), false, None),
                    Err(e) => done(e.to_string(), false, None),
                },
            });
            ctx.request_repaint();
        });
    }

    fn personalizar(&mut self, ctx: &egui::Context, u: f32, accent: Color32) {
        let Some(mut a) = self.ajustes.take() else { return };
        let (mut cerrar, mut aplicar, mut deshacer, mut mover) = (false, false, false, false);
        let text = |s: &str, size: f32, c: Color32| egui::RichText::new(s).size(size * u).color(c);
        let gris = Color32::from_gray(160);
        let frame = egui::Frame::new().fill(INK).stroke(Stroke::new(3.0 * u, accent)).inner_margin(34.0 * u);
        let alto = ctx.content_rect().height();
        let plasma = sesion().plasma();
        egui::Modal::new(egui::Id::unique("personalizar")).frame(frame).show(ctx, |ui| {
            ui.set_width(1500.0 * u);
            ui.horizontal(|ui| {
                ui.label(text(&format!("PERSONALIZAR  {}", a.titulo.to_uppercase()), 46.0, PAPER));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    for (label, set) in [("Todo apagado", Some(&[][..])), ("Mínimo", Some(MINIMO)), ("Recomendado", Some(RECOMENDADO)), ("Todo", None)] {
                        if boton(ui, u, label, true, Color32::from_gray(44)) {
                            for p in a.op.piezas.clone() {
                                let on = set.is_none_or(|s| s.contains(&p.id.as_str()));
                                a.encender(&p, on);
                            }
                        }
                    }
                });
            });
            ui.add_space(14.0 * u);
            egui::ScrollArea::vertical().max_height((alto - 330.0 * u).max(200.0)).show(ui, |ui| {
                for grupo in ["Barra", "Equipo", "Escritorio"] {
                    let v: Vec<Pieza> = a.op.piezas.iter().filter(|p| p.grupo == grupo).cloned().collect();
                    if v.is_empty() {
                        continue;
                    }
                    let nombre = match grupo {
                        "Barra" => "EN LA BARRA",
                        "Equipo" => "ESTADO DEL EQUIPO",
                        _ => "EN EL ESCRITORIO",
                    };
                    ui.label(text(nombre, 24.0, accent));
                    ui.add_space(4.0 * u);
                    egui::Grid::new(grupo).num_columns(4).spacing(vec2(14.0, 12.0) * u).show(ui, |ui| {
                        for (i, p) in v.iter().enumerate() {
                            let on = a.encendida(p);
                            if interruptor(ui, u, p, on, accent, a.cambios.contains_key(&p.id)) {
                                a.encender(p, !on);
                            }
                            if i % 4 == 3 {
                                ui.end_row();
                            }
                        }
                    });
                    ui.add_space(16.0 * u);
                }
                ui.label(text("CÓMO SE COMPORTA LA BARRA", 24.0, accent));
                ui.add_space(4.0 * u);
                if !plasma {
                    ui.label(text("Solo en KDE: en Tessel la barra no tiene estas opciones.", 20.0, gris));
                    return;
                }
                ui.horizontal(|ui| {
                    let now = a.valor("ocultar", &a.op.ocultar);
                    for (k, l) in [("siempre", "Siempre visible"), ("esquivar", "Deja pasar ventanas"), ("ocultar", "Se oculta sola")] {
                        if boton(ui, u, l, true, if now == k { accent } else { Color32::from_gray(44) }) {
                            let antes = a.op.ocultar.clone();
                            a.poner("ocultar", k.into(), antes);
                        }
                    }
                    ui.add_space(24.0 * u);
                    let antes = (a.op.flotante as u8).to_string();
                    let flota = a.valor("flotante", &antes) == "1";
                    if boton(ui, u, "Flotante", true, if flota { accent } else { Color32::from_gray(44) }) {
                        a.poner("flotante", (!flota as u8).to_string(), antes);
                    }
                    ui.add_space(24.0 * u);
                    let antes = a.op.grosor.to_string();
                    let g: i32 = a.valor("grosor", &antes).parse().unwrap_or(44);
                    for (l, d) in [("−", -4), ("+", 4)] {
                        if boton(ui, u, l, (28..=80).contains(&(g + d)), Color32::from_gray(44)) {
                            a.poner("grosor", (g + d).to_string(), antes.clone());
                        }
                    }
                    ui.label(text(&format!("Grosor {g}"), 22.0, PAPER));
                });
            });
            ui.add_space(22.0 * u);
            ui.horizontal(|ui| {
                let n = a.cambios.len();
                let label = if n == 0 { "Sin cambios".to_string() } else { format!("Aplicar ({n})") };
                aplicar = boton(ui, u, &label, n > 0 && self.busy == 0, accent);
                deshacer = boton(ui, u, "Deshacer lo último", a.op.deshacer && self.busy == 0, Color32::from_gray(44));
                if a.activo {
                    mover = boton(ui, u, "Mover y redimensionar", plasma, Color32::from_gray(44));
                }
                cerrar = boton(ui, u, "Cerrar", true, Color32::from_gray(44));
                let t = match (a.activo, plasma) {
                    (false, _) => "Lo verás cuando entres a este escritorio.",
                    (true, true) => "Al aplicar, la barra desaparece un momento.",
                    (true, false) => "Mover y redimensionar: solo en KDE.",
                };
                ui.label(text(t, 18.0, gris));
            });
        });
        if aplicar {
            let mut args = vec!["ajustar".to_string(), a.perfil.clone()];
            args.extend(a.cambios.iter().map(|(k, v)| format!("{k}={v}")));
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            self.work(ctx, &args, format!("«{}» actualizado", a.titulo), None, None);
        } else if deshacer {
            self.work(ctx, &["deshacer", &a.perfil], "Último cambio deshecho".into(), None, None);
        } else if mover && plasma {
            let _ = Command::new("busctl")
                .args(["--user", "set-property", "org.kde.plasmashell", "/PlasmaShell", "org.kde.PlasmaShell", "editMode", "b", "true"])
                .status();
            ctx.send_viewport_cmd(ViewportCommand::Close);
        } else if !cerrar {
            self.ajustes = Some(a);
        }
    }

    fn dialog(&mut self, ctx: &egui::Context) {
        let Some(ask) = &self.ask else { return };
        let accent = self.desks.get(self.sel).map(Desk::color).unwrap_or(PAPER);
        let (title, old, text) = match ask {
            Ask::Copy(n) => (format!("Duplicar «{n}»"), n.clone(), true),
            Ask::Rename(n) => (format!("Renombrar «{n}»"), n.clone(), true),
            Ask::Delete(n) => (format!("¿Borrar «{n}»?"), n.clone(), false),
        };
        let (mut yes, mut no) = (false, false);
        let frame = egui::Frame::new().fill(INK).stroke(Stroke::new(2.0, accent)).inner_margin(26.0);
        egui::Modal::new(egui::Id::unique("dialogo")).frame(frame).show(ctx, |ui| {
            ui.set_width(420.0);
            ui.label(egui::RichText::new(title).size(28.0).color(PAPER));
            ui.add_space(10.0);
            if text {
                let r = ui.add(egui::TextEdit::singleline(&mut self.input).font(FontId::proportional(22.0)).desired_width(f32::INFINITY));
                if std::mem::take(&mut self.focus_input) {
                    r.request_focus();
                }
                yes |= r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            } else {
                ui.label(egui::RichText::new("Se guarda en ~/.local/share/escritorios/.papelera, por si te arrepientes.").size(17.0));
            }
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                yes |= ui.button(egui::RichText::new(if text { "Aceptar" } else { "Borrar" }).size(20.0)).clicked();
                no = ui.button(egui::RichText::new("Cancelar").size(20.0)).clicked();
            });
        });
        let new = slug(&self.input);
        if yes && text && (new.is_empty() || new == old) {
            no = true;
        }
        if no {
            self.ask = None;
        } else if yes {
            match self.ask.take() {
                Some(Ask::Copy(n)) => self.work(ctx, &["duplicar", &n, &new], format!("«{new}» creado"), Some(new.clone()), None),
                Some(Ask::Rename(n)) => self.work(ctx, &["renombrar", &n, &new], format!("Ahora se llama «{new}»"), Some(new.clone()), None),
                Some(Ask::Delete(n)) => self.work(ctx, &["borrar", &n], format!("«{n}» está en la papelera"), None, None),
                None => {}
            }
        }
    }
}

/// Pide el archivo a importar: kdialog en KDE, zenity en los demás (o el que esté instalado).
fn elegir_archivo() -> Option<String> {
    let casa = format!("{}/", home().display());
    let filename = format!("--filename={casa}");
    let kdialog = ["kdialog", "--title", "Importar escritorio", "--getopenfilename", &casa, "*.escritorio|Escritorios"];
    let zenity = ["zenity", "--file-selection", "--title=Importar escritorio", "--file-filter=Escritorios | *.escritorio", &filename];
    let orden: [&[&str]; 2] = if sesion().plasma() { [&kdialog, &zenity] } else { [&zenity, &kdialog] };
    for a in orden {
        // Si el programa no está instalado se prueba el siguiente; si se cancela, no se importa nada.
        let Ok(o) = Command::new(a[0]).args(&a[1..]).stdin(Stdio::null()).output() else { continue };
        return Some(String::from_utf8_lossy(&o.stdout).trim().to_string()).filter(|s| o.status.success() && !s.is_empty());
    }
    None
}

/// Botón con la letra de la aplicación.
fn boton(ui: &mut egui::Ui, u: f32, label: &str, on: bool, fill: Color32) -> bool {
    let col = if on { PAPER } else { Color32::from_gray(95) };
    let b = egui::Button::new(egui::RichText::new(label).size(22.0 * u).color(col)).fill(if on { fill } else { Color32::from_gray(26) }).corner_radius(0.0);
    ui.add_enabled(on, b.min_size(vec2(60.0, 46.0) * u)).on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// Tarjeta con interruptor; devuelve si se pulsó.
fn interruptor(ui: &mut egui::Ui, u: f32, p: &Pieza, on: bool, accent: Color32, cambiado: bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(360.0, 74.0) * u, Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let q = ui.painter();
    q.rect_filled(r, 0.0, Color32::from_gray(if resp.hovered() { 48 } else { 30 }));
    if cambiado {
        q.rect_stroke(r, 0.0, Stroke::new(2.0 * u, accent), StrokeKind::Inside);
    }
    let k = ui.ctx().animate_bool(resp.id, on);
    let sw = Rect::from_center_size(pos2(r.right() - 46.0 * u, r.center().y), vec2(56.0, 28.0) * u);
    q.rect_filled(sw, sw.height() / 2.0, Color32::from_gray(70).lerp_to_gamma(accent, k));
    q.circle_filled(pos2(egui::lerp(sw.left() + 14.0 * u..=sw.right() - 14.0 * u, k), sw.center().y), 10.0 * u, PAPER);
    let clip = q.with_clip_rect(Rect::from_min_max(r.min, pos2(sw.left() - 6.0 * u, r.bottom())));
    clip.text(r.left_top() + vec2(16.0, 10.0) * u, Align2::LEFT_TOP, &p.nombre, FontId::proportional(23.0 * u), PAPER);
    clip.text(r.left_top() + vec2(16.0, 43.0) * u, Align2::LEFT_TOP, &p.descripcion, FontId::proportional(16.0 * u), Color32::from_gray(160));
    resp.clicked()
}

fn uri(d: &Desk) -> String {
    format!("file://{}", d.preview)
}

/// Dibuja la vista previa del escritorio dentro de `r`, recortada para llenarlo.
fn picture(ui: &egui::Ui, p: &Painter, d: &Desk, r: Rect, tint: Color32) -> bool {
    if d.preview.is_empty() {
        return false;
    }
    let img = egui::Image::new(uri(d)).show_loading_spinner(false);
    let Ok(egui::load::TexturePoll::Ready { texture }) = img.load_for_size(ui.ctx(), vec2(1920.0, 1080.0)) else { return false };
    p.image(texture.id, r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), tint);
    true
}

fn slanted(p: &Painter, r: Rect, k: f32, fill: Color32) {
    let pts = vec![r.left_top() + vec2(k, 0.0), r.right_top() + vec2(k, 0.0), r.right_bottom() - vec2(k, 0.0), r.left_bottom() - vec2(k, 0.0)];
    p.add(Shape::convex_polygon(pts, fill, Stroke::NONE));
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.poll(&ctx);
        self.keys(&ctx);
        let s = ui.max_rect();
        let u = (s.width() / 1920.0).min(s.height() / 1080.0);
        let p = ui.painter().clone();
        p.rect_filled(s, 0.0, INK);
        let font = |size: f32| FontId::proportional(size * u);
        if self.desks.is_empty() {
            p.text(s.center(), Align2::CENTER_CENTER, "No encuentro la orden «escritorio» o no hay perfiles", font(40.0), PAPER);
            return;
        }
        self.sel = self.sel.min(self.desks.len() - 1);
        // Carrusel con inercia
        let target = self.sel as f32;
        let dt = ctx.input(|i| i.stable_dt).min(0.05);
        self.pos += (target - self.pos) * (1.0 - (-dt * 14.0).exp());
        if (target - self.pos).abs() > 0.002 {
            ctx.request_repaint();
        } else {
            self.pos = target;
        }
        let cur = self.desks[self.sel].clone();
        let accent = cur.color();
        // De fondo, el propio escritorio elegido, muy oscurecido
        picture(ui, &p, &cur, s, Color32::from_gray(38));
        slanted(&p, Rect::from_min_size(s.left_top() - vec2(60.0 * u, 0.0), vec2(760.0 * u, 130.0 * u)), 40.0 * u, accent);
        p.text(s.left_top() + vec2(64.0, 64.0) * u, Align2::LEFT_CENTER, "ELIGE TU MUNDO", font(66.0), PAPER);
        // Qué sesión está en marcha
        let ses = Rect::from_min_size(pos2(s.right() - 440.0 * u, s.top() + 40.0 * u), vec2(380.0, 50.0) * u);
        slanted(&p, ses, 10.0 * u, Color32::from_gray(34));
        p.text(ses.center(), Align2::CENTER_CENTER, format!("SESIÓN: {}", sesion().nombre()), font(26.0), PAPER);

        let size = vec2(960.0, 540.0) * u;
        let mid = pos2(s.center().x, s.top() + 480.0 * u);
        let mut order: Vec<usize> = (0..self.desks.len()).collect();
        order.sort_by(|a, b| (*b as f32 - self.pos).abs().total_cmp(&(*a as f32 - self.pos).abs()));
        let mut go = false;
        for i in order {
            let d = &self.desks[i];
            let off = i as f32 - self.pos;
            let near = (1.0 - off.abs().min(1.0) * 0.36).max(0.4);
            let x = off.signum() * (off.abs().min(1.0) * 700.0 + (off.abs() - 1.0).max(0.0) * 300.0) * u;
            let r = Rect::from_center_size(mid + vec2(x, 0.0), size * near);
            let light = (255.0 * (1.0 - off.abs().min(1.0) * 0.5)) as u8;
            let border = if i == self.sel { d.color() } else { Color32::from_gray(70) };
            p.rect_filled(r.translate(vec2(14.0, 16.0) * u), 0.0, Color32::from_black_alpha(150));
            p.rect_filled(r, 0.0, Color32::from_gray(24));
            if !picture(ui, &p, d, r, Color32::from_gray(light)) {
                let t = if self.busy > 0 { "Preparando vista…" } else { "Sin vista previa" };
                p.text(r.center(), Align2::CENTER_CENTER, t, font(28.0), Color32::GRAY);
            }
            p.rect_stroke(r, CornerRadius::ZERO, Stroke::new(if i == self.sel { 6.0 } else { 3.0 } * u, border), StrokeKind::Outside);
            if d.active {
                let b = Rect::from_min_size(r.left_top() + vec2(18.0, 18.0) * u, vec2(150.0, 40.0) * u);
                slanted(&p, b, 8.0 * u, d.color());
                p.text(b.center(), Align2::CENTER_CENTER, "ESTÁS AQUÍ", font(22.0), PAPER);
            }
            let resp = ui.interact(r, egui::Id::unique(("escritorio", i)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            if resp.clicked() && self.ask.is_none() && self.ajustes.is_none() {
                if i == self.sel {
                    go = true;
                } else {
                    self.sel = i;
                }
            }
        }
        let ty = s.top() + 806.0 * u;
        p.text(pos2(s.center().x, ty), Align2::CENTER_CENTER, cur.title.to_uppercase(), font(64.0), PAPER);
        p.text(pos2(s.center().x, ty + 52.0 * u), Align2::CENTER_CENTER, &cur.subtitle, font(26.0), Color32::from_gray(190));
        if !self.note.0.is_empty() || self.busy > 0 {
            let text = if self.busy > 0 { "Trabajando…" } else { &self.note.0 };
            let col = if self.note.1 || self.busy > 0 { accent } else { Color32::from_rgb(255, 120, 110) };
            p.text(pos2(s.center().x, s.top() + 900.0 * u), Align2::CENTER_CENTER, text, font(22.0), col);
        }

        // Botonera
        // «Tessel original» no es un perfil: solo se puede entrar en él.
        let real = !cur.virtual_();
        let labels: [(&str, bool); 9] = [
            (if cur.active { "Guardar" } else { "Entrar" }, real || !cur.active),
            ("Personalizar", real),
            ("Duplicar", real),
            ("Renombrar", !cur.protected),
            ("Compartir", real),
            ("Importar", self.busy == 0),
            ("Rehacer vista", real || cur.active),
            ("Borrar", !cur.protected && !cur.active),
            ("Cerrar", true),
        ];
        let (bw, bh, gap) = (190.0 * u, 58.0 * u, 16.0 * u);
        let mut x = s.center().x - (bw * 9.0 + gap * 8.0) / 2.0;
        let mut clicked = None;
        for (k, (label, on)) in labels.iter().enumerate() {
            let r = Rect::from_min_size(pos2(x, s.top() + 945.0 * u), vec2(bw, bh));
            x += bw + gap;
            let resp = ui.interact(r, egui::Id::unique(("boton", k)), if *on { Sense::click() } else { Sense::hover() });
            let hot = *on && resp.hovered();
            let fill = match (hot, k == 0) {
                (true, _) => PAPER,
                (_, true) => accent,
                _ => Color32::from_gray(34),
            };
            slanted(&p, r, 9.0 * u, fill);
            let col = if !*on { Color32::from_gray(90) } else if hot { INK } else { PAPER };
            p.text(r.center(), Align2::CENTER_CENTER, label.to_uppercase(), font(22.0), col);
            if *on && resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && self.ask.is_none() && self.ajustes.is_none() {
                clicked = Some(k);
            }
        }
        p.text(pos2(s.center().x, s.bottom() - 34.0 * u), Align2::CENTER_CENTER, "FLECHAS ELEGIR   ·   ENTER ENTRAR   ·   P PERSONALIZAR   ·   F2 RENOMBRAR   ·   ESC CERRAR", font(20.0), Color32::from_gray(150));
        match clicked {
            Some(0) if cur.active => self.work(&ctx, &["guardar"], format!("«{}» guardado tal como está", cur.title), None, None),
            Some(0) => go = true,
            Some(1) => {
                self.ajustes = Ajustes::cargar(&cur);
                if self.ajustes.is_none() {
                    self.note = ("No se pudieron leer las opciones".into(), false);
                }
            }
            Some(2) => self.start(true),
            Some(3) => self.start(false),
            Some(4) => self.work(&ctx, &["exportar", &cur.name], "Guardado sin datos personales en:".into(), None, None),
            Some(5) => self.importar(&ctx),
            Some(6) => self.refresh(&ctx, &cur.name),
            Some(7) => self.ask = Some(Ask::Delete(cur.name.clone())),
            Some(8) => ctx.send_viewport_cmd(ViewportCommand::Close),
            _ => {}
        }
        if go {
            self.enter(&ctx);
        }
        self.personalizar(&ctx, u, accent);
        self.dialog(&ctx);
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id("selector-escritorios")
            .with_title("Selector de escritorios")
            .with_inner_size([1600.0, 900.0])
            .with_fullscreen(true)
            .with_decorations(false),
        ..Default::default()
    };
    eframe::run_native("selector-escritorios", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}

#[cfg(test)]
mod tests {
    #[test]
    fn nombres() {
        assert_eq!(super::slug(" Mi Aldea! "), "mi-aldea");
        assert_eq!(super::slug("../x"), "x");
    }
}
