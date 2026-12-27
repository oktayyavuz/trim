import QtQuick
import org.kde.kirigami as Kirigami

Rectangle {
    id: d
    property string simge
    property string ad
    property string yazi
    property string tus
    property bool secili: false
    property bool asil: false
    signal tiklandi
    width: yazi ? ic.implicitWidth + 26 : 38; height: 38; radius: 8; color: asil && !enabled ? Tema.ust : asil ? (f.containsMouse ? Qt.lighter(Tema.vurgu, 1.12) : Tema.vurgu) : secili ? "#ffffff" : f.containsMouse ? "#24ffffff" : yazi ? "#14ffffff" : "transparent"
    readonly property color renk: !enabled ? "#8f9096" : asil ? Tema.koyu : secili ? "#0f1216" : "#f4f5f7"
    property bool ustte: false
    activeFocusOnTab: true; border { width: activeFocus && klavye ? 2 : 0; color: asil ? "#ffffff" : Tema.vurgu }
    property bool klavye: false
    onActiveFocusChanged: klavye = activeFocus && !f.pressed
    Keys.onSpacePressed: tiklandi()
    Keys.onReturnPressed: tiklandi()
    Keys.onEnterPressed: tiklandi()
    Accessible.role: Accessible.Button; Accessible.name: ad || yazi; Accessible.onPressAction: tiklandi()
    Row {
        id: ic
        anchors.centerIn: parent; spacing: 8
        Kirigami.Icon { visible: d.simge !== ""; width: 20; height: 20; source: d.simge; isMask: true; color: d.renk; anchors.verticalCenter: parent.verticalCenter }
        Yazi { visible: d.yazi !== ""; text: d.yazi; color: d.renk; font { pixelSize: 15; weight: Font.DemiBold } anchors.verticalCenter: parent.verticalCenter }
    }
    MouseArea { id: f; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: d.tiklandi() }
    // İpucu pencereden taşmasın diye kenarda içeri kayar.
    Rectangle {
        visible: f.containsMouse && d.ad !== "" && gecikme.gecti; z: 9
        readonly property real sol: visible ? d.mapToItem(null, 0, 0).x : 0
        x: Math.max(8 - sol, Math.min((d.width - width) / 2, (d.Window.width ?? 9999) - sol - width - 8)); y: d.ustte ? -height - 8 : d.height + 8
        width: iy.implicitWidth + 20; height: 30; radius: 6; border { width: 1; color: Qt.lighter(Tema.ust, 1.5) } color: Tema.ust
        Yazi { id: iy; anchors.centerIn: parent; text: d.tus ? d.ad + "  " + d.tus : d.ad; font.pixelSize: 13 }
    }
    Timer { id: gecikme; property bool gecti: false; interval: 450; running: f.containsMouse; onTriggered: gecti = true; onRunningChanged: if (!f.containsMouse) gecti = false }
}
