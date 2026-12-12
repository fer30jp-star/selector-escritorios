# Prueba de clics (12-12-2026)

Cómo: `anfitrion/pruebas/sesion-anidada.sh CARPETA PERFIL` (tessel-wc sin pantalla, dos salidas de 1920x1080,
XDG_RUNTIME_DIR, TMPDIR, carpeta de escritorios y bus de D-Bus propios y sin activación de servicios) + anfitrión,
`menu-escritorio --residente` y, en Caelestia, el tablero. Clics y teclas con `wlrctl`, capturas con `grim` de la
sesión anidada. Con `ESCRITORIOS_REGISTRO=archivo` cada orden se apunta y solo se ejecutan las que leen (cat, listas…);
lanzar, guardar, `juegos lanzar`, wpctl, playerctl o cambiar de espacio se apuntan sin ejecutarse. Sin la variable,
todo sigue igual. Cada orden apuntada se comprobó con `--help` (dentro de la sesión anidada) y con el PATH de
`systemctl --user show-environment` (tiene `~/.local/bin`).

Leyenda: **ok** funciona sin cambios · **arreglado** fallaba y está corregido · **necesita X** falta un programa.
p5 = persona5, p3 = persona3, nar = naruto, cae = caelestia, cao = caelestia-oscuro.

## Paneles

| Elemento | p5 | p3 | nar | cae | cao |
|---|---|---|---|---|---|
| Menú (botón del panel) | arreglado¹ | arreglado¹ | arreglado¹ | arreglado¹ | arreglado¹ |
| Juegos (botón del panel) | arreglado¹ | arreglado¹ | arreglado¹ | arreglado¹ | arreglado¹ |
| Tablero (botón) | — | — | — | arreglado¹ | arreglado¹ |
| Espacios 1/2/3 | — | — | — | ok | ok |
| Lanzadores: globo y fichas | ok | ok | ok | ok | ok |
| Fondos (Waywallen): ◀ azar ▶, silencio, filtro, ⚙ (pausar, reescanear, configurar, cambiar escritorio), App, Selector, Workshop | ok | ok | ok | ok | ok |
| Reloj / calendario: meses, HOY, día, plazo + Enter | ok | ok | ok | ok | ok |
| Iconos: Steam, Heroic, Prism, Waydroid, ListenMoe, ProtonPlus, EasyEffects, Epic, pavucontrol | ok | ok | ok (los que tiene) | ok (los que tiene) | — |
| Icono Konsole | arreglado² | arreglado² | arreglado² | arreglado² | — |
| Icono Monitor del sistema (plasma-systemmonitor) | arreglado² | arreglado² | arreglado² | arreglado² | — |
| Icono selector_fondos.sh (Type=Link) | arreglado³, necesita `skwd` | arreglado³, necesita `skwd` | — | — | — |
| Icono KDE Connect | necesita `kde-connect` | necesita `kde-connect` | — | — | — |
| Sesión / apagar | ok | ok | ok | ok | ok |
| Ajustes (KdeControlStation) | ok | ok | ok | ok | — |
| Volumen | ok (globo junto al botón⁴) | ok⁴ | ok⁴ | ok⁴ | ok⁴ |
| Notificaciones | ok | ok | ok | ok | ok |
| Dispositivos (devicenotifier) | ok | ok | ok | ok | ok |
| Mostrar escritorio | ok⁵ | ok⁵ | — | — | — |
| Red, Bluetooth (panel de arriba) | — | — | — | ok | ok |
| Acciones (globo, 12 botones) | — | — | — | ok | ok |
| Música, temporizador, plazo, misiones (añadir, ✔), notas (se guardan), calculadora | — | — | — | ok | ok |
| Apps (panel derecho): iconos, búsqueda + Enter, rejilla | — | — | — | ok | ok |
| Barra de sonido (clic = silenciar) | — | — | ok | — | — |
| Mascota (corredor): sin acción, como en KDE | ok | ok | ok | ok | ok |
| Paneles que se ocultan (aparecen al pasar el ratón) | — | — | — | ok⁶ | ok⁶ |
| Selector de color, portapapeles | — | — | — | oculto: necesita `hyprpicker` (no está en Fedora) / `cliphist` + `wofi` | igual |

## Menú (menu-escritorio)

| Elemento | p5 | p3 | nar | cae | cao |
|---|---|---|---|---|---|
| Aplicaciones: rejilla y clic en una app | ok | ok | ok | ok | ok |
| Búsqueda + Enter | ok | ok | ok | ok | ok |
| Juegos (abre la pantalla de juegos) | ok⁷ | ok | ok | ok | ok |
| Internet | ok | ok | ok | ok | ok |
| Archivos (`tessel-files --home`) | ok | ok | ok | ok | ok |
| Comandos: bloquear, captura, silenciar, luz nocturna, ventanas, terminal, monitor, personalizar, volver | ok | ok | ok | ok | ok |
| Fondos (`wwrs pick`) | ok | ok | ok | ok | ok |
| Ajustes (`tessel-settings`) | ok | ok | ok | ok | ok |
| Cambiar mundo / Escritorios (`selector-escritorios`) | ok | ok | ok | ok | ok |
| Salir (`tessel-action session-menu`) | ok | ok | ok | ok | ok |
| Se abre en la pantalla del panel pulsado | arreglado¹ | arreglado¹ | arreglado¹ | arreglado¹ | arreglado¹ |

## Pantalla de juegos

| Elemento | p5 | p3 | nar | cae | cao |
|---|---|---|---|---|---|
| Pestañas (Recientes, Todos, Steam…) | ok | ok | ok | ok | ok |
| Ficha de un juego (`juegos lanzar steam:…`) | ok | ok | ok | ok | ok |
| Botón de la tienda («Abrir Steam») | ok | ok | ok | ok | ok |
| Búsqueda | ok | ok | ok | ok | ok |

## Tablero de Caelestia (tablero-escritorio)

| Elemento | cae | cao |
|---|---|---|
| Abrir/cerrar, en la pantalla del panel | arreglado¹ | arreglado¹ |
| Pestañas Inicio, Medios, Rendimiento, Acciones; calendario | ok | ok |
| Acciones: bloquear, captura, luz nocturna, no molestar, ventanas, terminal, monitor, mover widgets | arreglado⁸ | arreglado⁸ |
| Acciones: silenciar, otro fondo, personalizar, suspender | ok | ok |

## Widgets del escritorio

| Elemento | p5 / p3 | nar | cae / cao |
|---|---|---|---|
| Acciones (12 botones) | ok | — | — |
| Misiones (añadir, completar) | — | ok | — |
| Música: anterior / pausa / siguiente | ok (sin reproductor en la prueba: atenuados) | igual | igual |
| Volumen de la barra de sonido | ok | — | — |

## Arreglos

1. **El menú, los juegos y el tablero se abrían en la pantalla que elegía el compositor** (en la prueba, siempre la
   primera), no en la del panel donde se pulsaba. Con dos monitores, pulsar en el segundo «no abría nada» a la vista.
   Ahora el panel pasa su pantalla: `menu-escritorio [--juegos] --pantalla NOMBRE` y
   `tablero-escritorio --alternar --pantalla NOMBRE` (anfitrion.py RESIDENTES, comun-tessel/panel/Residente.qml,
   menu/menu.py singleton `Destino`, menu/comun/DashboardWindow.qml `LS.Window.screen`, tablero/tablero.py y
   tablero/propio/Escena.qml `alternarEn`). Sin `--pantalla` (atajos de teclado) se queda como antes.
   **Hay que reiniciar los residentes** (`menu-escritorio --residente`, `tablero-escritorio`): los que ya corren no
   entienden el mensaje nuevo (el tablero viejo no se abriría y el menú viejo abriría el menú en vez de los juegos).
2. Lanzadores de programas de KDE que no están instalados: `orden_desktop()` en anfitrion.py usa el equivalente
   (konsole → `tessel-action terminal`, plasma-systemmonitor → `tessel-system-monitor`, systemsettings →
   `tessel-settings`, dolphin, spectacle, kate/kwrite, kcalc) solo si el programa no existe.
3. Los `.desktop` de tipo Link (gio launch no los abre): se ejecuta el archivo si es ejecutable, si no `gio open URL`.
   `~/selector_fondos.sh` llama a `skwd`, que no está instalado.
4. Volumen y batería: el globo de Tessel sale junto al botón (`--popup-offset`); la batería abría los ajustes.
5. `wlrctl toplevel minimize` minimiza todo; volver a pulsar no restaura (no hay orden para eso).
6. Con un globo abierto, la ventana que lo cierra al pulsar fuera tapa los bordes: los paneles ocultos no salen hasta
   cerrar el globo. Igual que en Plasma.
7. Una vez, en p5, «Juegos» desde el menú no abrió la pantalla; no se repitió (p3, nar, cae, ni de nuevo en p5). Fue
   justo después de usar el teclado virtual de wlrctl, que en la prueba se come el primer clic o tecla.
8. tablero/qml estaba sin regenerar (15:45) después de `widgets.py --destino tessel` (23:45) y seguía con las órdenes de
   KDE (spectacle, konsole, kglobalaccel, plasmashell…). Regenerado con `tablero/generar.py`.

Comprobado también: el PATH de systemd --user tiene `~/.local/bin`; RESIDENTES usa rutas absolutas;
generar.ORDENES/ACCIONES está aplicado en menu/qml y widgets/ (no queda ninguna orden de KDE; solo la propiedad
`atajo`, que no se usa). Sin errores QML en anfitrión, menú ni tablero durante los clics.

Cosas de la prueba, no del escritorio: las portadas de los juegos de Caelestia no se ven con `QT_QUICK_BACKEND=software`
(Kirigami.ShadowedImage; la sesión real usa la GPU), los widgets salen en la otra salida porque los monitores se llaman
HEADLESS-* y no DP-*, y `wlrctl` no puede mandar Escape.

Visto de paso, sin tocar: el texto de los globos de Caelestia oscuro y los números de los espacios casi no se leen; el
fondo de los globos de Caelestia (dialogs/background) sale con las esquinas descolocadas; p3 conserva la etiqueta
«WORKSHOP P5» (busca bien «persona 3»); los globos de Tessel (audio, red…) no reciben la pantalla, solo el borde y la
posición.

## Paquetes (sin instalar)

- `kde-connect`: icono de KDE Connect de p5/p3 (y su applet, ahora oculto).
- `cliphist` y `wofi`: botón del portapapeles del panel de arriba de Caelestia (ahora oculto).
- `hyprpicker`: selector de color (no está en los repos de Fedora).
- `skwd`: lo usa `~/selector_fondos.sh`; no conozco paquete dnf.
