# Consumo medido (sesión real, perfil naruto, 2 monitores)

| Fecha | Proceso | CPU (1 núcleo) | RAM | Nota |
|---|---|---|---|---|
| 2026-12-11 22:41 | anfitrion.py | 15 % | 380 MB | widgets de panel con cfg=null tras recargar: ~8 errores/s |
| 2026-12-11 22:53 | anfitrion.py | 10,8 % | 300 MB | arreglado (mapas de config con dueño C++), 0 errores |
| 2026-12-11 22:53 | menu.py --residente | 0 % | 95 MB | |
| 2026-12-11 22:53 | waywallen-video-renderer (DP-1, mp4) | 73 % | 295 MB | decodifica por CPU |
| 2026-12-11 22:53 | waywallen-weweb (DP-2, web Naruto) | ~45 % (3 procesos) | ~900 MB | CEF |
| 2026-12-11 22:53 | tessel-dock / tessel-shell | 0,4 % / 0 % | 118 / 153 MB | |
| 2026-12-11 23:05 | anfitrion.py | 1,1 % | 300 MB | recarga = reejecutarse (mismo PID): sin zombis ni crecimiento de RAM |
| 2026-12-11 23:10 | waywallen-video-renderer (DP-1) | 73 % → 0,6 % | 295 → 66 MB | vídeo 5984x2560 recodificado a 2524x1080 (naruto-102-1080p.mp4) |
| 2026-12-11 23:15 | waywallen-weweb (DP-2, web Naruto) | ~45 % → 38 % | ~1,1 GB | fps de fondos web 60 → 30 (config.toml; copia en el scratchpad) |
