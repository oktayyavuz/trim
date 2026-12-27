import QtQuick
import org.kde.kirigami as Kirigami

/* Birden çok video: hepsi aynı ayarla, sırayla küçültülür. */
Item {
    id: t
    property var l: []          // [{ yol, kaynak, hata, id, durum, oran, mesaj, sonuc }]
    signal cikar(int n)
    signal ekle
    signal eylem(string ad, string yol)
    Yazi { id: bas; x: 24; y: 22; text: t.l.length + " video"; font { pixelSize: 23; weight: Font.Bold } }
    Dugme { anchors { right: parent.right; rightMargin: 24; verticalCenter: bas.verticalCenter } yazi: "Video ekle"; simge: "list-add"; onTiklandi: t.ekle() }
    ListView {
        id: lv
        anchors { fill: parent; topMargin: 70; leftMargin: 24; rightMargin: 24; bottomMargin: 16 } clip: true; spacing: 6; boundsBehavior: Flickable.StopAtBounds
        model: t.l.length
        delegate: Rectangle {
            id: r
            required property int index
            readonly property var v: t.l[index] ?? ({})
            width: lv.width; height: 68; radius: 10; color: Tema.kutu; clip: true
            Rectangle { visible: r.v.durum === "suruyor"; anchors.bottom: parent.bottom; height: 4; width: parent.width * (r.v.oran ?? 0); color: Tema.vurgu }
            Column {
                anchors { left: parent.left; leftMargin: 16; right: sag.left; rightMargin: 12; verticalCenter: parent.verticalCenter } spacing: 3
                Yazi { width: parent.width; text: (r.v.yol ?? "").split("/").pop(); elide: Text.ElideMiddle; font { pixelSize: 15; weight: Font.DemiBold } }
                Yazi { width: parent.width; font.pixelSize: 14; color: r.v.hata ? Tema.hata : Tema.soluk
                    text: r.v.hata ? r.v.hata : r.v.durum === "bitti" && r.v.sonuc.kayipsiz ? "Zaten " + Depo.boyut(r.v.sonuc.bayt) + ", bozulmadan kaydedildi" : r.v.durum === "bitti" ? Depo.boyut(r.v.kaynak.boyut) + " → " + Depo.boyut(r.v.sonuc.bayt) : r.v.durum === "suruyor" ? (r.v.mesaj ?? "") + "  %" + Math.round((r.v.oran ?? 0) * 100) : r.v.durum === "sirada" ? "Sırada" : r.v.durum === "iptal" ? "Durduruldu" : r.v.kaynak ? Depo.sure(r.v.kaynak.sure) + "  ·  " + Depo.boyut(r.v.kaynak.boyut) : "" }
            }
            Row {
                id: sag
                anchors { right: parent.right; rightMargin: 10; verticalCenter: parent.verticalCenter } spacing: 6
                Dugme { visible: r.v.durum === "bitti"; yazi: "Kopyala"; onTiklandi: t.eylem("kopyala", r.v.sonuc.yol) }
                Dugme { visible: r.v.durum === "bitti"; simge: "folder-open"; ad: "Klasörde aç"; ustte: true; onTiklandi: t.eylem("goster", r.v.sonuc.yol) }
                Dugme { visible: r.v.durum !== "suruyor" && r.v.durum !== "sirada"; simge: "window-close"; ad: "Listeden çıkar"; ustte: true; onTiklandi: t.cikar(r.index) }
            }
        }
    }
}
