import QtQuick

/* Düğmenin üstünde açılan küçük kutu. Dışına basınca ya da Esc ile kapanır. */
Item {
    id: a
    property Item yer
    property bool acik: false
    default property alias icerik: k.data
    property real en: 280
    visible: acik; anchors.fill: parent; z: 40
    function ac(o) { yer = o; acik = true }
    MouseArea { anchors.fill: parent; onPressed: a.acik = false; onWheel: {} }
    Rectangle {
        readonly property point n: a.acik && a.yer ? a.yer.mapToItem(a, 0, 0) : Qt.point(0, 0)
        x: Math.max(10, Math.min(a.width - width - 10, n.x + (a.yer?.width ?? 0) / 2 - width / 2)); y: Math.max(10, n.y - height - 10)
        width: a.en; height: k.implicitHeight + 28; radius: 11; color: Tema.ust; border { width: 1; color: Tema.cizgi }
        MouseArea { anchors.fill: parent }
        Column { id: k; x: 14; y: 14; width: parent.width - 28; spacing: 8 }
    }
}
