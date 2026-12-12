# Mapa del paso a Rust

| Etapa | Pieza original | Destino | Estado |
|---|---|---|---|
| 2 | `temas/**/*.py` | `crates/temas` | hecho: 21/21 casos, fondos y vídeos idénticos; original borrado |
| 2 | `herramientas/{editar_paneles,barra_apps,integrar}.py` | `crates/temas` | hecho: 21/21 casos, fondos y vídeos idénticos; original borrado |
| 3 | `instalar.sh`, `desinstalar.sh`, `empaquetar.sh`, `plasmoides/instalar.sh` | `crates/instalador` | hecho; originales borrados |
| 3 | `herramientas/vista-previa.sh` | `crates/escritorio/src/vista.rs` | hecho; original borrado |
| 4 | `plasmoides/{derivar,widgets}.py` | ninguno: generan QML y sobran cuando no lo haya | abierta |
| 4 | `plasmoides/**/*.qml`, `usadas.py` | crate nuevo de widgets | abierta |

Decisiones en `DECISIONS.md`. Los originales están en git, en el commit 382817f.

`app-cases/` guarda lo que hacían los guiones de temas, grabado con `rust-anything app record`.
`crates/temas/tests/grabaciones.rs` lo repite y compara (`cargo test --release -p temas`). El lanzador de Python que
pedía `rust-anything app replay` se borró con los originales, así que esa orden ya no sirve aquí.

Sin prueba automática, comparado a mano el 2026-12-12: los vídeos de fondo (idénticos), el instalador (mismos archivos y
mismas órdenes que los guiones, en un HOME falso con un kpackagetool6 de mentira) y la vista previa (mismos widgets).

`rust-anything obligations` sigue abierto: pide casos por cada función interna.
