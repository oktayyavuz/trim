. "$TESTLER/ortak.sh"
"$TRIM" "$G/v/bozuk.mp4" >>"$C/trim.log" 2>&1 & P=$!; sleep 1.4; cek bozuk; kapa
ac "$V"; cek ilk
fare 389 865 sol; sleep .3; tus s; fare 781 865 sol; sleep .3; tus s
esit "iki kez bölünce üç parça" "[[0,5],[5,13],[13,20]]" "$(parca)"
fare 600 865 sol; sleep .3; tus sil; esit "ortadaki parça çıkar" "[[0,5],[13,20]]" "$(parca)"; cek bolundu
tus ctrl+z; esit "geri al" "[[0,5],[5,13],[13,20]]" "$(parca)"; tus ctrl+shift+z; esit "yinele" "[[0,5],[13,20]]" "$(parca)"
fare 146 850 bas 200 850 242 850 birak; esit "tutamakla baştan kısalır" "[[2,5],[13,20]]" "$(parca)"
fare 1075 865 sol; sleep .3; tus o; esit "O sonu buraya getirir" "[[2,5],[13,19]]" "$(parca)"
fare 340 865 sol; sleep .3; tus bosluk; sleep 2.4; cek atladi; tus bosluk
tus c; sleep .5; fare 153 147 bas 300 200 400 285 birak; sleep .3; cek kirp; tus enter; sleep .3; tus r h m
esit "kırp, döndür, aynala, sustur" "evet 90 true 0" "$([ "$(oku '.proje.kirp[0]|round')" -gt 100 ] && echo evet) $(jq -r '.[0].proje | "\(.don) \(.ayna) \(.ses)"' "$K")"; cek donmus
kapa; ac "$V"; esit "kapatınca kurgu kaybolmaz" "[[2,5],[13,19]]" "$(parca)"
fare 1290 830 sol; for i in $(seq 40); do sleep .3; done; cek onizleme; tus esc; fare 1115 755 sol; sleep .4; cek tuslar; kapa; temiz_mi
