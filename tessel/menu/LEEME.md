# Menú y juegos sin Plasma (Tessel)

- `menu-escritorio [--juegos]` (enlazado en ~/.local/bin): abre o cierra el menú, o los juegos, con la estética de
  `~/.local/share/escritorios/actual-tessel` (o `actual` si no existe). Al cambiar ese archivo, el residente cambia de estética solo. La primera llamada deja `menu.py` residente; las siguientes le hablan por socket.
  En «original»/«tessel-original» el menú es el de Tessel (`tessel-dock --menu-hotkey`); los juegos usan `esc.juegos`.
- Atajos en rc.xml: Super+Espacio (menú) y Super+G (juegos). Las apps se lanzan con `systemd-run -p ExitType=cgroup -- gio launch`. Copia previa: `rc.xml.antes-menu`.
- `generar.py` copia los QML de `plasmoides/{p5,nar,p3,cae}.menu` y `esc.juegos` en `qml/<prefijo>/` y cambia solo lo de Plasma
  (DashboardWindow → `comun/DashboardWindow.qml` con layer-shell; RootModel → `menu.py`; Shell → el de `../anfitrion`).
  Vuelve a ejecutarlo después de `plasmoides/derivar.py`.
- layer-shell-qt sale de `~/.local/opt/layer-shell-qt` (en /usr la carpeta del módulo está vacía).
