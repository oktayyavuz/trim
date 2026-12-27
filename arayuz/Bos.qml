import QtQuick
import org.kde.kirigami as Kirigami

/* Video açılmadan önceki ekran: seç, bırak ya da son kurguya dön. */
Item {
    id: b
    property var sonlar: []
    property bool uzerinde: false
    signal sec
    signal ac(string yol)
    signal unut(string yol)
    Column {
        anchors.centerIn: parent; width: Math.min(560, parent.width - 60); spacing: 22
        Rectangle {
            width: parent.width; height: 210; radius: 14; color: b.uzerinde ? "#2a1a15" : Tema.kutu; border { width: b.uzerinde ? 2 : 1; color: b.uzerinde ? Tema.vurgu : Tema.cizgi }
            Column {
                anchors.centerIn: parent; spacing: 8
                Yazi { anchors.horizontalCenter: parent.horizontalCenter; text: b.uzerinde ? "Bırak, açılsın" : "Videoyu buraya bırak"; font { pixelSize: 23; weight: Font.Bold } }
                Yazi { anchors.horizontalCenter: parent.horizontalCenter; text: "Birkaç tanesini birden bırakırsan hepsi sırayla küçültülür."; color: Tema.soluk; font.pixelSize: 15 }
                Item { width: 1; height: 8 }
                Dugme { anchors.horizontalCenter: parent.horizontalCenter; asil: true; height: 44; yazi: "Video seç"; onTiklandi: b.sec() }
            }
        }
        Column {
            visible: b.sonlar.length > 0; width: parent.width; spacing: 2
            Yazi { text: "Son açılanlar"; color: Tema.soluk; font { pixelSize: 14; weight: Font.DemiBold } bottomPadding: 6 }
            Repeater {
                model: b.sonlar.slice(0, 5)
                Rectangle {
                    id: s
                    required property var modelData
                    width: parent.width; height: 48; radius: 8; color: f.containsMouse || xf.containsMouse ? Tema.ust : "transparent"
                    Accessible.role: Accessible.Button; Accessible.name: modelData.yol.split("/").pop(); Accessible.onPressAction: b.ac(modelData.yol)
                    MouseArea { id: f; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: b.ac(s.modelData.yol) }
                    Yazi { anchors { left: parent.left; right: su.left; margins: 12; verticalCenter: parent.verticalCenter } text: s.modelData.yol.split("/").pop(); elide: Text.ElideMiddle; font.pixelSize: 15 }
                    Yazi { id: su; anchors { right: xk.left; rightMargin: 10; verticalCenter: parent.verticalCenter } text: Depo.sure(s.modelData.sure) + "  ·  " + Depo.boyut(s.modelData.boyut); color: Tema.soluk; font.pixelSize: 14 }
                    Item { id: xk; anchors { right: parent.right; rightMargin: 6 } width: 34; height: parent.height
                        Accessible.role: Accessible.Button; Accessible.name: "Listeden çıkar"
                        Kirigami.Icon { anchors.centerIn: parent; width: 16; height: 16; source: "window-close"; isMask: true; color: xf.containsMouse ? "#ffffff" : Tema.soluk; opacity: f.containsMouse || xf.containsMouse ? 1 : 0 }
                        MouseArea { id: xf; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: b.unut(s.modelData.yol) } }
                }
            }
        }
    }
}
