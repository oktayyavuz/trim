import QtQuick
import trim

/* Zaman çizgisi. Kalan parçalar parlak, atılanlar karanlık. Tekerlek yakınlaştırır. */
Item {
    id: cz
    property var k
    property var p
    property real konum: 0
    property int secili: 0
    property real bas: 0                  // görünen aralığın başı (sn)
    property real genis: k?.sure ?? 1
    property var dalga: []
    property int nesil: 0
    property int adet: 0
    property var kareler: ({})
    signal git(real t)
    signal sec(int n)
    signal suruklemeBasladi
    signal parcaDegisti(int n, var yeni)
    signal suruklemeBitti
    readonly property real kare: 1 / (k?.kare ?? 30)
    readonly property real sure: k?.sure ?? 1
    readonly property real enAz: Math.min(sure, Math.max(.5, kare * 12))
    readonly property int serit: 66
    implicitHeight: 24 + serit + 40 + 10

    function xe(t) { return (t - bas) / genis * width }
    function te(x) { return bas + x / width * genis }
    function kareye(t) { return Math.max(0, Math.min(sure, Math.round(t / kare) * kare)) }
    function yakinlas(kat, x) { const t = te(x), g = Math.max(enAz, Math.min(sure, genis * kat)); bas = Math.max(0, Math.min(sure - g, t - x / width * g)); genis = g; iste.restart() }
    function kay(d) { bas = Math.max(0, Math.min(sure - genis, bas + d)); iste.restart() }
    function goster(t) { if (t < bas || t > bas + genis) { bas = Math.max(0, Math.min(sure - genis, t - genis * .1)); iste.restart() } }
    function yenile() { bas = 0; genis = sure; dalga = []; kareler = {}; iste.triggered(); Depo.cagir({ k: "dalga", yol: k.yol }) }
    function kareGeldi(o) { if (o.nesil !== nesil) return; const y = Object.assign({}, kareler); y[o.j] = o.yol; kareler = y }
    Timer {
        id: iste
        interval: 180
        onTriggered: { if (!cz.k || cz.width < 10) return; const en = cz.serit * Math.max(.6, Math.min(2.2, cz.k.en / cz.k.boy)); cz.adet = Math.max(4, Math.ceil(cz.width / en)); cz.nesil++; cz.kareler = {}; s0 = cz.bas; s1 = cz.genis; Depo.cagir({ k: "serit", yol: cz.k.yol, a: cz.bas, b: cz.bas + cz.genis, n: cz.adet, nesil: cz.nesil }) }
    }
    property real s0: 0
    property real s1: 1
    onWidthChanged: if (k) iste.restart()
    // Atılan aralıklar: kalan parçaların dışında kalan yerler
    readonly property var bosluk: { const l = (p?.parcalar ?? []).map(x => [x[0], x[1]]).sort((a, b) => a[0] - b[0]); let t = 0; const b = []; for (const x of l) { if (x[0] > t + kare / 2) b.push([t, x[0]]); t = Math.max(t, x[1]) } if (t < sure - kare / 2) b.push([t, sure]); return b }

    // Süre cetveli
    Item {
        width: parent.width; height: 24; clip: true
        readonly property real adim: { const l = [.1, .2, .5, 1, 2, 5, 10, 15, 30, 60, 120, 300, 600, 900, 1800, 3600]; return l.find(a => a / cz.genis * cz.width > 84) ?? 3600 }
        Repeater {
            model: Math.min(60, Math.ceil(cz.genis / parent.adim) + 2)
            Item {
                required property int index
                readonly property real t: (Math.floor(cz.bas / parent.adim) + index) * parent.adim
                x: cz.xe(t); visible: t <= cz.sure
                Rectangle { width: 1; height: 7; y: 17; color: "#565d6b" }
                Yazi { x: 5; y: 3; text: parent.parent.adim < 1 ? Depo.sure(parent.t, true) : Depo.sure(parent.t); color: Tema.soluk; font.pixelSize: 12 }
            }
        }
    }
    Item {
        id: gov
        y: 24; width: parent.width; height: cz.serit + 40; clip: true
        Rectangle { anchors.fill: parent; radius: 6; color: Tema.kutu }
        Repeater {
            model: cz.adet
            Image {
                required property int index
                x: cz.xe(cz.s0 + cz.s1 * index / cz.adet); width: cz.s1 / cz.adet / cz.genis * cz.width + 1; height: cz.serit
                source: Depo.adres(cz.kareler[index] ?? ""); asynchronous: true; fillMode: Image.PreserveAspectCrop; cache: false; opacity: status === Image.Ready ? 1 : 0
                Behavior on opacity { enabled: !Tema.duragan; NumberAnimation { duration: 140 } }
            }
        }
        Canvas {
            id: ses
            y: cz.serit; width: parent.width; height: 40
            Connections { target: cz; function onBasChanged() { ses.requestPaint() } function onGenisChanged() { ses.requestPaint() } function onDalgaChanged() { ses.requestPaint() } }
            onWidthChanged: requestPaint()
            onPaint: {
                const c = getContext("2d"), n = cz.dalga.length; c.reset(); if (!n) return
                c.fillStyle = "#7f8aa0"; const adim = 3
                for (let x = 0; x < width; x += adim) {
                    const i = Math.floor(cz.te(x) / cz.sure * n), j = Math.max(i + 1, Math.ceil(cz.te(x + adim) / cz.sure * n)); let m = 0
                    for (let q = i; q < j && q < n; q++) m = Math.max(m, cz.dalga[q]); const h = Math.max(1, m * (height - 8)); c.fillRect(x, (height - h) / 2, 2, h)
                }
            }
            Yazi { visible: !cz.k?.ses; anchors.centerIn: parent; text: "Bu videoda ses yok"; color: Tema.soluk; font.pixelSize: 13 }
        }
        Repeater { model: cz.bosluk; Rectangle { required property var modelData; x: cz.xe(modelData[0]); width: Math.max(0, cz.xe(modelData[1]) - x); height: gov.height; color: "#cc0b0d11"
            Rectangle { visible: parent.width > 40; anchors.centerIn: parent; width: ck.implicitWidth + 16; height: 22; radius: 5; color: "#990b0d11"; Yazi { id: ck; anchors.centerIn: parent; text: "çıkarıldı"; color: Tema.soluk; font.pixelSize: 12 } } } }
        MouseArea {
            id: fare
            anchors.fill: parent; hoverEnabled: true; preventStealing: true
            function al(m) { cz.git(cz.kareye(cz.te(m.x))) }
            onPressed: m => { const t = cz.te(m.x), n = cz.p.parcalar.findIndex(x => t >= x[0] && t < x[1]); if (n >= 0) cz.sec(n); al(m) }
            onPositionChanged: m => { if (pressed) al(m) }
            onWheel: w => { if (w.modifiers & Qt.ShiftModifier || Math.abs(w.angleDelta.x) > Math.abs(w.angleDelta.y)) cz.kay(-(w.angleDelta.x || w.angleDelta.y) / 1200 * cz.genis); else cz.yakinlas(w.angleDelta.y > 0 ? .8 : 1.25, w.x) }
        }
        Repeater {
            model: cz.p?.parcalar?.length ?? 0
            Item {
                id: par
                required property int index
                readonly property var a: cz.p.parcalar[index] ?? [0, 0]
                readonly property bool bu: index === cz.secili
                x: cz.xe(a[0]); width: Math.max(4, cz.xe(a[1]) - x); height: gov.height
                Rectangle { anchors.fill: parent; radius: 6; color: "transparent"; border { width: par.bu ? 3 : 2; color: par.bu ? Tema.vurgu : "#aab1bf" } }
                component Tut: Rectangle {
                    id: t
                    property int yan
                    width: 12; height: parent.height; radius: 6; color: par.bu ? Tema.vurgu : "#aab1bf"; x: yan ? parent.width - (par.width < 30 ? 6 : width) : (par.width < 30 ? -6 : 0)
                    Accessible.role: Accessible.Slider; Accessible.name: yan ? "Parçanın sonu" : "Parçanın başı"
                    Rectangle { anchors.centerIn: parent; width: 2; height: 22; radius: 1; color: "#80000000" }
                    MouseArea {
                        anchors { fill: parent; leftMargin: t.yan ? 0 : -6; rightMargin: t.yan ? -6 : 0 } cursorShape: Qt.SizeHorCursor; preventStealing: true
                        onPressed: { cz.sec(par.index); cz.suruklemeBasladi() }
                        onPositionChanged: m => {
                            // Komşu parçanın içine giremez
                            const l = cz.p.parcalar, b = l[par.index], x = mapToItem(gov, m.x, 0).x; let v = cz.kareye(cz.te(x)), alt = 0, ust = cz.sure
                            l.forEach((q, i) => { if (i === par.index) return; if (q[1] <= b[0] + cz.kare / 2) alt = Math.max(alt, q[1]); if (q[0] >= b[1] - cz.kare / 2) ust = Math.min(ust, q[0]) })
                            v = t.yan ? Math.min(ust, Math.max(b[0] + cz.kare, v)) : Math.max(alt, Math.min(b[1] - cz.kare, v))
                            if (Math.abs(v - b[t.yan]) < cz.kare / 4) return
                            cz.parcaDegisti(par.index, t.yan ? [b[0], v] : [v, b[1]]); cz.git(t.yan ? Math.max(b[0], v - cz.kare) : v)
                        }
                        onReleased: cz.suruklemeBitti()
                    }
                }
                Tut { yan: 0 }
                Tut { yan: 1 }
                Rectangle { visible: par.width > 96; x: 18; y: 6; width: sy.implicitWidth + 14; height: 22; radius: 5; color: "#b30b0d11"; Yazi { id: sy; anchors.centerIn: parent; text: Depo.sure(par.a[1] - par.a[0], true); font { pixelSize: 12; weight: Font.DemiBold } } }
            }
        }
    }
    // Oynatma çubuğu
    Item {
        x: cz.xe(cz.konum); y: 12; height: gov.y + gov.height - y; visible: x >= -1 && x <= cz.width + 1
        Rectangle { x: -1; width: 2; height: parent.height; color: "#ffffff" }
        Rectangle { x: -7; y: 0; width: 14; height: 12; radius: 3; color: "#ffffff" }
    }
    Rectangle {
        visible: fare.containsMouse && !fare.pressed; readonly property real t: cz.kareye(cz.te(fare.mouseX))
        x: Math.max(0, Math.min(cz.width - width, fare.mouseX - width / 2)); y: -8; width: ft.implicitWidth + 14; height: 24; radius: 5; color: "#ffffff"
        Yazi { id: ft; anchors.centerIn: parent; text: Depo.sure(parent.t, true); color: "#0f1216"; font { pixelSize: 13; weight: Font.DemiBold } }
    }
    // Yakınlaşınca nerede olduğunu gösteren çubuk
    Rectangle {
        visible: cz.genis < cz.sure * .995; anchors.bottom: parent.bottom; width: parent.width; height: 6; radius: 3; color: Tema.kutu
        Rectangle { x: cz.bas / cz.sure * parent.width; width: Math.max(24, cz.genis / cz.sure * parent.width); height: 6; radius: 3; color: "#6b7280"; MouseArea { anchors { fill: parent; margins: -6 } preventStealing: true; property real b; onPressed: m => b = m.x; onPositionChanged: m => cz.kay((m.x - b) / cz.width * cz.sure) } }
    }
}
