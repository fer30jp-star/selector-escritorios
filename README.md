# Selector de escritorios (KDE Plasma 6)

Escritorios completos e intercambiables: paneles, widgets, tema, cursor, ventanas y fondos de Waywallen.

- **Meta+Alt+E**: abre el selector. **Meta+Alt+5**: vuelve al escritorio anterior.
- Al salir de un escritorio se guardan sus cambios solos.

- **Personalizar** (tecla P): enciende o apaga cada widget, ajusta la barra y deshace el último cambio.
- **Compartir / Importar**: un archivo `.escritorio` sin datos personales (ni notas, ni accesos, ni clima, ni rutas).
- Clic derecho en un widget → Configurar: colores, marco, opacidad y demás. «Mover y redimensionar» los recoloca.

## Barra lateral, pestañas y modo de dibujo
- **Widgets del escritorio**: son pestañas pequeñas que se despliegan al pasar el ratón (clic: fijar). En sus ajustes,
  «pestaña» lo apaga y «tamaño al desplegarse» los agranda.
- **Barra lateral**: micrófono (silenciar de un clic), música (Spotify primero, o cualquier reproductor), historial del
  portapapeles y, abajo, sus ajustes: a qué lado va y qué widgets lleva dentro. También con
  `escritorio lateral izquierda|derecha|quitar`, `escritorio lateral ocultar siempre|ventanas|nunca` y `escritorio lateral poner|sacar <widget>`.
- **Menú (Meta)**: abajo, la barra «En marcha» con las apps abiertas; el altavoz las silencia y la rueda cambia su volumen.
- **Dibujo**: `escritorio grafica cpu` hace que Plasma (y el selector) dibujen sin la gráfica, solo con CPU y RAM;
  `escritorio grafica gpu` lo devuelve. Se aplica al reiniciar Plasma.
  Ojo: sin la gráfica, los fondos animados de waywallen se ven en negro.
- **Juegos**: cada juego enseña su nota de ProtonDB (`juegos protondb <id>`).

## Marvel: elige tu héroe
El escritorio «marvel» toma los colores, el emblema y el fondo de uno de sus 100 héroes. Se elige en el widget «Héroe»
(en la barra o en el escritorio) o con `temas heroe <id>`; `temas heroe azar` pone uno cualquiera. El cambio es inmediato.

Para añadir los tuyos, escribe una línea por héroe en `~/.local/share/escritorios/heroes.txt`:
`mi-heroe | Mi Héroe | #1f5fa8 | #ffcf3f | rayo | Mi equipo` (los emblemas están en `crates/temas/src/marvel/emblemas.txt`).

Los emblemas y fondos son dibujos geométricos propios: no hay logotipos ni ilustraciones de Marvel. Los nombres de los
personajes pertenecen a sus dueños; este proyecto es de aficionados y no tiene relación con ellos.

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
| `plasmoides` | Widgets: `p5.*` (Persona 5), `p3.*` (Persona 3), `nar.*` (Naruto), `cae.*` (Caelestia, claro y oscuro), `mar.*` (Marvel) y `esc.*` (sobrios); `derivar.py` genera p3, cae, mar y esc; `comun*` son piezas compartidas |
| `plasmoides/base` | Un solo código por widget; `widgets.py` lo genera en las seis estéticas con su página de ajustes |
| `perfiles` | Escritorios listos para compartir |
| `crates/temas` | Genera los temas (colores, Plasma, ventanas, cursor…), los fondos y los perfiles; `temas` sin argumentos muestra la ayuda |
| `crates/widgets` | En pruebas: los widgets en Rust, fuera de Plasma; aún no se instala |
| `crates/instalador` | `cargo instalar`, `cargo desinstalar` y `cargo empaquetar` |
| `rust` | Estado del paso a Rust y lo que hacían los guiones de Python de antes; `cargo test` exige lo mismo |

`cargo instalar` compila e instala todo. `escritorio vista <perfil> captura.png` fotografía un perfil en una sesión virtual. Los fondos usan `wwrs` (proyecto aparte, WaywallenRS) y Waywallen.

Los perfiles guardados viven en `~/.local/share/escritorios/` y **no** se suben: contienen configuración personal.
