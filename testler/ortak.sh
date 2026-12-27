# Kurgunun doğruluğu, programın kendi kayıt dosyasından okunur. Zaman çizgisi: x = 144 + 49 * saniye
K="$XDG_STATE_HOME/trim/son.json"; V="$G/v/oyun klibi.mp4"; : > "$C/trim.log"
ac() { "$TRIM" "$@" >>"$C/trim.log" 2>&1 & P=$!; sleep 2.2; }
kapa() { kill $P 2>/dev/null; wait $P 2>/dev/null; }
oku() { sleep .9; jq -r ".[0]$1" "$K"; }
parca() { oku ".proje.parcalar | map(map(.*10|round/10)) | tostring" | tr -d ' '; }
bekle() { for i in $(seq 200); do [ -e "$1" ] && return; sleep .2; done; echo "HATA   beklenen dosya çıkmadı: $1"; HATA=1; }
temiz_mi() { esit "arayüzde hata yok" "" "$(grep -E 'TypeError|ReferenceError|Error:|is not (defined|a function|a type)|loop|Unable' "$C/trim.log" | sort | uniq -c | head -8)"; }
