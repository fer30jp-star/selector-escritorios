# Decisiones del paso a Rust

## ADR-001: Solo KDE Plasma
Status: accepted (2026-12-12)
Context: el 2026-12-12 se reinstaló KDE y Tessel ya no está en el equipo.
Decision: la versión en Rust es solo para KDE Plasma 6. La de Tessel queda en la rama `tessel-fase2`.
Consequences: se quitan `tessel/`, sus herramientas y `crates/escritorio/src/tessel*`.

## ADR-002: Todo en Rust, sin QML ni Python
Status: accepted (2026-12-12)
Context: Plasma solo admite widgets en QML.
Decision: widgets, menú, paneles propios y tablero se redibujan en Rust como ventanas layer-shell, fuera de Plasma.
Consequences: el aspecto puede variar un poco. `Splash.qml` sigue siendo QML, porque KSplash no admite otra cosa; lo escribe el programa `temas`.

## ADR-003: Etapas y pausas
Status: accepted (2026-12-12)
Decision: 1) respaldo, 2) temas, perfiles y fondos, 3) instalador y herramientas, 4) widgets, menú y tablero.
Se para al final de cada etapa. El original se conserva hasta que su pieza dé el mismo resultado.

## ADR-004: Qué cuenta como «mismo resultado» en `temas`
Status: accepted (2026-12-12)
Context: los generadores son guiones que escriben archivos en el HOME al cargarse; no hay funciones que enlazar con PyO3.
Decision: se graba el programa entero con `rust-anything app record`, en un HOME de pruebas, y se comparan salida, código y la
huella de cada archivo. Los `.svgz` se comparan descomprimidos (gzip guarda la hora); todo lo demás, byte a byte.
Consequences: se usa la misma libcairo que el original, para que cursores y fondos salgan idénticos.
