import QtQuick

/* Yan yana seçenekler; biri seçili. */
Row {
    id: s
    property var liste: []          // [[değer, yazı], ...]
    property var deger
    property real boy: 34
    signal secildi(var deger)
    spacing: 4; activeFocusOnTab: true
    function kay(n) { const i = liste.findIndex(x => x[0] === deger), j = Math.max(0, Math.min(liste.length - 1, i + n)); if (j !== i) secildi(liste[j][0]) }
    Keys.onLeftPressed: kay(-1)
    Keys.onRightPressed: kay(1)
    Repeater {
        model: s.liste
        Rectangle {
            required property var modelData
            readonly property bool bu: s.deger === modelData[0]
            width: s.width > 0 && s.parent ? (s.width - s.spacing * (s.liste.length - 1)) / s.liste.length : y.implicitWidth + 24; height: s.boy; radius: 7; border { width: bu && s.activeFocus ? 2 : 0; color: Tema.vurgu }
            color: bu ? "#ffffff" : f.containsMouse ? Qt.lighter(Tema.ust, 1.25) : Tema.ust
            Accessible.role: Accessible.RadioButton; Accessible.name: modelData[1]; Accessible.checked: bu; Accessible.onPressAction: s.secildi(modelData[0])
            Yazi { id: y; anchors.centerIn: parent; width: Math.min(implicitWidth, parent.width - 8); text: parent.modelData[1]; color: parent.bu ? "#0f1216" : Tema.yazi; font { pixelSize: 14; weight: Font.DemiBold } }
            MouseArea { id: f; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: s.secildi(parent.modelData[0]) }
        }
    }
}
