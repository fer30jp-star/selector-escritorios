//! Ventanas layer-shell: una por widget, en la capa de abajo (encima del fondo, debajo de las ventanas).

use std::time::{Duration, Instant};

use anyhow::{anyhow, bail, Result};
use smithay_client_toolkit::compositor::{CompositorHandler, CompositorState, Region};
use smithay_client_toolkit::output::{OutputHandler, OutputState};
use smithay_client_toolkit::reexports::calloop::timer::{TimeoutAction, Timer};
use smithay_client_toolkit::reexports::calloop::EventLoop;
use smithay_client_toolkit::reexports::calloop_wayland_source::WaylandSource;
use smithay_client_toolkit::reexports::client::globals::registry_queue_init;
use smithay_client_toolkit::reexports::client::protocol::{wl_output, wl_pointer, wl_seat, wl_shm, wl_surface};
use smithay_client_toolkit::reexports::client::{Connection, QueueHandle};
use smithay_client_toolkit::registry::{ProvidesRegistryState, RegistryState};
use smithay_client_toolkit::seat::pointer::{PointerEvent, PointerEventKind, PointerHandler};
use smithay_client_toolkit::seat::{Capability, SeatHandler, SeatState};
use smithay_client_toolkit::shell::wlr_layer::{Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface, LayerSurfaceConfigure};
use smithay_client_toolkit::shell::WaylandSurface;
use smithay_client_toolkit::shm::slot::SlotPool;
use smithay_client_toolkit::shm::{Shm, ShmHandler};
use smithay_client_toolkit::{
    delegate_compositor, delegate_layer, delegate_output, delegate_pointer, delegate_registry, delegate_seat, delegate_shm, registry_handlers,
};

use crate::{imagen, Widget};

/// Un widget, su monitor y su sitio en él.
pub struct Puesto {
    widget: Box<dyn Widget>,
    monitor: String,
    xy: (i32, i32),
    ventana: Option<LayerSurface>,
    escala: i32,
    /// ya se puede dibujar (llegó el primer `configure`)
    listo: bool,
    /// el compositor aún no ha enseñado lo último: si está tapado, no se dibuja más
    esperando: bool,
    sucio: bool,
    vuelta: Instant,
}

impl Puesto {
    pub fn new(widget: Box<dyn Widget>, monitor: &str, xy: (i32, i32)) -> Self {
        Puesto { widget, monitor: monitor.into(), xy, ventana: None, escala: 1, listo: false, esperando: false, sucio: true, vuelta: Instant::now() }
    }

    fn cerrar(&mut self) {
        self.ventana = None;
        (self.listo, self.esperando, self.sucio) = (false, false, true);
    }
}

struct App {
    registro: RegistryState,
    asientos: SeatState,
    monitores: OutputState,
    compositor: CompositorState,
    capas: LayerShell,
    shm: Shm,
    memoria: SlotPool,
    puntero: Option<wl_pointer::WlPointer>,
    puestos: Vec<Puesto>,
    fallo: Option<anyhow::Error>,
}

pub fn mostrar(puestos: Vec<Puesto>) -> Result<()> {
    let con = Connection::connect_to_env()?;
    let (globales, cola) = registry_queue_init::<App>(&con)?;
    let qh = cola.handle();
    let shm = Shm::bind(&globales, &qh)?;
    let mut app = App {
        registro: RegistryState::new(&globales),
        asientos: SeatState::new(&globales, &qh),
        monitores: OutputState::new(&globales, &qh),
        compositor: CompositorState::bind(&globales, &qh)?,
        capas: LayerShell::bind(&globales, &qh)?,
        memoria: SlotPool::new(4096, &shm)?,
        shm,
        puntero: None,
        puestos,
        fallo: None,
    };
    let mut bucle: EventLoop<App> = EventLoop::try_new()?;
    let asa = bucle.handle();
    WaylandSource::new(con, cola).insert(asa.clone()).map_err(|e| anyhow!("{e}"))?;
    let q = qh.clone();
    asa.insert_source(Timer::immediate(), move |_, _, app: &mut App| {
        let ahora = Instant::now();
        for p in &mut app.puestos {
            // tapado o sin monitor: no se gasta nada hasta que vuelva a verse
            if p.listo && !p.esperando && p.vuelta <= ahora {
                let (cambia, vuelta) = p.widget.tic();
                p.sucio |= cambia;
                p.vuelta = vuelta;
            }
        }
        app.dibujar(&q);
        TimeoutAction::ToInstant(app.puestos.iter().filter(|p| p.listo && !p.esperando).map(|p| p.vuelta).min().unwrap_or(ahora + Duration::from_secs(1)).max(ahora + Duration::from_millis(5)))
    })
    .map_err(|e| anyhow!("{e}"))?;
    loop {
        bucle.dispatch(None, &mut app)?;
        if let Some(e) = app.fallo.take() {
            return Err(e);
        }
    }
}

impl App {
    /// Abre en ese monitor las ventanas que le tocan.
    fn colocar(&mut self, qh: &QueueHandle<Self>, monitor: &wl_output::WlOutput) {
        let Some(nombre) = self.monitores.info(monitor).and_then(|i| i.name) else { return };
        for p in self.puestos.iter_mut().filter(|p| p.monitor == nombre && p.ventana.is_none()) {
            let s = self.compositor.create_surface(qh);
            if !p.widget.interactivo() {
                match Region::new(&self.compositor) {
                    Ok(vacia) => s.set_input_region(Some(vacia.wl_region())),
                    Err(e) => self.fallo = Some(e.into()),
                }
            }
            let v = self.capas.create_layer_surface(qh, s, Layer::Bottom, Some("selector-escritorios"), Some(monitor));
            let (w, h) = p.widget.medidas();
            v.set_anchor(Anchor::TOP | Anchor::LEFT);
            v.set_margin(p.xy.1, 0, 0, p.xy.0);
            v.set_size(w as u32, h as u32);
            v.set_exclusive_zone(-1);
            v.set_keyboard_interactivity(KeyboardInteractivity::None);
            v.commit();
            p.ventana = Some(v);
        }
    }

    fn dibujar(&mut self, qh: &QueueHandle<Self>) {
        for p in self.puestos.iter_mut().filter(|p| p.sucio && p.listo && !p.esperando) {
            if let Err(e) = pintar(p, &mut self.memoria, qh) {
                self.fallo = Some(e);
            }
        }
    }

    fn puesto(&mut self, s: &wl_surface::WlSurface) -> Option<&mut Puesto> {
        self.puestos.iter_mut().find(|p| p.ventana.as_ref().is_some_and(|v| v.wl_surface() == s))
    }
}

fn pintar(p: &mut Puesto, memoria: &mut SlotPool, qh: &QueueHandle<App>) -> Result<()> {
    let Some(v) = &p.ventana else { return Ok(()) };
    let mut img = imagen(&*p.widget, p.escala)?;
    let (w, h, paso) = (img.width(), img.height(), img.stride());
    let (bufer, lienzo) = memoria.create_buffer(w, h, paso, wl_shm::Format::Argb8888)?;
    let datos = img.data()?;
    if lienzo.len() < datos.len() {
        bail!("el compositor dio un búfer pequeño");
    }
    lienzo[..datos.len()].copy_from_slice(&datos);
    let s = v.wl_surface();
    s.set_buffer_scale(p.escala);
    s.damage_buffer(0, 0, w, h);
    s.frame(qh, s.clone());
    bufer.attach_to(s)?;
    v.commit();
    (p.sucio, p.esperando) = (false, true);
    Ok(())
}

impl CompositorHandler for App {
    fn scale_factor_changed(&mut self, _: &Connection, qh: &QueueHandle<Self>, s: &wl_surface::WlSurface, escala: i32) {
        if let Some(p) = self.puesto(s) {
            p.sucio |= p.escala != escala;
            p.escala = escala;
        }
        self.dibujar(qh);
    }
    fn transform_changed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: wl_output::Transform) {}
    fn frame(&mut self, _: &Connection, qh: &QueueHandle<Self>, s: &wl_surface::WlSurface, _: u32) {
        if let Some(p) = self.puesto(s) {
            p.esperando = false;
        }
        self.dibujar(qh);
    }
    fn surface_enter(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: &wl_output::WlOutput) {}
    fn surface_leave(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: &wl_output::WlOutput) {}
}

impl OutputHandler for App {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.monitores
    }
    fn new_output(&mut self, _: &Connection, qh: &QueueHandle<Self>, m: wl_output::WlOutput) {
        self.colocar(qh, &m);
    }
    fn update_output(&mut self, _: &Connection, qh: &QueueHandle<Self>, m: wl_output::WlOutput) {
        self.colocar(qh, &m);
    }
    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, m: wl_output::WlOutput) {
        let nombre = self.monitores.info(&m).and_then(|i| i.name);
        self.puestos.iter_mut().filter(|p| Some(&p.monitor) == nombre.as_ref()).for_each(Puesto::cerrar);
    }
}

impl LayerShellHandler for App {
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, v: &LayerSurface) {
        if let Some(p) = self.puesto(v.wl_surface()) {
            p.cerrar();
        }
    }
    fn configure(&mut self, _: &Connection, qh: &QueueHandle<Self>, v: &LayerSurface, _: LayerSurfaceConfigure, _: u32) {
        if let Some(p) = self.puesto(v.wl_surface()) {
            (p.listo, p.sucio) = (true, true);
        }
        self.dibujar(qh);
    }
}

impl SeatHandler for App {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.asientos
    }
    fn new_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
    fn new_capability(&mut self, _: &Connection, qh: &QueueHandle<Self>, s: wl_seat::WlSeat, c: Capability) {
        if c == Capability::Pointer && self.puntero.is_none() {
            self.puntero = self.asientos.get_pointer(qh, &s).ok();
        }
    }
    fn remove_capability(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat, c: Capability) {
        if c == Capability::Pointer {
            if let Some(p) = self.puntero.take() {
                p.release();
            }
        }
    }
    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_seat::WlSeat) {}
}

impl PointerHandler for App {
    fn pointer_frame(&mut self, _: &Connection, qh: &QueueHandle<Self>, _: &wl_pointer::WlPointer, eventos: &[PointerEvent]) {
        for e in eventos {
            let encima = match e.kind {
                PointerEventKind::Enter { .. } => true,
                PointerEventKind::Leave { .. } => false,
                _ => continue,
            };
            if let Some(p) = self.puesto(&e.surface) {
                p.sucio |= p.widget.raton(encima);
            }
        }
        self.dibujar(qh);
    }
}

impl ShmHandler for App {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}

impl ProvidesRegistryState for App {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registro
    }
    registry_handlers![OutputState, SeatState];
}

delegate_compositor!(App);
delegate_output!(App);
delegate_shm!(App);
delegate_seat!(App);
delegate_pointer!(App);
delegate_layer!(App);
delegate_registry!(App);
