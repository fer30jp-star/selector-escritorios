#!/usr/bin/env python3
"""Apps más usadas según KDE (kactivitymanagerd), en JSON: [{"nombre", "icono", "archivo"}]."""
import json, os, sqlite3, sys, configparser
n = int(sys.argv[1]) if len(sys.argv) > 1 else 8
H = os.path.expanduser('~')
db = H + '/.local/share/kactivitymanagerd/resources/database'
dirs = [os.environ.get('XDG_DATA_HOME', H + '/.local/share')] + os.environ.get('XDG_DATA_DIRS', '/usr/local/share:/usr/share').split(':')
dirs += [H + '/.local/share/flatpak/exports/share', '/var/lib/flatpak/exports/share']
def entrada(i):
    for d in dirs:
        p = os.path.join(d, 'applications', i)
        if os.path.isfile(p):
            c = configparser.ConfigParser(interpolation=None, strict=False)
            try: c.read(p, encoding='utf-8')
            except Exception: return None
            e = c['Desktop Entry'] if 'Desktop Entry' in c else {}
            if e.get('NoDisplay', '').lower() == 'true' or e.get('Hidden', '').lower() == 'true': return None
            nombre = next((e[k] for k in ('Name[es_MX]', 'Name[es]', 'Name') if k in e), i)
            return {'nombre': nombre, 'icono': e.get('Icon', 'application-x-executable'), 'archivo': p}
    return None
out = []
try:
    con = sqlite3.connect(f'file:{db}?mode=ro', uri=True, timeout=2)
    filas = con.execute("select substr(targettedResource, 14), sum(cachedScore) s from ResourceScoreCache "
                        "where targettedResource like 'applications:%' group by 1 order by s desc limit 60").fetchall()
except Exception:
    filas = []
for i, _ in filas:
    e = entrada(i)
    if e and all(x['archivo'] != e['archivo'] for x in out): out.append(e)
    if len(out) >= n: break
print(json.dumps(out, ensure_ascii=False))
