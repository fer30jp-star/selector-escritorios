# Pendientes de la sesión 63 (menú, juegos y tablero de Caelestia en Tessel)

Hecho: `tessel/menu/` (menu-escritorio) y `tessel/tablero/` (tablero-escritorio); ver sus LEEME.md.

Sin probar con el hardware real:
- Lanzar una app con un clic de ratón desde el menú (con Enter funciona: probado con la calculadora de Tessel).
- Los atajos Super+Espacio, Super+G y Super+D pulsados en el teclado real.
- La franja del tablero y su cierre al salir con el ratón real (solo con eventos sintéticos en un tessel-wc anidado).
- El tablero con dos monitores (DP-1 y DP-2): con `--alternar` se abre en la última pantalla usada, al principio la 0.

Mejoras posibles:
- Caelestia: en Plasma el menú se abría junto al panel; aquí sale abajo y centrado.
- `Plasmoid.configuration` del menú está vacío (todo activado); no lee lo que el usuario desactivó en KDE.
- «Mover widgets» y la luz nocturna abren tessel-settings, porque no hay orden directa.
- Al terminar el tablero, `Reproductor` (anfitrion/proveedores.py) lanza un RuntimeError: el QTimer ya está destruido cuando playerctl acaba. No tiene efectos.
- Después de `plasmoides/derivar.py` o `widgets.py --destino tessel` hay que volver a ejecutar `tessel/menu/generar.py` y `tessel/tablero/generar.py`.
- Migración a Rust: RootModel y el lector de .desktop, el servidor de socket y el Estado del tablero son las únicas piezas en Python.
