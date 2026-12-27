import QtQuick

Item {
    id: k
    property real deger: 0          // 0-1
    property real isaret: -1        // varsayılan yer, çift tıklayınca döner
    property string ad
    signal degisti(real d)
    signal bitti
    signal basa
    height: 30
    Accessible.role: Accessible.Slider; Accessible.name: ad
    Rectangle { anchors.verticalCenter: parent.verticalCenter; width: parent.width; height: 6; radius: 3; color: "#3a404d"; Rectangle { width: parent.width * k.deger; height: 6; radius: 3; color: Tema.vurgu } }
    Rectangle { visible: k.isaret >= 0; x: parent.width * k.isaret - 1; anchors.verticalCenter: parent.verticalCenter; width: 2; height: 14; color: "#6b7280" }
    Rectangle { x: (parent.width - width) * k.deger; anchors.verticalCenter: parent.verticalCenter; width: 18; height: 18; radius: 9; color: "#ffffff" }
    MouseArea {
        anchors.fill: parent; cursorShape: Qt.PointingHandCursor
        function al(m) { let d = Math.max(0, Math.min(1, m.x / width)); if (k.isaret >= 0 && Math.abs(d - k.isaret) < .025) d = k.isaret; k.degisti(d) }
        onPressed: m => al(m); onPositionChanged: m => { if (pressed) al(m) } onReleased: k.bitti(); onDoubleClicked: k.basa()
        onWheel: w => { k.degisti(Math.max(0, Math.min(1, k.deger + (w.angleDelta.y > 0 ? .02 : -.02)))); k.bitti() }
    }
}
