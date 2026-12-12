# Tablero y marco de Caelestia (Tessel)

- `tablero-escritorio` (en ~/.local/bin) lo deja residente: marco de cristal en cada pantalla (layer-shell Bottom, sin clics,
  exclusionZone 0) y una franja de 520×3 arriba (capa Top): 300 ms con el ratón encima y baja el tablero; se cierra al salir.
- `tablero-escritorio --alternar` (W-d en rc.xml; copia previa en `rc.xml.antes-tablero`) lo abre o cierra; arranca el residente si falta.
  Abierto así toma el teclado (Esc cierra) y no se cierra hasta que el ratón entre y salga.
- Solo con el perfil caelestia o caelestia-oscuro (`actual-tessel`): con otro no arranca, y al cambiar a otro se termina.
  El claro u oscuro sale del perfil, no de la paleta del sistema. El lado sin marco es el del dock (`~/.config/tessel/dock/config.json`).
- `generar.py` copia `tessel/widgets/cae.tablero` (lo produce `plasmoides/widgets.py --destino tessel`) y añade `propio/Escena.qml`.
  Datos y medios: Ejecutor, Sensores, Volumen y Reproductor de `../anfitrion/proveedores.py`, y TesselShim.
