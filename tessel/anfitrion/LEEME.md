# Anfitrión de widgets (prototipo PySide6)

Muestra los widgets QML del Selector en Tessel sin Plasma: una ventana layer-shell por widget, en la capa Bottom.

- `python3 plasmoides/widgets.py --destino tessel` genera `tessel/widgets/<id>` (cambia `Plasmoid.` por `plasmoid.`, importa `TesselShim` y copia `comun-tessel/` encima de `comun/`).
- `python3 disposicion.py <perfil>|--todos [--ver]` pasa la disposición de Plasma (appletsrc: escritorio, más corredor y sonido de la barra junto al dock) a `~/.local/share/escritorios/<perfil>/tessel/widgets.json`.
- `~/.local/bin/anfitrion-widgets [--ejemplo] [--solo id,id] [--config ruta]` lee el widgets.json del perfil activo (`actual-tessel`); si no hay, `~/.config/escritorios-tessel/widgets.json`.
  Es una lista de `{id, plugin, monitor, x, y, ancho, alto, barra, config}` y recarga sola si cambia el perfil o el archivo. Solo corre una instancia: lanzarlo otra vez hace que la que ya corre recargue. `ancho`/`alto` son opcionales (si faltan, usa Layout.preferred*), y `monitor` es el nombre (DP-1) o el índice.
- Alt + arrastrar mueve el widget y guarda x/y. Los cambios en `plasmoid.configuration` se guardan en `config`.
- layer-shell-qt no viene del sistema: está en `~/.local/opt/layer-shell-qt` (RPM 6.8.4 extraído) y el anfitrión fija LD_LIBRARY_PATH y QT_PLUGIN_PATH al arrancar.

Piezas (cada una pasa a Rust/cxx-qt por separado):
- `anfitrion.py`: lee el JSON, crea las ventanas y guarda los cambios. `proveedores.py`: Ejecutor (QProcess), Sensores (/proc y /sys) y Volumen (wpctl), Reproductor (MPRIS con playerctl --follow; QtDBus de PySide6 no desempaqueta a{sv}) y Espacios (tessel-dock-workspaces: JSON por stdout, `activate <id>` por stdin).
- `qml/Ventana.qml`: la ventana layer-shell con el arrastre. `qml/TesselShim/`: PlasmoidItem, Types, PreferredDevice, Mpris2Model, PlaybackStatus, VirtualDesktopInfo y Sensor.
- `pruebas/vista-anidada.sh salida.png`: abre un tessel-wc headless con pixman (solo CPU) y saca una captura con grim. `PRUEBA=arrastre` simula Alt+arrastrar. `pruebas/recarga.sh <perfil> carpeta` prueba un perfil, la instancia única y la recarga. `pruebas/cargar-todos.py` dice qué widgets cargan (80/91: faltan menú, apps, juegos y cae.tablero).
