#!/usr/bin/env python3
"""Genera qml/<prefijo>/ con los QML de los plasmoides de menú y juegos, adaptados para correr sin Plasma.

Se copian tal cual y solo se cambia lo que depende de plasmashell:
  Kicker.DashboardWindow → comun/DashboardWindow.qml (layer-shell)
  Kicker.RootModel       → RootModel de menu.py (lee los .desktop)
  Plasmoid.configuration → singleton Plasmoid de menu.py
  Shell.qml              → el del anfitrión (QProcess en vez de plasma5support)
  órdenes de KDE         → sus equivalentes de Tessel
Vuelve a ejecutarlo después de plasmoides/derivar.py.
"""
import os, re, shutil

AQUI = os.path.dirname(os.path.abspath(__file__))
PLASMOIDES = os.path.join(AQUI, "..", "..", "plasmoides")
SHELL = os.path.join(AQUI, "..", "anfitrion", "comun-tessel", "Shell.qml")
ORIGENES = {"p5": "p5.menu", "nar": "nar.menu", "p3": "p3.menu", "cae": "cae.menu", "esc": "esc.juegos"}

IMPORTS_FUERA = ("org.kde.plasma.plasmoid", "org.kde.plasma.plasma5support", "org.kde.plasma.private.kicker",
                 "org.kde.plasma.core")

# KDE → Tessel (texto exacto dentro de los QML)
ORDENES = [
    ('kioclient exec \\"$HOME\\"', 'tessel-files --home'),
    ('systemsettings kcm_wallpaper', 'tessel-settings --section theme'),
    ('exec("systemsettings")', 'exec("tessel-settings")'),
    ('qdbus org.kde.LogoutPrompt /LogoutPrompt org.kde.LogoutPrompt.promptAll', 'tessel-action session-menu'),
    ('"kioclient exec " +', '"gio launch " +'),  # cae.apps: abrir un .desktop
]
# Acciones.qml: clave → orden nueva (las demás se quedan igual)
ACCIONES = {
    "bloquear": "tessel-shell-lock",
    "captura": "tessel-capture --capture area",
    "noche": "tessel-settings --section nightlight",
    "molestar": "tessel-notifications --settings",
    "ventanas": "tessel-shell-cli show-activities",
    "terminal": "tessel-action terminal",
    "monitor": "tessel-system-monitor",
    "mover": "tessel-settings --section layout",
}


def adaptar(t):
    lineas = []
    for l in t.split("\n"):
        s = l.strip()
        if s.startswith("import ") and s.split()[1] in IMPORTS_FUERA:
            continue
        if re.match(r"Plasmoid\.(on\w+|backgroundHints)\s*:", s):
            continue
        lineas.append(l)
    t = "\n".join(lineas)
    if "Kicker." in t or "Plasmoid." in t:
        t = re.sub(r"^(import QtQuick\n)", r"\1import EscritorioPy\n", t, count=1)
    t = t.replace("Kicker.DashboardWindow", "DashboardWindow").replace("Kicker.RootModel", "RootModel")
    for a, b in ORDENES:
        t = t.replace(a, b)
    return t


def acciones(t):
    def cambia(m):
        nueva = ACCIONES.get(m[2])
        return m[1] + '"' + nueva.replace('"', '\\"') + '"' + m[3] if nueva else m[0]
    return re.sub(r'^(\s*\["(\w+)", "[^"]*", "[^"]*", ).*?(\],?)$', cambia, t, flags=re.M)


def generar():
    for pfx, origen in ORIGENES.items():
        src = os.path.join(PLASMOIDES, origen, "contents", "ui")
        dst = os.path.join(AQUI, "qml", pfx)
        shutil.rmtree(dst, ignore_errors=True)
        shutil.copytree(src, dst)
        for f in os.listdir(dst):
            ruta = os.path.join(dst, f)
            if f.endswith(".qml"):
                t = open(ruta, encoding="utf-8").read()
                t = adaptar(t)
                if f == "Acciones.qml":
                    t = acciones(t)
                open(ruta, "w", encoding="utf-8").write(t)
        shutil.copy(SHELL, os.path.join(dst, "Shell.qml"))
        for f in os.listdir(os.path.join(AQUI, "comun")):
            shutil.copy(os.path.join(AQUI, "comun", f), dst)
        resto = [l for f in os.listdir(dst) if f.endswith(".qml")
                 for l in open(os.path.join(dst, f), encoding="utf-8") if "org.kde.plasma" in l and l.startswith("import")]
        print(f"qml/{pfx}: listo" + (f" (quedan imports de Plasma: {resto})" if resto else ""))


if __name__ == "__main__":
    generar()
