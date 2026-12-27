. "$TESTLER/ortak.sh"
ac "$V"; fare 389 865 sol; sleep .3; tus i; fare 830 865 sol; sleep .3; tus o; sleep .3
tus ctrl+s; Y="$G/v/oyun klibi (10 MB).mp4"; bekle "$Y"; sleep .6; cek bitti
esit "kaydedilen süre" "9.0" "$(ffprobe -v error -show_entries format=duration -of csv=p=0 "$Y" | cut -c1-3)"; esit "sınır aşılmaz" evet "$([ "$(stat -c %s "$Y")" -le 10485760 ] && echo evet)"
tus ctrl+c; sleep .6; esit "dosya panoda" "file://$(echo "$Y" | sed 's/ /%20/g; s/(/%28/; s/)/%29/')" "$("$DENE" oku text/uri-list | tr -d '\r\n')"
kapa; ac "$V"; tus ctrl+s; sleep .8; fare 1460 81 sol; sleep .5; cek sor; esit "kayıt sürerken sormadan kapanmaz" acik "$(kill -0 $P 2>/dev/null && echo acik)"
fare 855 545 sol; sleep .2; cek sor2; kapa; sleep .3
ac "$V" "$G/v/telefon.mp4" "$G/v/bozuk.mp4"; cek toplu; fare 1290 900 sol; bekle "$G/v/telefon (10 MB).mp4"; bekle "$G/v/oyun klibi (10 MB) (2).mp4"; sleep .8; cek toplu-bitti
kapa; ac "$V"; esit "yarım dosya kalmaz" "" "$(ls -A "$G/v" | grep '^\.')"; temiz_mi
