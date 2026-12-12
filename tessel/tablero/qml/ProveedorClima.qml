import QtQuick
import Anfitrion
// El proveedor Tiempo del anfitrión (proveedores.py), con caché de 15 min compartida por todos los widgets.
// Si el anfitrión que corre es anterior y no lo registra, obj queda en null y Clima.qml usa curl.
QtObject { readonly property var obj: typeof Tiempo !== "undefined" ? Tiempo : null }
