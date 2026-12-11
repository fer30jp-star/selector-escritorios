# Selector de escritorios sobre Tessel

Investigación (11 dic 2026) para mudar el proyecto de KDE Plasma a **Tessel**, el escritorio de GloriousEggroll
(Nobara). La versión de KDE sigue en `main`; esta rama es para la versión Tessel.

## Qué es Tessel
- Repositorio: https://github.com/GloriousEggroll/tessel-desktop (muy activo: cambios a diario).
- Se instala con `nobara-desktop-manager` (app «Nobara Desktop Manager» → Tessel). **Quita el escritorio actual**;
  con la misma app se vuelve a KDE.
- **Compositor:** `tessel-wc`, un fork de **labwc** (wlroots, temas de ventana con la especificación de Openbox).
  Sesión Wayland `tessel.desktop`, `DesktopNames=Tessel;wlroots`.
- **Todo lo demás:** programas sueltos en **Rust + GTK 4 + gtk4-layer-shell** (antes Python), cada uno como servicio
  de systemd: shell/escritorio, dock, notificaciones, ajustes, red, audio, bluetooth, energía, capturas, portapapeles,
  calendario, clima, monitor del sistema, bloqueo, inicio de sesión, mosaico (tiling), etc.
- **Configuración:** archivos en `~/.config/tessel/` (dock/config.json, clock.json, displays/cfg.yaml, power…) y
  `~/.config/tessel-wc/` para el compositor.
- **Colores:** una paleta por monitor (`palette.conf`) que se aplica por CSS de GTK a shell, dock y diálogos, con
  efecto de cristal esmerilado; sale del fondo de pantalla.

## Ligereza
| | Memoria (RSS) |
|---|---|
| KDE hoy en este equipo (plasmashell, kwin, baloo, portales, kded, teclado virtual…) | ~2.8 GB |
| Meta declarada de Tessel (todos sus componentes) | ~0.6 GB |

## Qué pasaría con este proyecto
| Pieza | En KDE | En Tessel |
|---|---|---|
| Widgets `p5/p3/nar/cae/esc.*` | Plasmoides QML | **No hay sistema de widgets de terceros.** Hay que rehacerlos como programas GTK 4 + layer-shell en Rust (encaja con la idea de pasar todo a Rust). |
| Paneles, barras ocultas, marco de Caelestia | Paneles de Plasma | Dock y shell de Tessel (configurables por JSON) o barras propias con layer-shell. |
| Tema de ventanas | Aurorae | Tema Openbox/labwc (`themerc` + iconos de botones en XBM/SVG). Se puede generar desde `temas/*/gen.py`. |
| Colores de apps | Esquema de color KDE | Tema GTK + `palette.conf` de Tessel; las apps Qt siguen tomando su esquema. |
| Cursor, Konsole, fuentes | Iguales | Iguales (no dependen de KDE). |
| Fondos animados | Waywallen (plugin KDE) | Waywallen con su cliente `layer_shell` para compositores wlroots; habría que apagar el fondo propio de Tessel. |
| Conmutador `escritorio` | Para/arranca plasmashell y copia su configuración | Copiar `~/.config/tessel*` + tema labwc y reiniciar los servicios `tessel-*` (`labwc --reconfigure`). |

## Riesgos
- Es muy nuevo: cambia a diario y la configuración aún puede cambiar de formato.
- Instalarlo **desinstala KDE**: antes de probar, respaldo completo (hay `respaldo-a-extension.sh`) y anotar cómo volver.
- VRR: Nobara dejó fuera otros escritorios por no tener VRR en Wayland; labwc tiene `adaptive sync`, hay que probarlo con juegos.

## Plan propuesto
1. Respaldar y probar Tessel tal cual unos días (volver a KDE con la misma app).
2. Si convence: generar desde `temas/` el tema labwc + GTK + paleta de cada escritorio (P5, P3, Naruto, Caelestia).
3. Portar `escritorio` para que cambie perfiles de Tessel.
4. Rehacer los widgets uno a uno como apps GTK 4/Rust con layer-shell, empezando por los más usados.

## Estado de la mudanza (fase 1, hecha desde KDE)
- `herramientas/a_tessel.py`: traduce cada perfil de KDE a `<perfil>/tessel.json` (acento, fondo de apps y barra,
  transparencia y cristal, iconos, cursor, letra, claro/oscuro, fondo por monitor DP-1/DP-2). Ya corrido para todos.
- `escritorio usar/alternar` detecta Tessel (`XDG_CURRENT_DESKTOP`) y aplica `tessel.json`: mezcla las claves en
  `~/.config/tessel/dock/config.json`, reinicia `tessel-dock` (que pinta dock, barras de título y GTK con esos colores),
  pone `gsettings` y los fondos con `tessel-shell set` (imagen o video con mpvpaper).
  Las órdenes solo de Plasma (guardar, opciones, ajustar, deshacer, vista) se niegan en Tessel.
- `juegos` abre los .desktop con `gio launch` si ya no hay `kioclient`.
- `herramientas/tras_tessel.sh`: correr una vez al entrar a Tessel; agrega Meta+Alt+E / Meta+Alt+5 al `rc.xml` de
  tessel-wc y aplica el perfil en uso.

### Límites conocidos
- Fondos de Wallpaper Engine tipo *scene* o *web* (Persona 5, Naruto, monitor 2 de Caelestia oscuro) no los reproduce
  mpvpaper: se pone su vista previa (gif o jpg). Falta probar el cliente `layer_shell` de Waywallen sobre tessel-wc.
- Los widgets `p5/p3/nar/cae/esc.*` no existen en Tessel (fase 2: reescribirlos en Rust + GTK 4 + layer-shell).
- El cambio de Nobara también quita Konsole, Dolphin, Spectacle, Kate, Okular, Ark y KDE Connect (Tessel trae Ptyxis
  y sus propias apps de archivos, capturas y editor).

## Fase 2 (pendiente, ya dentro de Tessel)
1. Probar `tras_tessel.sh` y el cambio entre perfiles.
2. Waywallen `layer_shell` para los fondos scene/web.
3. Widgets como apps GTK 4/Rust con layer-shell: juegos, recientes, reloj, música, sistema primero.
