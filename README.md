# Selector de escritorios (KDE Plasma 6 y Tessel)

Escritorios completos e intercambiables: paneles, widgets, tema, cursor, ventanas y fondos de Waywallen.

- **Meta+Alt+E**: abre el selector. **Meta+Alt+5**: vuelve al escritorio anterior.
- Al salir de un escritorio se guardan sus cambios solos.

- **Personalizar** (tecla P): enciende o apaga cada widget, ajusta la barra y deshace el último cambio.
- **Compartir / Importar**: un archivo `.escritorio` sin datos personales (ni notas, ni accesos, ni clima, ni rutas).
- Clic derecho en un widget → Configurar: colores, marco, opacidad y demás. «Mover y redimensionar» los recoloca.

## Para otro equipo
`./empaquetar.sh` crea `dist/selector-escritorios.tar.gz`. Quien lo reciba lo extrae y ejecuta `./instalar.sh`: necesita
KDE Plasma 6 o Tessel (x86_64, de este año) y `python3-cairo`; Waywallen es opcional. Su escritorio queda guardado como «original».
Para quitarlo: `./desinstalar.sh`.

## En Tessel
`./instalar.sh` ve solo si la sesión es Tessel (`ESCRITORIO_DESTINO=kde|tessel` lo fuerza) y dice qué falta:
`python3-pyside6` y `python3-cairo`; `grim` (vista previa) y Waywallen/`wwrs` (fondos) son opcionales.
- Instala en `~/.local/bin` `anfitrion-widgets` (los widgets, sin Plasma), `menu-escritorio` (menú y juegos) y `tablero-escritorio` (tablero y marco de Caelestia).
- Si el sistema no trae layer-shell-qt, baja su RPM con `dnf download` (sin sudo) y lo extrae en `~/.local/opt/layer-shell-qt`.
- Convierte los escritorios importados con `tessel/perfiles.py`.
- Añade a `~/.config/tessel-wc/rc.xml` los atajos que falten (copia previa en `rc.xml.antes-selector`):
  **Meta+Alt+E** selector, **Meta+Alt+5** anterior, **Meta+Espacio** menú, **Meta+G** juegos y **Meta+D** tablero. Si una tecla ya está usada, no la toca.
- Arranca los widgets, el menú y el tablero al entrar desde `~/.config/tessel-wc/autostart.local`.

`./desinstalar.sh` quita esos lanzadores, y de rc.xml y autostart.local solo lo que añadió (con copia `.antes-desinstalar`).

## Por dentro
| Carpeta | Qué es |
|---|---|
| `crates/escritorio` | Conmutador (`escritorio` sin argumentos muestra la ayuda) |
| `crates/selector` | Pantalla para elegir, duplicar, renombrar y borrar escritorios |
| `crates/sonido` | Niveles de lo que suena para la barra de sonido; solo corre mientras se ve |
| `crates/juegos` | Reúne los juegos de Steam, Heroic, Lutris, Prism, Roblox y emuladores, y los lanza |
| `plasmoides` | Widgets: `p5.*` (Persona 5), `p3.*` (Persona 3), `nar.*` (Naruto), `cae.*` (Caelestia, claro y oscuro) y `esc.*` (sobrios); `derivar.py` genera p3, cae y esc; `comun*` son piezas compartidas |
| `plasmoides/base` | Un solo código por widget; `widgets.py` lo genera en las cinco estéticas con su página de ajustes |
| `perfiles` | Escritorios listos para compartir |
| `temas/*` | `gen.py` (colores, Plasma, ventanas, cursor…), `fondos.py` y `crear_perfil.py` |
| `herramientas` | Vista previa en sesión virtual (KDE y Tessel) e `integrar.py`, que añade juegos, lanzadores y fondos a un escritorio |
| `tessel` | Versión sin Plasma: `perfiles.py`, `aplicar.py`, `botones.py`, el anfitrión de widgets, el menú y el tablero (ver sus `LEEME.md`) |

`./instalar.sh` compila e instala todo. Los fondos usan `wwrs` (proyecto aparte, WaywallenRS) y Waywallen.

Los perfiles guardados viven en `~/.local/share/escritorios/` y **no** se suben: contienen configuración personal.
