# Notas Tessel (investigación de solo lectura, 2026-12-11)

Fuentes: paquetes `tessel-*` 0.1.0 (Nobara), `strings` de `/usr/lib/tessel/*`, configuración real en
`~/.config/tessel`, `~/.cache/tessel` y `~/.config/tessel-wc`, y el código de
https://github.com/GloriousEggroll/tessel-desktop (clon superficial, commit `8b182ad`, 11-dic-2026; el
binario instalado se compiló desde `25ac41ff`, según las rutas que aparecen en `tessel-settings`).
Ojo: los `contracts/*.md` todavía citan rutas de la época Python (`~/.config/tessel-dock/…`,
`~/.cache/tessel-dock/…`). Las rutas reales en Rust son `~/.config/tessel/<parte>/` y
`~/.cache/tessel/<parte>/` (`crates/core/src/paths.rs`: `component_*_dir("dock")` → `tessel/dock`).

## 1. Paquete de tema (`tessel-theme-pack`, extensión `.tessel-theme`)

Especificación: `contracts/tessel-theme-pack.md`; código: `components/settings/desktop/src/theme_share.rs`.
Las claves `format/author/description/backup/color_scheme/icon_theme/cursor_theme/cursor_size/fonts/
appearance/layout/wallpapers` aparecen juntas en `strings /usr/lib/tessel/tessel-settings`.

Un único objeto JSON UTF-8 de 96 MiB como máximo. **Cualquier clave desconocida se rechaza** (no hay claves de extensión).

```json
{
  "format": "tessel-theme-pack",          // obligatorio, literal
  "version": 1,                            // obligatorio; >1 → "needs a newer version"
  "name": "Night Owl",                     // obligatorio, de 1 a 64 caracteres, sin control/bidi
  "author": "…",                           // opcional, ≤100
  "description": "…\n…",                   // opcional, ≤1000, admite \n
  "backup": false,                         // opcional; solo en los "Before <pack>" automáticos; se borra al importar
  "appearance": {                          // opcional; una clave ausente no toca ese ajuste
    "color_scheme": "prefer-dark",         // default | prefer-light | prefer-dark (gsettings color-scheme)
    "icon_theme": "Papirus-Dark",          // nombre de carpeta, sin "/", sin "." inicial, ≤128
    "cursor_theme": "Bibata-Modern-Classic",
    "cursor_size": 32,                     // 24|32|48|64|96
    "fonts": { "interface": "Cantarell 11", "document": "Cantarell 11",
               "monospace": "Source Code Pro 10", "titlebar": "Cantarell Bold 11" }  // Pango; titlebar → fuente de título en rc.xml
  },
  "layout": {                              // cuerpo de un preset de "Desktop Layout"
    "dock": { "mode": "bar", "edge": "bottom", "accent_color": "#3584e4" },  // solo campos de settings_fields(); NO "pins"; sin monitor/monitor_overrides
    "workspaces": 4, "gapless": false,
    "clock": { "stacked": true, "use_24_hour": false },
    "desktop_icons": true
  },
  "wallpapers": [                          // ≤16
    { "monitor": "DP-2", "mode": "Fill", "color": "rgb(0,0,0)", "media": "m1" },
    { "monitor": "HDMI-A-1", "mode": "Color Only", "color": "rgb(18,52,86)" }
  ],
  "media": { "m1": { "name": "fondo.jpg", "data": "<base64 estricto>" } }   // ≤8 archivos, 64 MiB en total
}
```
(Los comentarios son solo aclaraciones: el JSON real no los admite.)

- `mode`: Fill|Fit|Stretch|Center|Tile|Color Only. `media` es obligatorio salvo con Color Only, y con ese modo está prohibido.
  Extensiones admitidas: png jpg jpeg webp bmp gif mp4 m4v mov webm, y se comprueba la firma de los bytes.
- Si un tema de iconos, de cursor o una fuente no están instalados, se avisa y esa parte se omite (nunca instala nada).
- Nunca incluye: pins ni nada con `Exec`, atajos, autostart, XML libre de rc.xml, monitores, ni las pantallas de bloqueo o login.

**Dónde se guardan**: `~/.local/share/tessel/themes/<stem>.tessel-theme` (máximo 200), y sus fondos en
`~/.local/share/tessel/themes/<stem>/<key>-<name>`. `<stem>` va en minúsculas ASCII, dígitos y `-` (≤64).
Las copias automáticas se llaman "Before <pack>" y llevan `"backup": true`.

**Importar o aplicar desde la línea de órdenes: NO existe.** `tessel-settings` solo acepta
`--section`, `--key`, `--find`, `--shortcuts` y `--quit` (`components/settings/src/cli.rs`). No hay tipo MIME ni
`.desktop` para `.tessel-theme`. Vías posibles:
- **Soltar el archivo**: `list_saved()` lee el directorio `themes/` cada vez que se carga la sección y lista todo
  `*.tessel-theme` con un stem válido que pase la validación (los inválidos salen como "problemas"). Así, copiar
  `mi-tema.tessel-theme` a `~/.local/share/tessel/themes/` lo hace aparecer en la lista.
- Para aplicarlo hay que hacer clic: `tessel-settings --section layout --key theme_packs` abre la página
  (Desktop Layout → Theme packs → Apply). Antes de aplicar se crea la copia "Before …", con Deshacer.
- Para aplicar sin interfaz habría que replicar sus pasos: el dock por D-Bus (punto 3), los fondos por el
  socket de tessel-shell (punto 4) y gsettings/settings.ini para el aspecto.

## 2. `palette.json`

- Ruta real: `~/.cache/tessel/dock/palette.json` (existe; JSON compacto, claves ordenadas, `\n` final, modo 0600).
  Ejemplo actual: `{"apps_frost_strength":50,"apps_frosted":true,"apps_rounded_corners":true,"apps_transparency":12,
  "apps_transparency_enabled":true,"colored_window_buttons":true,"is_dark":true,"monitors":[{"accent":[250,0,20],
  "background":[16,16,16],"foreground":[238,238,238],"geometry":[0,0,1920,1080],"name":"HEADLESS-1"}],"transparency":8,"version":1}`
- **Lo escribe** solo tessel-dock (`components/dock/src/appearance/palette_state.rs`): escritura atómica
  `.palette-*` y solo si cambian los bytes. Lo calcula desde su config (`accent_color`, `apps_background_color`,
  `match_wallpaper`, `apps_*`, `transparency`) y desde el fondo (lee `wallpapers.json`). El orden de exportación es
  palette.json → gtk.css/`tessel-dock-colors.css` → colores de título de tessel-wc y botones → Papirus.
- **Lo leen** unas 20 apps de la suite (`crates/gtk/src/theme.rs`, `components/theme/src/palette.rs`): tessel-shell, el
  prompt, el selector de capturas, settings, files, tiling (borde con `accent`), lock, brightness, etc. Lo vigilan con
  un monitor de archivo (y sondeo de 2 s en algunas). Efecto: CSS por monitor (fondo/primer plano/acento,
  transparencia y esmerilado de las ventanas, esquinas redondeadas). `is_dark` también elige el esquema del editor.
  Si el archivo no es válido, las apps usan el GTK normal.
- Validación: `version==1`, `is_dark` bool, enteros reales (bool no vale), `monitors` de 1 a 64, colores `[r,g,b]` 0–255,
  ≤256 KiB (crates/gtk) o ≤128 KiB (theme).
- `frost_texture`: **obsoleto**. `frost_texture_path()` siempre devuelve `None` y el lector lo normaliza a `null`
  (components/theme/src/css.rs:66). No sirve para poner texturas.
- No conviene escribirlo a mano: las apps sí lo recogen en vivo, pero el dock lo reescribe con su cálculo en el
  siguiente cambio (de fondo, estilo, acento o reinicio). La forma soportada es cambiar la config del dock por D-Bus.

## 3. tessel-dock: ¿recarga `~/.config/tessel/dock/config.json` en vivo?

- **No.** La config se carga una sola vez al arrancar (`app.rs:226`, `store.load(...)`). El único `monitor_file` del
  dock vigila el archivo de pantalla primaria (`watch_primary`) y la papelera. Si editas el JSON a mano, hace falta
  reiniciar el dock, y además el dock puede pisarlo cuando guarde su propio estado.
- **Sí hay un método D-Bus** (comprobado en vivo con `gdbus introspect`): nombre `org.tessel.Dock`, objeto
  `/org/tessel/Dock/Settings`, interfaz `org.tessel.Dock.Settings`:
  `Read() → s`, `Apply(s) → s`, `Preview(s)`, `Restore()`, `GetWorkareas() → s`, `GetPopupPlacement(ss) → s`,
  `GetTrayApps() → s`, y las señales `WorkareasChanged(s)` y `PopupPlacementChanged()`.
- Formato de `Apply` (`settings_api.rs::apply_patch`): `{"changes":{campo:valor,…},"expected":{campo:valor_actual,…}}`.
  Ambos objetos deben tener las mismas claves, y `expected` debe coincidir con la config actual (léela antes con `Read`);
  si no, da el error "Dock settings changed elsewhere". Solo admite campos de `settings_fields()` (nunca `pins`). Valida,
  guarda el config.json y aplica al momento: solo repinta si son campos de apariencia o borde, y reconstruye en los demás casos.
  Ejemplo (NO ejecutado):
  `gdbus call --session --dest org.tessel.Dock --object-path /org/tessel/Dock/Settings --method org.tessel.Dock.Settings.Apply '{"changes":{"accent_color":"#fa0014"},"expected":{"accent_color":null}}'`
- `Preview(s)` aplica la apariencia de forma temporal (exige `transparency`, `match_wallpaper`, `rounded_corners` y `float_mode`)
  y se revierte cuando desaparece quien la pidió.
- Órdenes de terminal del dock: `--settings --check --quit --menu --menu-hotkey --toggle-desktop --desktop-status`
  (no incluyen recargar).

## 4. tessel-shell: fondos

- Archivo: `~/.config/tessel/shell/wallpapers.json` (aún no existe aquí, así que se usa el fondo por defecto de
  `/usr/share/tessel/default-wallpapers`). Formato (indentación de 2, escritura con fusión que conserva las claves ajenas):
  ```json
  { "DP-2": { "file_path": "/ruta/img.jpg", "mode": "Fill", "color": "rgb(0,0,0)" },
    "_view_prefs": { "hide_icons": false, "show_hidden": false, "show_trash": true, "icon_size": "medium" } }
  ```
  `file_path` es null con "Color Only". El color se guarda con `gdk::RGBA::to_str()`, que **conserva el alfa** (`rgba(…)`).
- La orden de terminal habla con `$XDG_RUNTIME_DIR/tessel-shell.sock` (JSON por línea):
  - `tessel-shell list-monitors`
  - `tessel-shell set --monitor KEY|all [--file PATH] [--mode Fill|Fit|Stretch|Center|Tile|"Color Only"] [--color CSS]`
    → `{"cmd":"set",…}`; aplica y guarda en wallpapers.json.
  - `tessel-shell set-color --monitor KEY|all --color CSS`
  - `tessel-shell apply-json RUTA`: aplica un JSON con el formato anterior (se salta en silencio los monitores
    desconocidos, colores inválidos y archivos ausentes; `_view_prefs` se ignora).
  - El daemon **no** recarga los fondos si se edita wallpapers.json: solo vigila `show_trash` e `icon_size`. Para los
    fondos hay que usar `set` o `apply-json`. tessel-dock sí lo vigila, para calcular la paleta.
- Superficie del escritorio (`components/shell/src/desktop/mod.rs:255-263`): una por monitor, namespace
  `desktop-grid-<conector>`, capa **BACKGROUND**, ancla en los 4 bordes, `exclusive_zone -1`. Los iconos y el fondo van en la
  misma superficie, y la ventana en sí es transparente: el color o la imagen se pintan en `#overlay-bg-<conn>`.
  Los vídeos se reproducen con `mpvpaper -l background` por debajo, con el fondo transparente, y luego hace un "rebote"
  BACKGROUND→BOTTOM→BACKGROUND (`raise_grids_over_wallpaper`) para quedar encima.
- **Convivencia con Waywallen** (`waywallen-layer-shell` está corriendo, PID 4323): las dos son superficies layer-shell de
  fondo. Con una imagen o un color opaco, tessel-shell tapa todo lo que tenga debajo. Opciones, deducidas del código y
  sin probar:
  a) `tessel-shell set --monitor all --mode "Color Only" --color "rgba(0,0,0,0)"`: el escritorio queda transparente
     (con iconos) y deja ver el fondo de Waywallen, siempre que Waywallen quede por debajo.
  b) Dentro de una misma capa, labwc/wlroots apila según el orden de creación: la última que se mapea queda arriba. Si
     Waywallen se mapea después de tessel-shell, o tessel-shell recrea sus superficies (conexión de un monitor, rebote
     de mpvpaper), el orden cambia. Lo más robusto es la opción (a) y que Waywallen use la capa BACKGROUND y
     tessel-shell rebote a BOTTOM, o reiniciar Waywallen antes que tessel-shell.
  c) Con match_wallpaper activo, la paleta del dock se calcula desde wallpapers.json, no desde Waywallen: conviene
     fijar `accent_color` y `background_color` en el dock.

## 5. tessel-wc (labwc 0.20.2 con parches de Nobara) y temas

- Busca los temas en `{~/.local/share/themes, ~/.themes, /usr/share/themes}/<nombre>/tessel-wc/themerc` y, después,
  en las mismas rutas con `/openbox-3/themerc`. **Solo lee el primero que encuentra** (salvo `<mergeConfig>`). Después siempre lee
  `~/.config/tessel-wc/themerc-override`, que gana. Las carpetas `labwc/` no se leen (TESSEL.md).
- Claves de themerc que se aceptan (las de labwc 0.20): `border.width`, `border.color`, `padding.height`, `titlebar.height`,
  `window.{active,inactive}.{border.color,title.bg,title.bg.color,title.bg.colorTo,…splitTo,label.text.color,
  title.highlight.color,shadow.size,shadow.color,shadow.offset.y,indicator.toggled-keybind.color}`,
  `window.{active,inactive}.button[.close|.iconify|.max|.shade|.desk|.menu].unpressed.image.color`,
  `window.label.text.justify`, `window.titlebar.padding.{width,height}`, `window.button.{width,height,spacing}`,
  `window.button.hover.bg.color`, `window.button.hover.bg.corner-radius`, `menu.*` (ítems, título, separador,
  anchura, márgenes, solapes, borde), `osd.*` (incluye window-switcher classic/thumbnail y workspace-switcher),
  `snapping.overlay.{edge,region}.*` y `magnifier.border.*`.
- Botones: para cada nombre se prueba `<n>-active.png`/`<n>-inactive.png`, luego `.svg` (las dos variantes), luego `<n>.xbm`
  y luego el nombre alternativo `.xbm`. Nombres: `close iconify max max_toggled shade shade_toggled desk desk_toggled menu`,
  con sus variantes `_hover` (`close_hover`, `max_hover`, `max_toggled_hover` o el alternativo `max_hover_toggled`, etc.).
  Los `*_hover` no se buscan en xbm; si faltan, se genera el hover desde el normal con un rectángulo redondeado.
  Se usan los archivos de la misma carpeta de tema que se resolvió primero (tessel-wc/ antes que openbox-3/).
- **Fuentes**: en themerc no se leen; vienen de rc.xml `<theme><font place="ActiveWindow|InactiveWindow|MenuHeader|…">`,
  que es global y no depende del tema. Lo mismo `<cornerRadius>` (rc.xml, global), `roundWindowContent`, `keepBorder`,
  `dropShadows` y `titlebar/layout`. Así que **no hay fuente ni radio de esquinas "por tema"**: hay que reescribir rc.xml y
  reconfigurar. tessel-settings (Fuentes) reescribe la fuente del título en rc.xml.
- **Trampa importante**: tessel-dock (`appearance/window_buttons.rs::labwc_buttons`) lee `<theme><name>` de rc.xml y,
  **si existe `~/.local/share/themes/<nombre>/openbox-3/themerc`**, lo reescribe: pone unas 35 claves de color y tamaño
  (title.bg, label, button image, border, highlight, menu.*, osd.*, padding 4/4, botón 26×26, spacing 6, justify center…)
  y sobrescribe los SVG `iconify/max/max_toggled/close` (`-active`, `-inactive`, `_hover-*`). Luego manda reconfigurar a
  tessel-wc. También fija `dropShadows`, `roundWindowContent` y el layout del título en rc.xml.
  Los temas `Escritorio-*` de aquí están en `openbox-3/`, así que el dock los repinta con su paleta.
  Formas de evitarlo: poner el tema en `<nombre>/tessel-wc/themerc`, que tiene prioridad y el dock no lo toca (solo toca
  openbox-3; si no existe openbox-3/themerc, no hace nada), o forzar claves en `~/.config/tessel-wc/themerc-override`.

## 6. Ganchos para widgets o paneles de terceros

- No hay sistema de plugins ni applets: los grupos del dock (`GROUPS`) y los applets (`DEFAULT_APPS`) son listas fijas
  en el código, y los estados vienen de binarios fijos `tessel-*-status`.
- Lo que sí funciona:
  - La **bandeja StatusNotifierItem** (el dock es host y watcher SNI, con dbusmenu): cualquier app con icono de bandeja aparece.
  - **Cualquier cliente layer-shell** (eww, waybar, AGS, un GTK4 con gtk4-layer-shell): tessel-wc es labwc y respeta capas y
    zonas exclusivas. El escritorio de tessel-shell está en BACKGROUND, así que un widget en BOTTOM queda sobre el fondo y
    los iconos, y bajo las ventanas.
  - El arranque: `~/.config/tessel-wc/autostart.local` (nunca se sobrescribe; ya tiene preparado el anfitrión de widgets,
    comentado), XDG autostart (`tessel-xdg-autostart.target`) y las reglas de ventana de rc.xml.
  - Para colocarse junto al panel: D-Bus `GetWorkareas()` y la señal `WorkareasChanged`, y `GetPopupPlacement(monitor, grupo)`.
  - Para tomar los colores del tema: leer `~/.cache/tessel/dock/palette.json` (vigilando el archivo), como las apps de la suite.
