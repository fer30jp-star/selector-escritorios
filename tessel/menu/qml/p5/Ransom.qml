import QtQuick
// Letras recortadas de revista
Row {
    id: r
    property string text: ""
    property real size: 60
    spacing: size*0.03
    readonly property var pal: [["#f6f4ef","#0b0b0b"],["#0b0b0b","#f6f4ef"],["#e60012","#f6f4ef"],["#f6f4ef","#e60012"]]
    Repeater {
        model: r.text.length
        Item {
            id: l
            required property int index
            readonly property string ch: r.text[index]
            readonly property int h: (index*7+r.text.charCodeAt(index)*13)%17
            readonly property var c: r.pal[h%4]
            readonly property real fs: r.size*(0.8+(h%5)*0.08)
            width: ch===" " ? r.size*0.3 : t.implicitWidth+fs*0.24; height: r.size*1.35
            Rectangle { visible: l.ch!==" "; anchors.centerIn: parent; width: parent.width; height: l.fs*1.22; rotation: (l.h%7-3)*2.4; color: l.c[0]; border.color: l.c[0]==="#f6f4ef" ? "#0b0b0b" : "#f6f4ef"; border.width: Math.max(1,r.size*0.035); antialiasing: true
                Text { renderType: Text.CurveRendering; id: t; anchors.centerIn: parent; text: l.ch; color: l.c[1]; font.family: l.h%3 ? "Anton" : "Bebas Neue"; font.pixelSize: l.fs } }
        }
    }
}
