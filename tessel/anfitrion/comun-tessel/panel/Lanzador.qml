import QtQuick
import Anfitrion
// org.kde.plasma.icon: abre su .desktop (o el guion) con el nombre y el icono que tenía en KDE.
Boton {
    simbolico: false
    icono: (datos.lanzador || {}).icono || "application-x-executable"
    ayuda: (datos.lanzador || {}).nombre || ""
    onClicked: Anfitrion.abrirDesktop((datos.lanzador || {}).abrir || "")
}
