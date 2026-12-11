import QtQuick
// Acciones rápidas compartidas por el widget y los menús: [clave, nombre, icono, orden]
QtObject {
    readonly property string atajo: "qdbus org.kde.kglobalaccel /component/"
    readonly property var lista: [
        ["bloquear", "Bloquear", "system-lock-screen-symbolic", "loginctl lock-session"],
        ["captura", "Captura", "camera-photo-symbolic", "spectacle -r"],
        ["silencio", "Silenciar", "audio-volume-muted-symbolic", "wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle"],
        ["noche", "Luz nocturna", "weather-clear-night-symbolic", atajo + "kwin invokeShortcut 'Toggle Night Color'"],
        ["molestar", "No molestar", "notifications-disabled-symbolic", atajo + "plasmashell invokeShortcut 'toggle do not disturb'"],
        ["fondo", "Otro fondo", "view-refresh-symbolic", "\"$HOME/.local/bin/wwrs\" step random || \"$HOME/.local/bin/wwrs\" step next"],
        ["ventanas", "Ventanas", "view-grid-symbolic", atajo + "kwin invokeShortcut Overview"],
        ["terminal", "Terminal", "utilities-terminal-symbolic", "konsole"],
        ["monitor", "Monitor", "utilities-system-monitor-symbolic", "plasma-systemmonitor"],
        ["mover", "Mover widgets", "transform-move-symbolic", "busctl --user set-property org.kde.plasmashell /PlasmaShell org.kde.PlasmaShell editMode b true"],
        ["personalizar", "Personalizar", "configure-symbolic", "\"$HOME/.local/bin/selector-escritorios\" --personalizar"],
        ["suspender", "Suspender", "system-suspend-symbolic", "systemctl suspend"]
    ]
}
