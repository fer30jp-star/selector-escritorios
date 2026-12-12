# Selector de escritorios (KDE Plasma 6)

Escritorios completos e intercambiables: paneles, widgets, tema, cursor, ventanas y fondos de Waywallen.

- **Meta+Alt+E**: abre el selector. **Meta+Alt+5**: vuelve al escritorio anterior.
- Al salir de un escritorio se guardan sus cambios solos.

- **Personalizar** (tecla P): enciende o apaga cada widget, ajusta la barra y deshace el último cambio.
- **Compartir / Importar**: un archivo `.escritorio` sin datos personales (ni notas, ni accesos, ni clima, ni rutas).
- Clic derecho en un widget → Configurar: colores, marco, opacidad y demás. «Mover y redimensionar» los recoloca.

## Para otro equipo
`cargo empaquetar` crea `dist/selector-escritorios.tar.gz`. Quien lo reciba lo extrae y ejecuta `./instalar`: necesita
KDE Plasma 6 (x86_64, de este año) y `python3`; Waywallen es opcional. Su escritorio queda guardado como «original».
Para quitarlo: `./desinstalar`.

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
| `crates/temas` | Genera los temas (colores, Plasma, ventanas, cursor…), los fondos y los perfiles; `temas` sin argumentos muestra la ayuda |
| `crates/widgets` | En pruebas: los widgets en Rust, fuera de Plasma; aún no se instala |
| `crates/instalador` | `cargo instalar`, `cargo desinstalar` y `cargo empaquetar` |
| `rust` | Estado del paso a Rust y lo que hacían los guiones de Python de antes; `cargo test` exige lo mismo |

`cargo instalar` compila e instala todo. `escritorio vista <perfil> captura.png` fotografía un perfil en una sesión virtual. Los fondos usan `wwrs` (proyecto aparte, WaywallenRS) y Waywallen.

Los perfiles guardados viven en `~/.local/share/escritorios/` y **no** se suben: contienen configuración personal.
