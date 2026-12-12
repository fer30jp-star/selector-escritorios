# QA de Tessel en sesión anidada (2026-12-11)

Cómo se probó: `tessel-wc` sin pantalla (`WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_HEADLESS_OUTPUTS=2`), con dos salidas de
1920x1080 (HEADLESS-1 a la izquierda en lugar de DP-2, HEADLESS-2 a la derecha en lugar de DP-1). Cada sesión tiene su propio
`XDG_RUNTIME_DIR`, **`TMPDIR`** (ahí van los sockets de QLocalServer: `menu-escritorio-1000`, `escritorios-tessel-anfitrion-1000`,
`tablero-escritorio-1000`), `XDG_CONFIG_HOME`/`CACHE`/`STATE`/`DATA_HOME`, `ESCRITORIOS_DIR` con `actual-tessel` propio, y su propio
`dbus-run-session`. Arranca tessel-shell, tessel-dock, el anfitrión (con una copia de widgets.json), `menu.py --residente` y, en
caelestia*, `tablero.py`. Las órdenes de alternar del propio programa abren el menú, los juegos y el tablero.
Script: `/tmp/claude-1000/s/132881273987/scratchpad/qa-perfil.sh <perfil> <carpeta>`. Capturas y registros: `/tmp/claude-1000/s/132881273987/scratchpad/qa/<perfil>/`.
Comprobé que los sockets reales de /tmp y /run/user/1000 no cambiaron.

**Importante para las pruebas futuras:** sin un `TMPDIR` propio, el anfitrión, el menú y el tablero de una sesión anidada se
conectan a los procesos **reales** de /tmp (el anfitrión real recargaría y `removeServer` borraría el socket real). Así pudo
pisarse el socket en la prueba anterior. Los scripts `anfitrion/pruebas/*.sh` no fijan TMPDIR.

## Cambios hechos (defectos pequeños)
1. **Widgets en el monitor equivocado** (`anfitrion/anfitrion.py`): `QWindow.setScreen()` no basta, porque layer-shell-qt usa su propia
   propiedad `screen`; si no se fija, el compositor elige la salida. Antes todos los widgets salían en una pantalla y se tapaban
   (persona5: calendario encima de sistema). Ahora también se fija `LayerShell.Window.screen`. Comprobado con dos salidas.
2. **Monitor por índice** (`anfitrion.py`, `pantalla()`): Qt no ordena las pantallas por x (en Wayland llegan como las anuncia
   el compositor). Ahora el índice cuenta de izquierda a derecha, como Plasma y disposicion.py.
3. **Marco del tablero de Caelestia solo en una pantalla** (`tablero/propio/Escena.qml` y `tablero/qml/Escena.qml`): pasaba lo mismo con
   el marco, la franja y el tablero. Ahora `LayerShell.Window.screen: Estado.pantalla(pa.index)`, con un nuevo slot
   `Estado.pantalla(i)` en `tablero.py`. En QML, `Qt.application.screens` da QQuickScreenInfo y layer-shell quiere un QScreen. Comprobado: marco en las dos.
4. **tablero.py leía siempre `~/.config/tessel/dock/config.json`**: ahora respeta `XDG_CONFIG_HOME`. Así la prueba anidada no lee la configuración real.
5. **RuntimeError al salir** (`anfitrion/proveedores.py`, Reproductor y Espacios): al terminar, playerctl o tessel-dock-workspaces acababan
   después de destruido el QTimer. Ahora paran su proceso en `aboutToQuit`. (Era el pendiente de PENDIENTES-63.)
6. **`Sensores.anular is not a function` al salir** (`anfitrion.py`): las ventanas se destruían después que los proveedores. Ahora se
   destruyen (`sendPostedEvents(DeferredDelete)`) antes de que `main` devuelva.

Copias de los originales: `/tmp/claude-1000/s/132881273987/scratchpad/*.orig`.

## CPU y RAM (10 s en reposo, pixman + QT_QUICK_BACKEND=software, o sea el peor caso)
| perfil | anfitrión CPU / RSS | menú | tablero | shell | dock |
|---|---|---|---|---|---|
| persona5 | 4.7 % / 119 MB | 0 % / 90 MB | – | 0 % / 106 MB | 0.3 % / 74 MB |
| persona3 | 4.7 % / 118 MB | 0 % / 90 MB | – | 0 % / 117 MB | 0.3 % / 74 MB |
| naruto | 6.3 % / 123 MB | 0 % / 90 MB | – | 0 % / 94 MB | 0.4 % / 73 MB |
| caelestia | 6.1 % / 110 MB | 0 % / 90 MB | 0 % / 135 MB | 0.1 % / 106 MB | 0.4 % / 72 MB |
| caelestia-oscuro | 2.8 % / 108 MB | 0 % / 90 MB | 0 % / 135 MB | 0 % / 106 MB | 0.4 % / 71 MB |
| original | (sin widgets propios salvo esc.sonido; el menú es el de Tessel) |||||

El anfitrión gasta un 3–6 % de un núcleo en reposo con render por software (relojes, gato del corredor, sensores). Con GPU
debería bajar. Los ~90 MB del menú residente y los ~135 MB del tablero son sobre todo PySide6 y QML cargados.

## Defectos que quedan (más grandes o fuera de las piezas de Tessel)
- **Los paneles de KDE no existen en Tessel**: solo corredor y sonido pasaron como widgets sueltos, y el resto es la barra GTK de
  Tessel. Es la causa principal de que «no se parezca». Va aparte (tarea de paneles).
- **Fondos de vídeo (.mp4) en negro** en la sesión anidada (persona3 DP-1, caelestia*, original). Puede ser solo del headless (sin GPU ni
  gstreamer), pero conviene mirarlo en real. persona5 usa `preview.gif` de Wallpaper Engine: se ve pixelado y con «Fill» no
  llena la pantalla (quedan bandas a los lados). Es el pendiente conocido de PENDIENTES-dc.
- **Dock oculto en todas las capturas**: `auto_hide: true` en la configuración del usuario. Los widgets de barra (corredor en y=984) se
  colocan como si el dock ocupara su sitio.
- **original**: el dock de Tessel solo sale en HEADLESS-2; la pantalla izquierda no tiene dock (`monitor: "all"`). Hay que comprobarlo
  en real (es tessel-dock, no una pieza nuestra).
- **Juegos y menú translúcidos**: los widgets de la capa Bottom se ven a través del fondo del menú y de la pantalla de juegos. En
  persona5, la lista de categorías («TODOS», «STEAM»…) queda encima del texto de los widgets y se lee peor. En caelestia el gato
  del corredor se ve sobre la esquina del menú. Arreglo posible: un fondo más opaco detrás de la columna, u ocultar los
  widgets mientras el menú está abierto.
- **caelestia (claro)**: el rótulo «Papelera» de tessel-shell sale blanco sobre fondo claro (ya en PENDIENTES-dc).
- **Sin PipeWire en la sesión anidada**: volumen 0 % y «sin música», como era de esperar. No se probó audio real.
- **Avisos**: `QQmlPropertyMap(QObject*)` obsoleto (DeprecationWarning en anfitrion.py:206). `Ejecutor._fin` aún puede lanzar un
  RuntimeError si un QProcess se destruye antes de acabar (visto con `pruebas/cargar-todos.py`). No hubo errores QML de carga
  en ningún perfil.
- `pruebas/cargar-todos.py`: 80/91. No cargan cae.apps ni *.menu (falta `org.kde.plasma.private.kicker`), *.juegos (JuegosPantalla) ni
  cae.tablero fuera del anfitrión. cae.apps hace falta en los paneles derechos de Caelestia.

---

# Paneles de KDE en el anfitrión (segunda tarea, misma sesión anidada)

Causa: en KDE los paneles estaban llenos de applets propios; en Tessel solo pasaban corredor y sonido, y el resto era la barra GTK.
Ahora el anfitrión pinta los paneles (ver `anfitrion/LEEME.md`, apartado «Paneles de KDE»).

**Archivos nuevos:** `anfitrion/qml/Panel.qml`, `anfitrion/fondo_panel.py`, `anfitrion/comun-tessel/panel/{Boton,Lanzador,Volumen,Bateria,Residente}.qml`.
**Archivos cambiados:** `anfitrion/anfitrion.py` (lee `{"widgets","paneles","tema"}` o la lista antigua; paneles, applets, globos, `margenes4`,
`fondoPanel`, `margenesPanel`, `bateria`, `lanzar`, `abrirDesktop`; RootModel de Kicker), `anfitrion/qml/TesselShim/PlasmoidItem.qml`
(representación compacta en panel, icono por defecto y globo), `anfitrion/disposicion.py` (sección `paneles`, `--monitores`, desplazamiento
de los widgets por los paneles), `tessel/disposicion.py` (si hay applets propios, el dock pasa a modo «dock» con solo apps ancladas y abiertas en el
borde del icontasks, más `monitor_overrides`; `--monitores` y `--salida`), `anfitrion/proveedores.py` (Ejecutor robusto al salir) y
`tablero/tablero.py` (el QScreen que se devuelve a QML pasa a CppOwnership: si no, el recolector de JS lo borraba y había un segfault).
Copias previas: `/tmp/claude-1000/s/132881273987/scratchpad/*.orig`.

Verificado con dos salidas (los widgets.json y dock.json de prueba están en `/tmp/claude-1000/s/132881273987/scratchpad/gen/`, generados con
`--monitores HEADLESS-1,HEADLESS-2`). Capturas en `/tmp/claude-1000/s/132881273987/scratchpad/qa2/<perfil>/`:
- naruto: el panel de pergamino arriba en las dos pantallas, casi igual que vista.png. Globos del reloj, de los lanzadores y de waywallen; el menú abre
  desde el panel. El dock (solo apps) sale abajo en la pantalla 1 y a la izquierda en la 2, oculto hasta pasar el ratón.
- persona5 / persona3: la barra negra con filete rojo (azul en p3) abajo, igual que vista.png. Dock de apps arriba. Globo del reloj.
- caelestia / caelestia-oscuro: la barra lateral izquierda siempre visible. La de arriba (acciones, red, bluetooth, volumen, notificaciones), la de abajo
  (música, temporizador, plazo, misiones, notas, calculadora) y la derecha (cae.apps) salen al pasar el ratón por el borde. Globos del reloj y de los lanzadores (también en la pantalla 2). El marco y el tablero, en las dos pantallas.

Diferencias o pendientes:
- No hay kdeconnect-app, hyprpicker ni cliphist: kdeconnect, colorpicker y clipboard se ocultan. Sin batería, el icono de batería no sale (en las vistas de KDE sí).
- Mostrar escritorio usa `wlrctl toplevel minimize` (minimiza; no restaura).
- El dock de Tessel (solo apps) usa sus propios colores, no el fondo SVG del panel de KDE (persona5 tenía el icontasks con marco rojo).
- caelestia-oscuro en la sesión anidada: Pal.qml mira SystemPalette, y sin portal sale claro (texto oscuro en la barra oscura). En la sesión real
  depende del color-scheme del portal; hay que comprobarlo.
- El texto del corredor (p5/p3) sale tenue en la barra.
- En el panel, un clic con el globo abierto primero lo cierra (la ventana que atrapa los clics de fuera cubre también el panel).

## Cómo aplicarlo en vivo (pasos en orden)
El anfitrión vivo usa el código viejo y no entiende el formato nuevo de widgets.json: si se regenera antes, se cae al recargar.
1. Reiniciar el anfitrión (y `tablero-escritorio`, para el arreglo del segfault) con el código nuevo. Lee bien los widgets.json viejos.
2. `python3 tessel/anfitrion/disposicion.py naruto persona5 persona3 caelestia caelestia-oscuro` (monitores reales por GetWorkareas del dock).
   El anfitrión recarga solo.
3. `python3 tessel/disposicion.py naruto persona5 persona3 caelestia caelestia-oscuro` (dock.json de cada perfil) y volver a aplicar el perfil
   activo (`escritorio usar <p>` o `tessel/aplicar.py`) para que el dock lo coja.
