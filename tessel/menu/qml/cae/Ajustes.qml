import QtQuick
import QtQuick.Controls as QQC
import org.kde.kirigami as Kirigami
import org.kde.kcmutils as KCM

KCM.SimpleKCM {
    property alias cfg_juegos: c_juegos.checked
    property alias cfg_internet: c_internet.checked
    property alias cfg_archivos: c_archivos.checked
    property alias cfg_comandos: c_comandos.checked
    property alias cfg_fondos: c_fondos.checked
    property alias cfg_ajustes: c_ajustes.checked
    property alias cfg_bloquear: c_bloquear.checked
    property alias cfg_captura: c_captura.checked
    property alias cfg_silencio: c_silencio.checked
    property alias cfg_noche: c_noche.checked
    property alias cfg_ventanas: c_ventanas.checked
    property alias cfg_terminal: c_terminal.checked
    property alias cfg_monitor: c_monitor.checked
    property alias cfg_personalizar: c_personalizar.checked
    Kirigami.FormLayout {
        QQC.CheckBox { id: c_juegos; text: "Mostrar Juegos" }
        QQC.CheckBox { id: c_internet; text: "Mostrar Internet" }
        QQC.CheckBox { id: c_archivos; text: "Mostrar Archivos" }
        QQC.CheckBox { id: c_comandos; text: "Mostrar la página de comandos" }
        QQC.CheckBox { id: c_fondos; text: "Mostrar Fondos" }
        QQC.CheckBox { id: c_ajustes; text: "Mostrar Ajustes" }
        QQC.CheckBox { id: c_bloquear; text: "Comando: Bloquear" }
        QQC.CheckBox { id: c_captura; text: "Comando: Captura" }
        QQC.CheckBox { id: c_silencio; text: "Comando: Silenciar" }
        QQC.CheckBox { id: c_noche; text: "Comando: Luz nocturna" }
        QQC.CheckBox { id: c_ventanas; text: "Comando: Ventanas" }
        QQC.CheckBox { id: c_terminal; text: "Comando: Terminal" }
        QQC.CheckBox { id: c_monitor; text: "Comando: Monitor" }
        QQC.CheckBox { id: c_personalizar; text: "Comando: Personalizar" }
    }
}
