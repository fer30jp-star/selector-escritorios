# Mapa del paso a Rust

| Etapa | Pieza original | Destino | Estado |
|---|---|---|---|
| 2 | `temas/**/*.py` | `crates/temas` | hecho: 21/21 casos, fondos y vídeos idénticos; original borrado |
| 2 | `herramientas/{editar_paneles,barra_apps,integrar}.py` | `crates/temas` | hecho: 21/21 casos, fondos y vídeos idénticos; original borrado |
| 3 | `instalar.sh`, `desinstalar.sh`, `empaquetar.sh`, `plasmoides/instalar.sh` | `crates/instalador` | hecho; originales borrados |
| 3 | `herramientas/vista-previa.sh` | `crates/escritorio/src/vista.rs` | hecho; original borrado |
| 4 | `plasmoides/{derivar,widgets}.py` | ninguno: generan QML y sobran cuando no lo haya | abierta |
| 4 | `p5.sistema` | `crates/widgets/src/sistema.rs` | prueba: mismo aspecto; faltan sus ajustes |
| 4 | `p5.reloj` | `crates/widgets/src/reloj.rs` | prueba: falta el calendario que se abre al pulsarlo |
| 4 | resto de `plasmoides/**/*.qml`, `usadas.py` | `crates/widgets` | abierta |

Decisiones en `DECISIONS.md`. Los originales están en git, en el commit 382817f.

`app-cases/` guarda lo que hacían los guiones de temas, grabado con `rust-anything app record`.
`crates/temas/tests/grabaciones.rs` lo repite y compara (`cargo test --release -p temas`). El lanzador de Python que
pedía `rust-anything app replay` se borró con los originales, así que esa orden ya no sirve aquí.

Sin prueba automática, comparado a mano el 2026-12-12: los vídeos de fondo (idénticos), el instalador (mismos archivos y
mismas órdenes que los guiones, en un HOME falso con un kpackagetool6 de mentira) y la vista previa (mismos widgets).

`rust-anything obligations` sigue abierto: pide casos por cada función interna.

## Prueba de los widgets (2026-12-12)
`widgets mostrar p5.sistema@DP-1:440,106 p5.reloj@DP-1:440,430`, en una sesión virtual de KWin con dos monitores:
- Los dos juntos: 8,4 MB (Pss), 0,2 % de un hilo, sin abrir la gráfica.
- plasmashell con los originales (un `p5.sistema` y los dos `p5.reloj`): 17,9 % y 269 MB; sin ellos: 14,4 % y 257 MB.
  Es una sola pareja de medidas limpias: orientativo.
- Las lecturas coinciden con `kstatsviewer`. La gráfica solo se lee en AMD (`gpu_busy_percent`); en NVIDIA e Intel saldría 0.
- Sin probar: puntero encima del reloj, monitor que se apaga, pantalla con escala, ventana tapada.
- El instalador todavía no instala `widgets`.
