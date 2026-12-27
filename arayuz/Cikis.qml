import QtQuick
import QtQuick.Dialogs
import org.kde.kirigami as Kirigami

/* Sağ panel: nereye gönderilecek, ne kadar yer kaplayacak, kaydet. */
Item {
    id: p
    property var c: ({})
    property var t: null                  // tahmin
    property var is: null                 // süren ya da biten iş
    property int toplu: 0                 // toplu küçültmede video sayısı
    property bool bosToplu: false        // toplu listede yapılacak iş kalmadı
    property bool ayrinti: false
    property bool onizliyor: false
    property real onizOran: 0
    signal degis(var yeni)
    signal kaydet
    signal onizle
    signal durdur
    signal yeniden
    signal eylem(string ad)
    readonly property bool suruyor: is?.durum === "suruyor" || is?.durum === "sirada"
    readonly property real mb: (c.bayt ?? 0) / 1048576
    readonly property var hazir: [["Discord", 10], ["WhatsApp", 16], ["E-posta", 18]]
    readonly property bool ozel: c.tur === "boyut" && (c.ozel || !hazir.some(h => h[1] === Math.round(mb)))
    function ayarla(o) { degis(Object.assign({}, c, o)) }

    component Satir: Rectangle {
        id: r
        property string ad
        property string deger
        property string acik
        property bool bu: false
        signal tik
        width: parent.width; height: 48; radius: 9; color: bu ? Tema.ust : f.containsMouse ? "#1c2028" : "transparent"; border { width: bu ? 2 : 0; color: Tema.vurgu }
        Accessible.role: Accessible.RadioButton; Accessible.name: ad + " " + deger; Accessible.checked: bu; Accessible.onPressAction: tik()
        Column { anchors { left: parent.left; leftMargin: 14; verticalCenter: parent.verticalCenter } spacing: 1
            Yazi { text: r.ad; font { pixelSize: 15; weight: Font.DemiBold } }
            Yazi { visible: r.acik !== ""; text: r.acik; color: Tema.soluk; font.pixelSize: 13 } }
        Yazi { anchors { right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter } text: r.deger; color: r.bu ? Tema.yazi : Tema.soluk; font { pixelSize: 15; weight: Font.DemiBold } }
        MouseArea { id: f; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: r.tik() }
    }
    component Baslik: Yazi { color: Tema.soluk; font { pixelSize: 13; weight: Font.DemiBold } topPadding: 8; bottomPadding: 2 }

    Flickable {
        id: kay
        anchors { left: parent.left; right: parent.right; top: parent.top; bottom: alt.top; bottomMargin: 12 } contentHeight: ic.implicitHeight; clip: true; boundsBehavior: Flickable.StopAtBounds
        enabled: !p.suruyor; opacity: enabled ? 1 : .45
        Column {
            id: ic
            width: parent.width; spacing: 4
            Baslik { text: "Boyuta sığdır"; topPadding: 0 }
            Repeater { model: p.hazir; Satir { required property var modelData; ad: modelData[0]; deger: modelData[1] + " MB"; bu: p.c.tur === "boyut" && !p.ozel && Math.round(p.mb) === modelData[1]; onTik: p.ayarla({ tur: "boyut", bayt: modelData[1] * 1048576, ozel: false }) } }
            Satir {
                id: oz
                ad: "Başka bir sınır"; bu: p.ozel; onTik: { p.ayarla({ tur: "boyut", ozel: true, bayt: p.c.bayt || 10485760 }); gir.forceActiveFocus(); gir.selectAll() }
                Rectangle {
                    anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter } width: 92; height: 32; radius: 6; color: "#0e1015"; border { width: gir.activeFocus ? 2 : 1; color: gir.activeFocus ? Tema.vurgu : Tema.cizgi }
                    TextInput {
                        id: gir
                        anchors { left: parent.left; right: mby.left; verticalCenter: parent.verticalCenter; margins: 8 } color: Tema.yazi; font { family: "Onest"; pixelSize: 15; weight: Font.DemiBold } horizontalAlignment: Text.AlignRight; selectByMouse: true; selectionColor: Tema.vurgu; maximumLength: 5
                        validator: RegularExpressionValidator { regularExpression: /[0-9]{0,4}([.,][0-9])?/ }
                        Accessible.name: "Sınır, megabayt"
                        onTextEdited: { const v = parseFloat(text.replace(",", ".")); if (v > 0) p.ayarla({ tur: "boyut", ozel: true, bayt: Math.round(v * 1048576) }) }
                        onActiveFocusChanged: if (activeFocus && !p.ozel) p.ayarla({ tur: "boyut", ozel: true, bayt: p.c.bayt || 10485760 })
                        Binding on text { when: !gir.activeFocus; value: p.mb > 0 ? String(Math.round(p.mb * 10) / 10).replace(".", ",") : "10" }
                        Keys.onReturnPressed: p.kaydet(); Keys.onEscapePressed: focus = false
                    }
                    Yazi { id: mby; anchors { right: parent.right; rightMargin: 9; verticalCenter: parent.verticalCenter } text: "MB"; color: Tema.soluk; font.pixelSize: 14 }
                }
            }
            Baslik { text: "Sınır olmadan" }
            Satir { visible: !p.toplu && !p.bosToplu; ad: "Kayıpsız kes"; acik: "Kalite hiç bozulmaz, birkaç saniye sürer"; bu: p.c.tur === "kayipsiz"; height: 56; onTik: p.ayarla({ tur: "kayipsiz" }) }
            Satir { ad: "Yüksek kalite"; acik: p.toplu ? "Kaynağa çok yakın" : "Kırpma ve hız gibi değişiklikler için"; bu: p.c.tur === "kalite"; height: 56; onTik: p.ayarla({ tur: "kalite" }) }
            Satir { visible: !p.toplu && !p.bosToplu; ad: "GIF"; acik: "Sessiz, kendiliğinden oynar"; bu: p.c.tur === "gif"; height: 56; onTik: p.ayarla({ tur: "gif", bayt: 0 }) }
            Rectangle {
                width: parent.width; height: 40; color: "transparent"; Accessible.role: Accessible.Button; Accessible.name: "Diğer ayarlar"; Accessible.onPressAction: p.ayrinti = !p.ayrinti
                Yazi { anchors { left: parent.left; verticalCenter: parent.verticalCenter } text: "Diğer ayarlar"; color: af.containsMouse ? Tema.yazi : Tema.soluk; font { pixelSize: 14; weight: Font.DemiBold } }
                Kirigami.Icon { anchors { right: parent.right; verticalCenter: parent.verticalCenter } width: 18; height: 18; source: p.ayrinti ? "arrow-up" : "arrow-down"; isMask: true; color: Tema.soluk }
                MouseArea { id: af; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { p.ayrinti = !p.ayrinti; if (p.ayrinti) asagi.restart() } }
                Timer { id: asagi; interval: 30; onTriggered: kay.contentY = Math.max(0, kay.contentHeight - kay.height) }
            }
            Column {
                visible: p.ayrinti; width: parent.width; spacing: 6
                Baslik { visible: p.c.tur !== "gif" && p.c.tur !== "kayipsiz"; text: "Biçim"; topPadding: 0 }
                Secenek { visible: p.c.tur !== "gif" && p.c.tur !== "kayipsiz"; width: parent.width; liste: [["h264", "Her yerde açılır"], ["av1", "Daha net"]]; deger: p.c.kod; onSecildi: d => p.ayarla({ kod: d }) }
                Yazi { visible: p.c.kod === "av1" && (p.c.tur === "boyut" || p.c.tur === "kalite"); width: parent.width; text: "AV1 aynı boyutta daha temiz görünür, ama eski telefon ve televizyonlarda açılmayabilir."; color: Tema.soluk; font.pixelSize: 13; wrapMode: Text.Wrap; elide: Text.ElideNone }
                Baslik { visible: p.c.tur !== "kayipsiz"; text: "En büyük görüntü" }
                Secenek { visible: p.c.tur !== "kayipsiz"; width: parent.width; liste: p.c.tur === "gif" ? [[0, "480"], [360, "360"], [240, "240"]] : [[0, "Kendisi"], [1080, "1080"], [720, "720"], [480, "480"]]; deger: p.c.enbuyuk; onSecildi: d => p.ayarla({ enbuyuk: d }) }
                Anahtar { visible: p.c.tur !== "gif"; yazi: "Konum ve cihaz bilgisini sil"; alt: "Telefon videoları çekildiği yeri taşır"; acik: p.c.temizle; onDegisti: a => p.ayarla({ temizle: a }) }
                Baslik { text: "Kaydedilecek klasör" }
                Rectangle {
                    width: parent.width; height: 38; radius: 7; color: kf.containsMouse ? "#2c313c" : Tema.ust; Accessible.role: Accessible.Button; Accessible.name: "Klasör seç"; Accessible.onPressAction: ks.open()
                    Kirigami.Icon { id: ki; anchors { left: parent.left; leftMargin: 10; verticalCenter: parent.verticalCenter } width: 18; height: 18; source: "folder"; isMask: true; color: Tema.soluk }
                    Yazi { anchors { left: ki.right; right: parent.right; margins: 9; verticalCenter: parent.verticalCenter } text: (p.c.klasor || p.t?.klasor || "Videonun yanı").replace(/^\/home\/[^\/]+/, "~"); elide: Text.ElideMiddle; font.pixelSize: 14 }
                    MouseArea { id: kf; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: ks.open() }
                    FolderDialog { id: ks; title: "Nereye kaydedilsin?"; onAccepted: p.ayarla({ klasor: Depo.yola(selectedFolder) }) }
                }
            }
        }
    }
    Column {
        id: alt
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom } spacing: 10
        Rectangle { width: parent.width; height: 1; color: Tema.cizgi }
        // Ne çıkacak
        Column {
            visible: !p.is && !p.toplu && !p.bosToplu; width: parent.width; spacing: 3
            Yazi { visible: !p.t?.hata; width: parent.width; font { pixelSize: 17; weight: Font.DemiBold }
                text: !p.t ? "" : p.c.tur === "boyut" ? (p.t.kayipsiz ? "Sıkıştırmadan sığıyor" : "En çok " + Depo.boyut(p.c.bayt)) : p.c.tur === "kayipsiz" ? "Yaklaşık " + Depo.boyut(p.t.bayt) : p.c.tur === "gif" ? "GIF" : "Yüksek kalite" }
            Yazi { visible: !p.t?.hata; width: parent.width; color: Tema.soluk; font.pixelSize: 14
                text: !p.t ? "" : Depo.sure(p.t.sure, true) + (p.c.tur === "gif" ? "" : "  ·  " + (p.t.secim?.plan ?? p.t).en + " × " + (p.t.secim?.plan ?? p.t).boy + "  ·  " + Math.round((p.t.secim?.plan ?? p.t).kare) + " kare/sn") }
            Yazi { visible: !!p.t?.hata; width: parent.width; text: p.t?.hata ?? ""; color: Tema.hata; font.pixelSize: 14; wrapMode: Text.Wrap; elide: Text.ElideNone }
        }
        Dugme { visible: !p.is && !p.toplu && !p.bosToplu && p.c.tur === "boyut" && !p.t?.hata && !p.t?.kayipsiz; width: parent.width; yazi: p.onizliyor ? "Hazırlanıyor  %" + Math.round(p.onizOran * 100) : "Sonucu önceden gör"; enabled: !p.onizliyor; onTiklandi: p.onizle() }
        Dugme { visible: !p.is && !p.bosToplu; width: parent.width; height: 46; asil: true; enabled: !!p.toplu || !!p.t && !p.t.hata; yazi: p.toplu ? p.toplu + " videoyu küçült" : "Kaydet"; ad: ""; onTiklandi: p.kaydet() }
        // Süren iş
        Column {
            visible: p.suruyor; width: parent.width; spacing: 10
            Yazi { width: parent.width; text: p.is?.mesaj ?? "Sırada"; font { pixelSize: 16; weight: Font.DemiBold } }
            Rectangle { width: parent.width; height: 8; radius: 4; color: Tema.ust; Rectangle { height: 8; radius: 4; color: Tema.vurgu; width: Math.max(8, parent.width * (p.is?.oran ?? 0)); Behavior on width { enabled: !Tema.duragan; NumberAnimation { duration: 120 } } } }
            Yazi { width: parent.width; text: "%" + Math.round((p.is?.oran ?? 0) * 100) + (Depo.kalan(p.is?.kalan ?? -1) ? "  ·  " + Depo.kalan(p.is.kalan) + " kaldı" : ""); color: Tema.soluk; font.pixelSize: 14 }
            Dugme { width: parent.width; yazi: "Durdur"; onTiklandi: p.durdur() }
        }
        Column {
            visible: p.is?.durum === "bitti" && !p.toplu; width: parent.width; spacing: 8
            Yazi { width: parent.width; text: p.is?.sonuc ? Depo.boyut(p.is.sonuc.bayt) + ", kaydedildi" : ""; font { pixelSize: 19; weight: Font.Bold } }
            Yazi { width: parent.width; text: (p.is?.sonuc?.yol ?? "").split("/").pop(); elide: Text.ElideMiddle; color: Tema.soluk; font.pixelSize: 14 }
            Yazi { visible: text !== ""; width: parent.width; text: p.is?.sonuc?.kayipsiz ? "Görüntü yeniden sıkıştırılmadı." : p.is?.sonuc?.not ?? ""; color: Tema.soluk; font.pixelSize: 14; wrapMode: Text.Wrap; elide: Text.ElideNone }
            Dugme { width: parent.width; height: 46; asil: true; yazi: "Kopyala"; onTiklandi: p.eylem("kopyala") }
            Row { width: parent.width; spacing: 8; Dugme { width: (parent.width - 8) / 2; yazi: "Klasörde aç"; onTiklandi: p.eylem("goster") } Dugme { width: (parent.width - 8) / 2; yazi: "Oynat"; onTiklandi: p.eylem("oynat") } }
            Dugme { width: parent.width; yazi: "Düzenlemeye dön"; onTiklandi: p.yeniden() }
        }
        Column {
            visible: p.is?.durum === "hata"; width: parent.width; spacing: 10
            Yazi { width: parent.width; text: "Kaydedilemedi"; font { pixelSize: 17; weight: Font.DemiBold } }
            Yazi { width: parent.width; text: p.is?.mesaj ?? ""; color: Tema.hata; font.pixelSize: 14; wrapMode: Text.Wrap; elide: Text.ElideNone }
            Dugme { width: parent.width; yazi: "Tamam"; onTiklandi: p.yeniden() }
        }
    }
}
