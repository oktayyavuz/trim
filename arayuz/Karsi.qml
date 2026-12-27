import QtQuick

/* Küçültmeden önce ve sonra; ortadaki çizgi sürüklenir. */
Rectangle {
    id: q
    property var secim: null
    property real ayrim: .5
    signal kapat
    visible: secim !== null; color: "#f20e1015"
    readonly property real puan: secim?.puan ?? 0
    MouseArea { anchors.fill: parent; hoverEnabled: true; onWheel: {} }
    Column {
        id: ust
        anchors { top: parent.top; topMargin: 18; horizontalCenter: parent.horizontalCenter } spacing: 3
        Yazi { anchors.horizontalCenter: parent.horizontalCenter; text: q.puan >= 90 ? "Farkı görmek zor olacak" : q.puan >= 78 ? "Biraz yumuşayacak" : q.puan >= 62 ? "Ayrıntılar bulanıklaşacak" : "Gözle görülür bozulacak"; font { pixelSize: 21; weight: Font.Bold } }
        Yazi { anchors.horizontalCenter: parent.horizontalCenter; text: q.puan >= 78 ? "Videonun üç yerinden örnek alınıp denendi." : "Daha temiz görünmesi için videoyu kısalt ya da sınırı büyüt."; color: Tema.soluk; font.pixelSize: 15 }
    }
    Item {
        id: al
        anchors { top: ust.bottom; topMargin: 14; bottom: kp.top; bottomMargin: 14; left: parent.left; right: parent.right; margins: 20 }
        Image { id: once; anchors.fill: parent; fillMode: Image.PreserveAspectFit; source: Depo.adres(q.secim?.once ?? ""); cache: false }
        readonly property real sol: (width - once.paintedWidth) / 2
        readonly property real bol: sol + once.paintedWidth * q.ayrim
        Item { x: al.bol; width: al.width - x; height: al.height; clip: true; Image { x: -parent.x; width: al.width; height: al.height; fillMode: Image.PreserveAspectFit; source: Depo.adres(q.secim?.sonra ?? ""); cache: false } }
        Rectangle { x: al.bol - 1; y: (al.height - once.paintedHeight) / 2; width: 2; height: once.paintedHeight; color: "#ffffff"
            Rectangle { anchors.centerIn: parent; width: 14; height: 44; radius: 7; color: "#ffffff"; Rectangle { anchors.centerIn: parent; width: 2; height: 18; color: "#80000000" } } }
        component Et: Rectangle { property alias m: y.text; width: y.implicitWidth + 18; height: 28; radius: 6; color: "#cc0e1015"; Yazi { id: y; anchors.centerIn: parent; font { pixelSize: 14; weight: Font.DemiBold } } }
        Et { m: "Şimdi"; x: al.sol + 12; y: (al.height - once.paintedHeight) / 2 + 12; visible: al.bol - al.sol > width + 20 }
        Et { m: "Kaydedince"; x: al.sol + once.paintedWidth - width - 12; y: (al.height - once.paintedHeight) / 2 + 12; visible: al.sol + once.paintedWidth - al.bol > width + 20 }
        MouseArea { anchors.fill: parent; cursorShape: Qt.SplitHCursor; preventStealing: true; function a(m) { q.ayrim = Math.max(0, Math.min(1, (m.x - al.sol) / Math.max(1, once.paintedWidth))) } onPressed: m => a(m); onPositionChanged: m => { if (pressed) a(m) } }
    }
    Dugme { id: kp; anchors { bottom: parent.bottom; bottomMargin: 18; horizontalCenter: parent.horizontalCenter } yazi: "Düzenlemeye dön"; onTiklandi: q.kapat() }
}
