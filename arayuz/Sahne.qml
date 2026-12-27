import QtQuick
import QtMultimedia

/* Önizleme: kırpma, döndürme ve ayna sonucu gibi görünür. Kırparken görüntünün tamamı ve çerçeve çıkar. */
Item {
    id: s
    property var k
    property var p
    property bool kirpiyor: false
    property real oran: 0                 // kırpma en/boy oranı, 0 = serbest
    property var kutu: [0, 0, 0, 0]       // düzenlenen kırpma
    property alias cikis: v
    property bool oynuyor: false
    signal tiklandi
    signal kutuDegisti
    readonly property var kes: kirpiyor || !p?.kirp ? [0, 0, k?.en ?? 16, k?.boy ?? 9] : p.kirp
    readonly property int don: p?.don ?? 0
    readonly property bool yan: don % 180 === 90
    readonly property real o: Math.min(width / (yan ? kes[3] : kes[2]), height / (yan ? kes[2] : kes[3]), 4)
    clip: true

    function sigdir(yeniOran) {
        oran = yeniOran; const [E, B] = [k.en, k.boy]; if (!oran) return
        const r = yan ? 1 / oran : oran; let w = kutu[2], h = w / r; if (h > B) { h = B; w = h * r } if (w > E) { w = E; h = w / r }
        const mx = kutu[0] + kutu[2] / 2, my = kutu[1] + kutu[3] / 2
        kutu = [Math.max(0, Math.min(E - w, mx - w / 2)), Math.max(0, Math.min(B - h, my - h / 2)), w, h]; kutuDegisti()
    }
    function boyutla(b, kx, ky, dx, dy) {
        const [E, B] = [k.en, k.boy], ez = Math.min(48, E, B); let [x, y, w, h] = b, x2 = x + w, y2 = y + h
        if (kx < 0) x = Math.max(0, Math.min(x2 - ez, x + dx)); if (kx > 0) x2 = Math.min(E, Math.max(x + ez, x2 + dx))
        if (ky < 0) y = Math.max(0, Math.min(y2 - ez, y + dy)); if (ky > 0) y2 = Math.min(B, Math.max(y + ez, y2 + dy))
        w = x2 - x; h = y2 - y
        if (oran) {
            const r = yan ? 1 / oran : oran
            if (kx === 0) w = h * r; else h = w / r
            const enCokW = kx < 0 ? x2 : kx > 0 ? E - b[0] : E, enCokH = ky < 0 ? y2 : ky > 0 ? B - b[1] : B
            if (h > enCokH) { h = enCokH; w = h * r } if (w > enCokW) { w = enCokW; h = w / r }
            x = kx < 0 ? x2 - w : kx > 0 ? b[0] : Math.max(0, Math.min(E - w, b[0] + b[2] / 2 - w / 2)); y = ky < 0 ? y2 - h : ky > 0 ? b[1] : Math.max(0, Math.min(B - h, b[1] + b[3] / 2 - h / 2))
        }
        kutu = [x, y, w, h]; kutuDegisti()
    }
    Item {
        id: ic
        anchors.centerIn: parent; width: s.kes[2] * s.o; height: s.kes[3] * s.o; clip: true
        rotation: s.don; Behavior on rotation { enabled: !Tema.duragan; RotationAnimation { duration: 160; direction: RotationAnimation.Shortest } }
        Item {
            anchors.fill: parent
            transform: Scale { origin.x: ic.width / 2; xScale: s.p?.ayna ? -1 : 1 }
            VideoOutput { id: v; x: -s.kes[0] * s.o; y: -s.kes[1] * s.o; width: (s.k?.en ?? 16) * s.o; height: (s.k?.boy ?? 9) * s.o; fillMode: VideoOutput.Stretch }
            Item {
                id: kr
                visible: s.kirpiyor; anchors.fill: parent
                readonly property real kx: s.kutu[0] * s.o
                readonly property real ky: s.kutu[1] * s.o
                readonly property real kw: s.kutu[2] * s.o
                readonly property real kh: s.kutu[3] * s.o
                Repeater { model: [[0, 0, kr.width, kr.ky], [0, kr.ky + kr.kh, kr.width, kr.height - kr.ky - kr.kh], [0, kr.ky, kr.kx, kr.kh], [kr.kx + kr.kw, kr.ky, kr.width - kr.kx - kr.kw, kr.kh]]
                    Rectangle { required property var modelData; x: modelData[0]; y: modelData[1]; width: Math.max(0, modelData[2]); height: Math.max(0, modelData[3]); color: "#a6000000" } }
                Rectangle { x: kr.kx; y: kr.ky; width: kr.kw; height: kr.kh; color: "transparent"; border { width: 2; color: "#ffffff" }
                    Repeater { model: 2; Rectangle { required property int index; x: parent.width * (index + 1) / 3; width: 1; height: parent.height; color: "#66ffffff" } }
                    Repeater { model: 2; Rectangle { required property int index; y: parent.height * (index + 1) / 3; height: 1; width: parent.width; color: "#66ffffff" } } }
                MouseArea {
                    x: kr.kx; y: kr.ky; width: kr.kw; height: kr.kh; cursorShape: Qt.SizeAllCursor; preventStealing: true
                    property point b; property var ilk
                    onPressed: m => { b = mapToItem(kr, m.x, m.y); ilk = s.kutu }
                    onPositionChanged: m => { const q = mapToItem(kr, m.x, m.y); s.kutu = [Math.max(0, Math.min(s.k.en - ilk[2], ilk[0] + (q.x - b.x) / s.o)), Math.max(0, Math.min(s.k.boy - ilk[3], ilk[1] + (q.y - b.y) / s.o)), ilk[2], ilk[3]]; s.kutuDegisti() }
                }
                Repeater {
                    model: [[-1, -1], [0, -1], [1, -1], [1, 0], [1, 1], [0, 1], [-1, 1], [-1, 0]]
                    Item {
                        id: tut
                        required property var modelData
                        x: kr.kx + kr.kw * (modelData[0] + 1) / 2 - 14; y: kr.ky + kr.kh * (modelData[1] + 1) / 2 - 14; width: 28; height: 28
                        Rectangle { anchors.centerIn: parent; width: tut.modelData[0] === 0 ? 26 : 12; height: tut.modelData[1] === 0 ? 26 : 12; radius: 3; color: Tema.vurgu; border { width: 1; color: "#40000000" } }
                        MouseArea {
                            anchors.fill: parent; preventStealing: true; property point b; property var ilk
                            cursorShape: tut.modelData[0] === 0 ? Qt.SizeVerCursor : tut.modelData[1] === 0 ? Qt.SizeHorCursor : tut.modelData[0] === tut.modelData[1] ? Qt.SizeFDiagCursor : Qt.SizeBDiagCursor
                            onPressed: m => { b = mapToItem(kr, m.x, m.y); ilk = s.kutu }
                            onPositionChanged: m => { const q = mapToItem(kr, m.x, m.y); s.boyutla(ilk, tut.modelData[0], tut.modelData[1], (q.x - b.x) / s.o, (q.y - b.y) / s.o) }
                        }
                    }
                }
            }
        }
    }
    MouseArea { anchors.fill: parent; enabled: !s.kirpiyor; onClicked: s.tiklandi() }
}
