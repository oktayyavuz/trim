pragma Singleton
import QtQuick
import org.kde.kirigami.platform as Platform

QtObject {
    readonly property color zemin: "#0e1015"
    readonly property color kutu: "#171a21"
    readonly property color ust: "#20242d"
    readonly property color cizgi: "#2b303b"
    readonly property color yazi: "#f3f4f6"
    readonly property color soluk: "#a9b0bd"
    readonly property color vurgu: "#ff7452"
    readonly property color koyu: "#190b06"
    readonly property color hata: "#ff9c8f"
    readonly property bool duragan: Platform.Units.longDuration <= 1
    property list<FontLoader> _yazilar: [
        FontLoader { source: Qt.resolvedUrl("yazi/Onest_500Medium.ttf") },
        FontLoader { source: Qt.resolvedUrl("yazi/Onest_600SemiBold.ttf") },
        FontLoader { source: Qt.resolvedUrl("yazi/Onest_700Bold.ttf") }
    ]
}
