# Selector de escritorios (KDE Plasma 6)

Escritorios completos e intercambiables: paneles, widgets, tema, cursor, ventanas y fondos de Waywallen.

- **Meta+Alt+E**: abre el selector. **Meta+Alt+5**: vuelve al escritorio anterior.
- Al salir de un escritorio se guardan sus cambios solos.

| Carpeta | Qué es |
|---|---|
| `crates/escritorio` | Conmutador (`escritorio` sin argumentos muestra la ayuda) |
| `crates/selector` | Pantalla para elegir, duplicar, renombrar y borrar escritorios |
| `crates/juegos` | Reúne los juegos de Steam, Heroic, Lutris, Prism, Roblox y emuladores, y los lanza |
| `plasmoides` | Widgets: `p5.*` (Persona 5), `nar.*` (Naruto) y `esc.*` (sobrios); `derivar.py` genera los dos últimos; `comun*` son piezas compartidas |
| `temas/*` | `gen.py` (colores, Plasma, ventanas, cursor…), `fondos.py` y `crear_perfil.py` |
| `herramientas` | Vista previa en sesión virtual e `integrar.py`, que añade juegos, lanzadores y fondos a un escritorio |

`./instalar.sh` compila e instala todo. Los fondos usan `wwrs` (proyecto aparte, WaywallenRS) y Waywallen.

Los perfiles guardados viven en `~/.local/share/escritorios/` y **no** se suben: contienen configuración personal.
