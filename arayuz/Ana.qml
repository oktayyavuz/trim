import QtQuick
import QtQuick.Window
import QtQuick.Dialogs
import QtMultimedia
import trim

Window {
    id: kok
    property var k: null                   // açık video
    property var p: null                   // kurgu
    property var c: ({ tur: "boyut", bayt: 10485760, kod: "h264", enbuyuk: 0, temizle: true, klasor: "", ad: "" })
    property var geri: []
    property var ileri: []
    property int secili: 0
    property real konum: 0
    property bool oynuyor: false
    property bool kirpiyor: false
    property var is: null
    property var tahmin: null
    property var toplu: []                 // boş değilse toplu küçültme ekranı
    property var sonlar: []
    property bool kapanabilir: false
    property string acilisHatasi: ""
    readonly property bool topluMu: toplu.length > 0
    readonly property bool acik: k !== null && !topluMu
    readonly property bool calisiyor: is?.durum === "suruyor" || is?.durum === "sirada" || toplu.some(x => x.durum === "suruyor" || x.durum === "sirada")
    readonly property real kare: 1 / (k?.kare ?? 30)
    width: Math.min(1360, Screen.width * .84); height: Math.min(880, Screen.height * .84)
    minimumWidth: 940; minimumHeight: 620
    visible: true; color: Tema.zemin
    title: topluMu ? toplu.length + " video - Trim" : k ? k.yol.split("/").pop() + " - Trim" : "Trim"

    // --- Açma ve saklama
    function ac(yol) {
        const r = Depo.cagir({ k: "ac", yol: yol }); acilisHatasi = r.hata ?? ""
        if (r.hata) { if (k) bildir(r.hata); return false }
        oynuyor = false; kirpiyor = false; is = null; onizleme = null; hazirlik = -1; geri = []; ileri = []; secili = 0; konum = 0; toplu = []
        k = r.kaynak; p = r.kayit?.proje ?? temiz(); if (r.kayit?.cikti) c = Object.assign({}, c, r.kayit.cikti, { ad: "" })
        if (!p.parcalar?.length) p = temiz()
        oyn.source = Depo.adres(k.yol); oyn.pause(); cizgi.yenile(); hesapla.restart(); git(p.parcalar[0][0]); alan.forceActiveFocus()
        if (r.kayit && JSON.stringify(p) !== JSON.stringify(temiz())) bildir("Kaldığın yerden açıldı")
        return true
    }
    function ekle(l) {
        l = l.filter(x => x); if (!l.length) return
        if (calisiyor) return bildir("Önce süren iş bitsin ya da durdur")
        if (l.length === 1 && !topluMu) return ac(l[0])
        oynuyor = false; oyn.pause(); kirpiyor = false; is = null; onizleme = null
        const v = toplu.slice(); for (const y of l) if (!v.some(x => x.yol === y)) { const r = Depo.cagir({ k: "ac", yol: y }); v.push({ yol: y, kaynak: r.kaynak, hata: r.hata ?? "" }) }
        toplu = v; if (c.tur === "kayipsiz" || c.tur === "gif") c = Object.assign({}, c, { tur: "boyut", bayt: c.bayt || 10485760 })
    }
    function temiz() { return { parcalar: [[0, k.sure]], kirp: null, don: 0, ayna: false, hiz: 1, ses: 1 } }
    Timer { id: sakla; interval: 700; onTriggered: if (kok.k) Depo.cagir({ k: "sakla", yol: kok.k.yol, proje: kok.p, cikti: kok.c }) }
    Timer { id: hesapla; interval: 60; onTriggered: if (kok.k) kok.tahmin = Depo.cagir({ k: "tahmin", yol: kok.k.yol, proje: kok.p, cikti: kok.c }) }

    // --- Kurgu
    function kaydetGeri() { geri = geri.concat([JSON.stringify(p)]).slice(-200); ileri = [] }
    function kur(o) { p = Object.assign({}, p, o); if (is && !calisiyor) is = null; if (hazirlik >= 0) { Depo.cagir({ k: "onizleme-dur" }); hazirlik = -1 } hesapla.restart(); sakla.restart() }
    function degistir(o) { if (JSON.stringify(Object.assign({}, p, o)) === JSON.stringify(p)) return; kaydetGeri(); kur(o) }
    function geriAl() { if (!geri.length) return; const g = geri.slice(), s = g.pop(); ileri = ileri.concat([JSON.stringify(p)]); geri = g; secili = 0; kur(JSON.parse(s)) }
    function yinele() { if (!ileri.length) return; const g = ileri.slice(), s = g.pop(); geri = geri.concat([JSON.stringify(p)]); ileri = g; secili = 0; kur(JSON.parse(s)) }
    function parcada(t) { return p.parcalar.findIndex(x => t >= x[0] - kare / 4 && t < x[1] - kare / 4) }
    function bol() {
        const n = parcada(konum); if (n < 0) return bildir("Burası zaten çıkarılmış")
        const [a, b] = p.parcalar[n]; if (konum - a < kare * .9 || b - konum < kare * .9) return bildir("Bölmek için çubuğu parçanın içine getir")
        const l = p.parcalar.slice(); l.splice(n, 1, [a, konum], [konum, b]); degistir({ parcalar: l }); secili = n + 1
    }
    function parcaSil() {
        if (p.parcalar.length < 2) return bildir("Tek parça kaldı. Önce bölmek istediğin yerde S'ye bas")
        const l = p.parcalar.slice(), n = Math.min(secili, l.length - 1); l.splice(n, 1); degistir({ parcalar: l }); secili = Math.min(n, l.length - 1); git(l[secili][0])
    }
    function ucKoy(yan) {
        let n = parcada(konum); if (n < 0) n = Math.min(secili, p.parcalar.length - 1); const l = p.parcalar.slice(), b = l[n].slice(), v = yan ? Math.min(k.sure, konum + kare) : konum
        const alt = Math.max(0, ...l.filter((q, i) => i !== n && q[1] <= b[0] + kare / 2).map(q => q[1])), ust = Math.min(k.sure, ...l.filter((q, i) => i !== n && q[0] >= b[1] - kare / 2).map(q => q[0]))
        b[yan] = Math.max(alt, Math.min(ust, v)); if (b[1] - b[0] < kare * .9) return bildir(yan ? "Son, baştan önce olamaz" : "Baş, sondan sonra olamaz")
        l[n] = b; degistir({ parcalar: l }); secili = n
    }

    // --- Oynatma: atılan yerlerin üstünden atlar
    property real hedef: -1
    function git(t) { konum = Math.max(0, Math.min(k.sure - kare / 2, t)); hedef = konum; if (!ara.running) ara.start() }
    Timer { id: ara; interval: 45; triggeredOnStart: true; onTriggered: if (kok.hedef >= 0) { oyn.position = Math.round((kok.hedef + kok.kare * .3) * 1000); kok.hedef = -1; restart() } }
    function oynat() {
        if (!k || kirpiyor) return
        if (oynuyor) { oynuyor = false; oyn.pause(); return }
        const l = p.parcalar; let n = parcada(konum)
        if (n < 0 || (n === l.length - 1 && konum > l[n][1] - kare * 2)) { n = l.findIndex(x => x[0] > konum); if (n < 0) n = 0; git(l[n][0]) }
        calan = n; oynuyor = true; oyn.play()
    }
    property int calan: 0
    FrameAnimation {
        running: kok.oynuyor
        onTriggered: {
            if (kok.hedef >= 0 || ara.running) return
            const l = kok.p.parcalar, t = oyn.position / 1000, b = l[Math.min(kok.calan, l.length - 1)]
            if (t < b[1] - kok.kare * .6 && oyn.playbackState === MediaPlayer.PlayingState) { if (t >= b[0] - .3) kok.konum = t; return }
            if (kok.calan + 1 < l.length) { kok.calan++; const y = l[kok.calan][0]; if (Math.abs(y - b[1]) > kok.kare / 2) kok.git(y); return }
            kok.oynuyor = false; oyn.pause(); kok.git(b[1] - kok.kare)
        }
    }
    MediaPlayer {
        id: oyn
        videoOutput: sahne.cikis; audioOutput: AudioOutput { volume: Math.min(1, kok.p?.ses ?? 1); muted: (kok.p?.ses ?? 1) === 0 }
        playbackRate: kok.p?.hiz ?? 1
        onErrorOccurred: (e, m) => kok.bildir("Önizleme oynatılamıyor, ama kesip kaydedebilirsin")
    }

    // --- Kaydetme
    property var onizleme: null
    property real hazirlik: -1
    function ayarla(y) { c = y; if (is && !calisiyor) is = null; if (hazirlik >= 0) { Depo.cagir({ k: "onizleme-dur" }); hazirlik = -1 } hesapla.restart(); if (!topluMu) sakla.restart() }
    function kaydet() {
        if (calisiyor || kirpiyor) return
        if (topluMu) {
            toplu = toplu.map(x => { if (x.hata && !x.kaynak || x.durum === "bitti") return x; const r = Depo.cagir({ k: "kaydet", yol: x.yol, proje: { parcalar: [] }, cikti: c }); return Object.assign({}, x, { id: r.id, durum: r.hata ? "" : "sirada", hata: r.hata ?? "", oran: 0 }) }); return
        }
        if (!k || !tahmin || tahmin.hata) return
        oynuyor = false; oyn.pause(); const r = Depo.cagir({ k: "kaydet", yol: k.yol, proje: p, cikti: c }); is = r.hata ? { durum: "hata", mesaj: r.hata } : { id: r.id, durum: "sirada", oran: 0, mesaj: "Hazırlanıyor" }
    }
    function durdur() { if (topluMu) for (const x of toplu) { if (x.durum === "sirada" || x.durum === "suruyor") Depo.cagir({ k: "iptal", id: x.id }) } else if (is) Depo.cagir({ k: "iptal", id: is.id }) }
    function eylem(ad, yol) { const r = Depo.cagir({ k: ad, yol: yol }); if (r?.hata) bildir(r.hata); else if (ad === "kopyala") bildir("Kopyalandı. Sohbete yapıştırabilirsin") }
    function bildir(m) { bild.text = m; bildSure.restart() }
    Connections {
        target: Arka
        function onOlay(v) {
            const o = JSON.parse(v)
            if (o.o === "kare") cizgi.kareGeldi(o)
            else if (o.o === "dalga") { if (kok.k && o.yol === kok.k.yol) cizgi.dalga = o.v }
            else if (o.o === "onizleme") { if (o.oran !== undefined) kok.hazirlik = o.oran; else { kok.hazirlik = -1; if (o.hata) kok.bildir(o.hata); else { karsi.ayrim = .5; kok.onizleme = o.secim; hesapla.restart() } } }
            else if (o.o === "is") {
                if (kok.topluMu) {
                    kok.toplu = kok.toplu.map(x => x.id === o.id ? Object.assign({}, x, o, o.durum === "hata" ? { hata: o.mesaj } : {}) : x)
                    if (o.durum !== "suruyor" && !kok.calisiyor && !kok.active) Depo.cagir({ k: "bildir", baslik: "Videolar hazır", yazi: kok.toplu.filter(x => x.durum === "bitti").length + " video küçültüldü" })
                } else if (kok.is?.id === o.id) {
                    kok.is = o.durum === "iptal" ? null : o; if (o.durum === "iptal") kok.bildir("Durduruldu")
                    if (!kok.active && o.durum === "bitti") Depo.cagir({ k: "bildir", baslik: "Video hazır", yazi: Depo.boyut(o.sonuc.bayt) + ", " + o.sonuc.yol.split("/").pop() })
                    if (!kok.active && o.durum === "hata") Depo.cagir({ k: "bildir", baslik: "Video kaydedilemedi", yazi: o.mesaj })
                }
            }
        }
    }
    onClosing: e => { if (calisiyor && !kapanabilir) { e.accepted = false; sor.visible = true } else if (sakla.running) { sakla.stop(); sakla.triggered() } }
    Component.onCompleted: { Arka.hazir(); sonlar = Depo.cagir({ k: "sonlar" }); if (sonlar[0]?.cikti) c = Object.assign({}, c, sonlar[0].cikti, { ad: "" }); alan.forceActiveFocus(); const l = JSON.parse(Arka.dosyalar()); if (l.length) Qt.callLater(ekle, l) }
    FileDialog { id: sec; title: "Video seç"; fileMode: FileDialog.OpenFiles; nameFilters: ["Videolar (*.mp4 *.mkv *.webm *.mov *.avi *.m4v *.ts *.mts *.flv *.wmv *.mpg *.mpeg *.3gp *.gif)", "Bütün dosyalar (*)"]; onAccepted: kok.ekle(Array.from(selectedFiles).map(Depo.yola)) }

    Item {
        id: alan
        anchors.fill: parent; focus: true
        Keys.onPressed: e => {
            const ct = e.modifiers & Qt.ControlModifier, sh = e.modifiers & Qt.ShiftModifier; e.accepted = true
            if (e.key === Qt.Key_Escape) { if (sor.visible) sor.visible = false; else if (tuslar.visible) tuslar.visible = false; else if (hizK.acik || sesK.acik) { hizK.acik = false; sesK.acik = false } else if (kok.onizleme) kok.onizleme = null; else if (kok.kirpiyor) kok.kirpiyor = false; return }
            if (ct && e.key === Qt.Key_O) return sec.open()
            if (e.key === Qt.Key_F1 || e.key === Qt.Key_Question) { tuslar.visible = !tuslar.visible; return }
            if (ct && e.key === Qt.Key_Q) return kok.close()
            if (ct && e.key === Qt.Key_S) return kok.kaydet()
            if (!kok.acik || sor.visible || kok.onizleme) { e.accepted = false; return }
            if (kok.kirpiyor) { if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter) kirpBar.uygula(); return }
            if (ct && e.key === Qt.Key_Z) return sh ? kok.yinele() : kok.geriAl()
            if (ct && e.key === Qt.Key_Y) return kok.yinele()
            if (ct && e.key === Qt.Key_C && kok.is?.sonuc) return kok.eylem("kopyala", kok.is.sonuc.yol)
            if (ct) { e.accepted = false; return }
            // Türkçe klavyede ı ve i ayrı tuş; ikisi de aynı işi görür
            switch (e.text === "ı" || e.text === "İ" ? Qt.Key_I : e.key) {
            case Qt.Key_Space: case Qt.Key_K: kok.oynat(); break
            case Qt.Key_Left: case Qt.Key_Right: { if (kok.oynuyor) kok.oynat(); const t = kok.konum + (e.key === Qt.Key_Left ? -1 : 1) * (sh ? 1 : kok.kare); kok.git(cizgi.kareye(t)); cizgi.goster(kok.konum); break }
            case Qt.Key_Home: kok.git(kok.p.parcalar[0][0]); cizgi.goster(kok.konum); break
            case Qt.Key_End: kok.git(kok.p.parcalar[kok.p.parcalar.length - 1][1] - kok.kare); cizgi.goster(kok.konum); break
            case Qt.Key_S: kok.bol(); break
            case Qt.Key_Delete: case Qt.Key_Backspace: kok.parcaSil(); break
            case Qt.Key_I: kok.ucKoy(0); break
            case Qt.Key_O: kok.ucKoy(1); break
            case Qt.Key_C: kirpBar.basla(); break
            case Qt.Key_R: kok.degistir({ don: (kok.p.don + (sh ? 270 : 90)) % 360 }); break
            case Qt.Key_H: kok.degistir({ ayna: !kok.p.ayna }); break
            case Qt.Key_M: kok.degistir({ ses: kok.p.ses === 0 ? 1 : 0 }); break
            case Qt.Key_Plus: case Qt.Key_Equal: cizgi.yakinlas(.7, cizgi.xe(kok.konum)); break
            case Qt.Key_Minus: cizgi.yakinlas(1.4, cizgi.xe(kok.konum)); break
            default: e.accepted = false
            }
        }
        DropArea { id: birak; anchors.fill: parent; onEntered: d => { d.accepted = d.hasUrls } onDropped: d => kok.ekle(d.urls.map(Depo.yola)) }

        Bos { anchors.fill: parent; visible: !kok.k && !kok.topluMu; sonlar: kok.sonlar; uzerinde: birak.containsDrag; onSec: sec.open(); onAc: y => kok.ac(y); onUnut: y => { Depo.cagir({ k: "unut", yol: y }); kok.sonlar = Depo.cagir({ k: "sonlar" }) } }
        Rectangle { visible: !kok.k && !kok.topluMu && kok.acilisHatasi !== ""; anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: 26 } width: Math.min(parent.width - 60, ah.implicitWidth + 36); height: 44; radius: 9; color: "#3a1b16"; Yazi { id: ah; anchors.centerIn: parent; width: Math.min(implicitWidth, parent.width - 24); text: kok.acilisHatasi; font.pixelSize: 15 } }

        Item {
            id: sol
            visible: kok.acik; anchors { left: parent.left; top: parent.top; bottom: parent.bottom; right: sag.left }
            Sahne {
                id: sahne
                anchors { left: parent.left; right: parent.right; top: parent.top; bottom: bar.top; margins: 16; bottomMargin: 10 }
                k: kok.k; p: kok.p; kirpiyor: kok.kirpiyor; onTiklandi: { alan.forceActiveFocus(); kok.oynat() }
            }
            Item {
                id: bar
                anchors { left: parent.left; right: parent.right; bottom: cizgi.top; leftMargin: 16; rightMargin: 16; bottomMargin: 14 } height: 40
                Row {
                    visible: !kok.kirpiyor; spacing: 4; anchors.verticalCenter: parent.verticalCenter
                    Dugme { simge: kok.oynuyor ? "media-playback-pause" : "media-playback-start"; ad: kok.oynuyor ? "Duraklat" : "Oynat"; tus: "Boşluk"; ustte: true; onTiklandi: kok.oynat() }
                    Yazi { anchors.verticalCenter: parent.verticalCenter; leftPadding: 6; rightPadding: 14; text: Depo.sure(kok.konum, true); font { pixelSize: 16; weight: Font.DemiBold; features: { "tnum": 1 } } }
                    Dugme { simge: "edit-cut"; yazi: "Böl"; ad: "Çubuğun olduğu yerden böl"; tus: "S"; ustte: true; onTiklandi: kok.bol() }
                    Dugme { simge: "edit-delete"; yazi: "Parçayı çıkar"; ad: "Seçili parçayı çıkar"; tus: "Del"; ustte: true; enabled: (kok.p?.parcalar?.length ?? 0) > 1; onTiklandi: kok.parcaSil() }
                }
                Row {
                    visible: !kok.kirpiyor; spacing: 2; anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                    Dugme { simge: "transform-crop"; ad: "Kırp"; tus: "C"; ustte: true; secili: !!kok.p?.kirp; onTiklandi: kirpBar.basla() }
                    Dugme { simge: "object-rotate-right"; ad: "Döndür"; tus: "R"; ustte: true; secili: (kok.p?.don ?? 0) !== 0; onTiklandi: kok.degistir({ don: (kok.p.don + 90) % 360 }) }
                    Dugme { simge: "object-flip-horizontal"; ad: "Aynala"; tus: "H"; ustte: true; secili: kok.p?.ayna ?? false; onTiklandi: kok.degistir({ ayna: !kok.p.ayna }) }
                    Dugme { id: hizD; simge: "speedometer"; ad: "Hız"; yazi: (kok.p?.hiz ?? 1) !== 1 ? Depo.ondalik(kok.p.hiz, kok.p.hiz % 1 ? 2 : 0) + "×" : ""; ustte: true; onTiklandi: hizK.ac(hizD) }
                    Dugme { id: sesD; simge: (kok.p?.ses ?? 1) === 0 ? "audio-volume-muted" : "audio-volume-high"; ad: "Ses"; yazi: (kok.p?.ses ?? 1) !== 1 ? "%" + Math.round(kok.p.ses * 100) : ""; ustte: true; enabled: !!kok.k?.ses; onTiklandi: sesK.ac(sesD) }
                    Item { width: 10; height: 1 }
                    Dugme { simge: "edit-undo"; ad: "Geri al"; tus: "Ctrl+Z"; ustte: true; enabled: kok.geri.length > 0; onTiklandi: kok.geriAl() }
                    Dugme { simge: "edit-redo"; ad: "Yinele"; tus: "Ctrl+Shift+Z"; ustte: true; enabled: kok.ileri.length > 0; onTiklandi: kok.yinele() }
                    Dugme { simge: "input-keyboard"; ad: "Kısayollar"; tus: "F1"; ustte: true; onTiklandi: tuslar.visible = true }
                }
                Item {
                    id: kirpBar
                    visible: kok.kirpiyor; anchors.fill: parent
                    function basla() { if (kok.oynuyor) kok.oynat(); sahne.oran = 0; sahne.kutu = kok.p.kirp ?? [0, 0, kok.k.en, kok.k.boy]; kok.kirpiyor = true }
                    function uygula() { const q = sahne.kutu.map(Math.round), t = q[2] >= kok.k.en - 1 && q[3] >= kok.k.boy - 1; kok.degistir({ kirp: t ? null : q }); kok.kirpiyor = false }
                    Secenek { anchors.verticalCenter: parent.verticalCenter; liste: [[0, "Serbest"], [16 / 9, "16:9"], [9 / 16, "9:16"], [1, "1:1"], [4 / 5, "4:5"]]; width: 380; deger: sahne.oran; onSecildi: d => sahne.sigdir(d) }
                    Yazi { x: 396; anchors.verticalCenter: parent.verticalCenter; visible: parent.width > 760; text: Math.round(sahne.kutu[2]) + " × " + Math.round(sahne.kutu[3]); color: Tema.soluk; font.pixelSize: 14 }
                    Row { spacing: 6; anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                        Dugme { yazi: "Tamamını al"; onTiklandi: { sahne.oran = 0; sahne.kutu = [0, 0, kok.k.en, kok.k.boy] } }
                        Dugme { yazi: "Vazgeç"; onTiklandi: kok.kirpiyor = false }
                        Dugme { yazi: "Kırp"; asil: true; onTiklandi: kirpBar.uygula() } }
                }
            }
            Cizgi {
                id: cizgi
                anchors { left: parent.left; right: parent.right; bottom: parent.bottom; leftMargin: 16; rightMargin: 16; bottomMargin: 14 }
                k: kok.k; p: kok.p; konum: kok.konum; secili: kok.secili; enabled: !kok.kirpiyor; opacity: enabled ? 1 : .4
                onGit: t => { alan.forceActiveFocus(); kok.git(t); const n = kok.parcada(t); if (n >= 0) kok.calan = n }
                onSec: n => kok.secili = n
                onSuruklemeBasladi: { if (kok.oynuyor) kok.oynat(); kok.kaydetGeri() }
                onParcaDegisti: (n, y) => { const l = kok.p.parcalar.slice(); l[n] = y; kok.kur({ parcalar: l }) }
                onSuruklemeBitti: if (kok.geri[kok.geri.length - 1] === JSON.stringify(kok.p)) kok.geri = kok.geri.slice(0, -1)
            }
        }
        Toplu {
            anchors { left: parent.left; top: parent.top; bottom: parent.bottom; right: sag.left } visible: kok.topluMu; l: kok.toplu
            onEkle: sec.open(); onEylem: (a, y) => kok.eylem(a, y); onCikar: n => { const l = kok.toplu.slice(); l.splice(n, 1); kok.toplu = l; if (!l.length && kok.k) alan.forceActiveFocus() }
        }
        Rectangle {
            id: sag
            visible: kok.acik || kok.topluMu; anchors { right: parent.right; top: parent.top; bottom: parent.bottom } width: visible ? 332 : 0; color: Tema.kutu
            Cikis {
                anchors { fill: parent; margins: 18 }
                c: kok.c; t: kok.tahmin; toplu: kok.topluMu ? kok.toplu.filter(x => x.kaynak && x.durum !== "bitti").length : 0
                is: kok.topluMu ? (kok.calisiyor ? { durum: "suruyor", mesaj: kok.toplu.filter(x => x.durum === "bitti").length + " / " + kok.toplu.length + " bitti", oran: kok.toplu.reduce((a, x) => a + (x.durum === "suruyor" ? x.oran ?? 0 : x.durum === "sirada" ? 0 : 1), 0) / kok.toplu.length, kalan: -1 } : null) : kok.is
                bosToplu: kok.topluMu && !kok.toplu.some(x => x.kaynak && x.durum !== "bitti")
                onizliyor: kok.hazirlik >= 0; onizOran: Math.max(0, kok.hazirlik)
                onDegis: y => kok.ayarla(y); onKaydet: kok.kaydet(); onDurdur: kok.durdur(); onYeniden: { kok.is = null; alan.forceActiveFocus() }
                onOnizle: { if (kok.tahmin?.secim) { kok.onizleme = kok.tahmin.secim; return } kok.hazirlik = 0; Depo.cagir({ k: "onizle", yol: kok.k.yol, proje: kok.p, cikti: kok.c }) }
                onEylem: a => kok.eylem(a, kok.is.sonuc.yol)
            }
        }
        Karsi { id: karsi; anchors.fill: parent; z: 30; secim: kok.onizleme; onKapat: { kok.onizleme = null; alan.forceActiveFocus() } }
        Acilir {
            id: hizK; en: 340
            Yazi { text: "Hız"; font { pixelSize: 15; weight: Font.DemiBold } }
            Secenek { width: parent.width; liste: [[.25, "¼"], [.5, "½"], [.75, "¾"], [1, "1×"]]; deger: kok.p?.hiz; onSecildi: d => kok.degistir({ hiz: d }) }
            Secenek { width: parent.width; liste: [[1.25, "1,25"], [1.5, "1,5"], [2, "2×"], [4, "4×"]]; deger: kok.p?.hiz; onSecildi: d => kok.degistir({ hiz: d }) }
            Yazi { width: parent.width; text: "Sesin tonu korunur."; color: Tema.soluk; font.pixelSize: 13 }
        }
        Acilir {
            id: sesK; en: 300
            property real ilk: -1
            Yazi { text: kok.p?.ses === 0 ? "Ses kapalı" : "Ses  %" + Math.round((kok.p?.ses ?? 1) * 100); font { pixelSize: 15; weight: Font.DemiBold } }
            Kaydirac { width: parent.width; ad: "Ses düzeyi"; deger: (kok.p?.ses ?? 1) / 2; isaret: .5
                onDegisti: d => { if (sesK.ilk < 0) { kok.kaydetGeri(); sesK.ilk = 1 } kok.kur({ ses: Math.round(d * 40) / 20 }) } onBitti: sesK.ilk = -1; onBasa: kok.degistir({ ses: 1 }) }
            Yazi { visible: (kok.p?.ses ?? 1) > 1; width: parent.width; text: "Yükseltme kaydedilen videoda duyulur, burada değil."; color: Tema.soluk; font.pixelSize: 13; wrapMode: Text.Wrap; elide: Text.ElideNone }
        }
        // Kısayollar
        Rectangle {
            id: tuslar
            visible: false; anchors.fill: parent; z: 50; color: "#d90e1015"
            MouseArea { anchors.fill: parent; onClicked: tuslar.visible = false }
            Rectangle {
                anchors.centerIn: parent; width: 520; height: tk.implicitHeight + 48; radius: 14; color: Tema.ust
                Column {
                    id: tk; x: 24; y: 24; width: parent.width - 48; spacing: 9
                    Yazi { text: "Kısayollar"; font { pixelSize: 19; weight: Font.Bold } bottomPadding: 6 }
                    Repeater {
                        model: [["Boşluk", "Oynat, duraklat"], ["← →", "Bir kare geri, ileri"], ["Shift + ← →", "Bir saniye geri, ileri"], ["I  /  O", "Başı buraya, sonu buraya getir"], ["S", "Böl"], ["Del", "Seçili parçayı çıkar"], ["C", "Kırp"], ["R  /  H", "Döndür, aynala"], ["M", "Sesi kapat, aç"], ["+  /  −", "Zaman çizgisini yakınlaştır, uzaklaştır"], ["Ctrl + Z", "Geri al"], ["Ctrl + S", "Kaydet"], ["Ctrl + C", "Kaydedilen videoyu kopyala"], ["Ctrl + O", "Başka video aç"]]
                        Row { required property var modelData; Yazi { width: 150; text: parent.modelData[0]; font { pixelSize: 15; weight: Font.DemiBold } } Yazi { text: parent.modelData[1]; color: Tema.soluk; font.pixelSize: 15 } }
                    }
                }
            }
        }
        // Kayıt sürerken kapatma
        Rectangle {
            id: sor
            visible: false; anchors.fill: parent; z: 60; color: "#d90e1015"
            MouseArea { anchors.fill: parent }
            Rectangle {
                anchors.centerIn: parent; width: 420; height: sk.implicitHeight + 48; radius: 14; color: Tema.ust
                Column {
                    id: sk; x: 24; y: 24; width: parent.width - 48; spacing: 8
                    Yazi { text: "Kayıt sürüyor"; font { pixelSize: 19; weight: Font.Bold } }
                    Yazi { width: parent.width; text: "Şimdi kapatırsan yarım kalan video silinir."; color: Tema.soluk; font.pixelSize: 15; wrapMode: Text.Wrap; elide: Text.ElideNone; bottomPadding: 10 }
                    Row { anchors.right: parent.right; spacing: 8; Dugme { yazi: "Durdur ve kapat"; onTiklandi: { kok.kapanabilir = true; kok.close() } } Dugme { yazi: "Devam et"; asil: true; onTiklandi: { sor.visible = false; alan.forceActiveFocus() } } }
                }
            }
        }
        Rectangle {
            z: 70; visible: opacity > 0; opacity: bildSure.running ? 1 : 0; anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 236 } width: bild.implicitWidth + 36; height: 42; radius: 9; color: "#ffffff"
            Behavior on opacity { enabled: !Tema.duragan; NumberAnimation { duration: 120 } }
            Yazi { id: bild; anchors.centerIn: parent; color: "#0f1216"; font { pixelSize: 15; weight: Font.DemiBold } }
            Timer { id: bildSure; interval: 2600 }
        }
    }
}
