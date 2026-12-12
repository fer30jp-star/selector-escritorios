# Pendientes de la sesión fernandoj-dc (integración en Tessel)

- **Selector → vista previa:** `crates/selector` aún no llama a `herramientas/vista-previa-tessel.sh`; sigue usando `vista-previa.sh` (KDE).
- **wwrs:** la versión con @persona3/@caelestia está compilada en `~/Documentos/WaywallenRS/waywallen-rs/target/release/wwrs`; falta que el usuario decida si reemplaza `~/.local/bin/wwrs` (guardando copia).
- **Vista previa, ptyxis:** como ya no ve el bus de systemd real, muestra «Failed to connect to user scope bus». Solo sirve para ver el marco; habría que usar otra terminal o una ventana GTK simple.
- **Vista previa, fondo por defecto:** sin imagen usa el `preview.gif` de Wallpaper Engine (baja resolución); conviene pasar siempre una imagen.
- **caelestia (claro):** el rótulo «Papelera» del escritorio sale blanco sobre el fondo claro (lo dibuja tessel-shell, no el perfil).
- **Anfitrión de widgets:** activo en `~/.config/tessel-wc/autostart.local` con `flock`; él mismo aún no evita dos instancias.
