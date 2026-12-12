import QtQuick
// Acciones rápidas compartidas por el widget y los menús: [clave, nombre, icono, orden]
QtObject {
    readonly property string atajo: "qdbus org.kde.kglobalaccel /component/"
    readonly property var lista: [
        ["bloquear", "Bloquear", "system-lock-screen-symbolic", "tessel-shell-lock"],
        ["captura", "Captura", "camera-photo-symbolic", "tessel-capture --capture area"],
        ["silencio", "Silenciar", "audio-volume-muted-symbolic", "wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle"],
        ["noche", "Luz nocturna", "weather-clear-night-symbolic", "tessel-settings --section nightlight"],
        ["molestar", "No molestar", "notifications-disabled-symbolic", "tessel-notifications --settings"],
        ["fondo", "Otro fondo", "view-refresh-symbolic", "\"$HOME/.local/bin/wwrs\" step random || \"$HOME/.local/bin/wwrs\" step next"],
        ["ventanas", "Ventanas", "view-grid-symbolic", "tessel-shell-cli show-activities"],
        ["terminal", "Terminal", "utilities-terminal-symbolic", "tessel-action terminal"],
        ["monitor", "Monitor", "utilities-system-monitor-symbolic", "tessel-system-monitor"],
        ["mover", "Mover widgets", "transform-move-symbolic", "tessel-settings --section layout"],
        ["personalizar", "Personalizar", "configure-symbolic", "\"$HOME/.local/bin/selector-escritorios\" --personalizar"],
        ["suspender", "Suspender", "system-suspend-symbolic", "systemctl suspend"]
    ]
}
