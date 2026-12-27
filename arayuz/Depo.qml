pragma Singleton
import QtQuick
import trim

QtObject {
    function cagir(i) { return JSON.parse(Arka.cagir(JSON.stringify(i))) }
    function adres(y) { return y ? "file://" + y.split("/").map(encodeURIComponent).join("/") : "" }
    function yola(u) { return decodeURIComponent(u.toString().replace(/^file:\/\//, "")) }
    function ondalik(s, n) { return s.toLocaleString(Qt.locale("tr"), "f", n) }
    function boyut(b) { return b < 1024 ? b + " B" : b < 1048576 ? Math.round(b / 1024) + " KB" : b < 1073741824 ? ondalik(b / 1048576, b < 104857600 && Math.round(b / 104857.6) % 10 ? 1 : 0) + " MB" : ondalik(b / 1073741824, 1) + " GB" }
    /// 1:02:03,45
    function sure(t, ince) {
        const n = ince ? Math.round(Math.max(0, t) * 100) / 100 : Math.round(Math.max(0, t)), s = Math.floor(n), i2 = x => String(x).padStart(2, "0")
        const g = (s >= 3600 ? Math.floor(s / 3600) + ":" + i2(Math.floor(s / 60) % 60) : Math.floor(s / 60)) + ":" + i2(s % 60)
        return ince ? g + "," + i2(Math.round((n - s) * 100)) : g
    }
    function kalan(s) { return s < 0 ? "" : s < 60 ? "yaklaşık " + Math.max(1, Math.round(s)) + " sn" : "yaklaşık " + Math.round(s / 60) + " dk" }
}
