# Mapa del paso a Rust

| Etapa | Pieza original | Destino | Estado |
|---|---|---|---|
| 2 | `temas/**/*.py` | `crates/temas` | hecho: 21/21 casos, fondos y vídeos idénticos; falta el visto bueno para borrar el Python |
| 2 | `herramientas/{editar_paneles,barra_apps,integrar}.py` | `crates/temas` | hecho: 21/21 casos, fondos y vídeos idénticos; falta el visto bueno para borrar el Python |
| 3 | `plasmoides/{derivar,widgets}.py`, `*.sh` | por decidir | abierta |
| 4 | `plasmoides/**/*.qml`, `usadas.py` | crate nuevo de widgets | abierta |

Decisiones en `DECISIONS.md`. Casos grabados en `app-cases/`; se comprueban con
`rust-anything app replay . --build rust/pruebas/temas-rust`.

Pendiente: `rust-anything obligations` sigue abierto (pide casos por cada función interna); `app lift` no se usa porque
`temas` ya es un programa suelto sin puente. Los vídeos no están en los casos grabados: se compararon a mano el 2026-12-12.
