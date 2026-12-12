# Pendientes del anfitrión de widgets (tessel/anfitrion)

Estado: funciona en la sesión real (persona5). Cargan 80 de 91 widgets. Ver anfitrion/LEEME.md.

## Widgets que faltan
- menu, apps (Kicker), juegos (JuegosPantalla) y cae.tablero (PlasmaCore.Dialog): los lleva la sesión del menú (tessel/menu). Cuando estén, conviene que usen el mismo Shell/Ejecutor (comun-tessel/Shell.qml).
- Small.Weather → `<p>.tiempo` y catwalk → `<p>.corredor` ya se sustituyen; modernclock → `<p>.reloj`/`calendario`, pero esc (perfil «original») no tiene reloj: falta un esc.reloj.
- tiempo: probado en tessel-wc anidado (las 5 estéticas, normal y apaisado). En Plasma (curl por Shell) y la página de ajustes (TextField nuevo en widgets.py) sin probar.

## Sin probar o a medias
- Música: probada solo con "nada sonando" (Jellyfin estaba parado). Falta probar portada, título y los botones con un reproductor que suene.
- cae.espacios: el cambio con `activate <id>` está probado a mano, pero no con un clic en el widget.
- La numeración de pantallas de Plasma (lastScreen) se asume igual que el orden de los monitores por x (DP-2 = 0, DP-1 = 1). Hay que comprobarlo con persona5 en la sesión real.
- Tamaño de los widgets de barra junto al dock: es aproximado. Si el dock es de tipo «dock» y no «bar», puede que tape algo.
- Kirigami.Icon con isMask sale grisáceo con el tema Tela (detalle visual).
- Ajustes: no hay diálogo de configuración. Se edita "config" en widgets.json (el anfitrión recarga solo).

## Paso a Rust (cuando el prototipo se dé por bueno)
Mantener el prototipo Python como respaldo. Arquitectura propuesta, pieza a pieza con cxx-qt (Qt 6.11, QML igual):
- anfitrion.py → binario `anfitrion-widgets`: lee el JSON (serde), vigila con notify, instancia única por socket Unix, una QQuickWindow layer-shell por widget.
- layer-shell: hoy layer-shell-qt 6.8.4 extraído en ~/.local/opt (el paquete del sistema se fue con Plasma). En Rust: enlazar ese mismo LayerShellQt o instalar `layer-shell-qt` con dnf (pide sudo; lo decide el usuario).
- proveedores.py → objetos QML de cxx-qt:
  - Sensores: /proc y /sys (o el crate sysinfo más lectura directa de amdgpu y hwmon).
  - Ejecutor: std::process y QProcess. Mantener `systemd-run --user -p ExitType=cgroup` en lanzar.
  - Volumen: wpctl, o pipewire-rs / libpulse si se quiere por eventos.
  - Reproductor: **zbus** con org.mpris.MediaPlayer2 (PropertiesChanged) en vez de playerctl.
  - Espacios: cliente ext-workspace-v1 con wayland-client/wayland-protocols, o seguir con tessel-dock-workspaces.
- El shim QML (qml/TesselShim) y widgets.py --destino tessel no cambian.
