import QtQuick

Item {
    id: a
    property string yazi
    property string alt
    property bool acik: false
    signal degisti(bool acik)
    height: ic.implicitHeight + 12; width: parent?.width ?? 200
    Accessible.role: Accessible.CheckBox; Accessible.name: yazi; Accessible.checked: acik; Accessible.onPressAction: degisti(!acik)
    Column {
        id: ic
        anchors { left: parent.left; right: d.left; rightMargin: 12; verticalCenter: parent.verticalCenter } spacing: 2
        Yazi { width: parent.width; text: a.yazi; font.pixelSize: 15; wrapMode: Text.Wrap; elide: Text.ElideNone }
        Yazi { visible: a.alt !== ""; width: parent.width; text: a.alt; color: Tema.soluk; font.pixelSize: 13; wrapMode: Text.Wrap; elide: Text.ElideNone }
    }
    Rectangle {
        id: d
        anchors { right: parent.right; verticalCenter: parent.verticalCenter } width: 40; height: 24; radius: 12; color: a.acik ? Tema.vurgu : "#3a404d"
        Rectangle { width: 18; height: 18; radius: 9; y: 3; x: a.acik ? 19 : 3; color: a.acik ? Tema.koyu : "#e8eaee"; Behavior on x { enabled: !Tema.duragan; NumberAnimation { duration: 110 } } }
    }
    MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: a.degisti(!a.acik) }
}
