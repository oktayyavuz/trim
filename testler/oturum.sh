#!/usr/bin/env bash
# Trim'ı görünmez, yalıtılmış bir KWin oturumunda çalıştırır ve verilen adımları uygular.
# Senin oturumuna, ayarlarına ve ekranına dokunmaz. Açılan programlar gerçekten başlamaz, yalnız kaydedilir.
# Kullanım: oturum.sh <trim> <dene> <çıktı klasörü> <adımlar.sh>
set -euo pipefail
export TRIM="$(realpath "$1")" DENE="$(realpath "$2")" C="$(realpath -m "$3")" ADIM="$(realpath "$4")"
export TESTLER="$(dirname "$(realpath "$0")")"
mkdir -p "$C"; G="$(mktemp -d -p "$HOME/.cache")"; export G; trap 'sleep .5; rm -rf "$G"' EXIT
mkdir -p "$G"/{calisma,config,data/dbus-1/services,cache,state,bin}; chmod 700 "$G/calisma"
for s in org.freedesktop.portal.Desktop org.freedesktop.impl.portal.desktop.kde; do printf '[D-BUS Service]\nName=%s\nExec=/bin/false\n' $s > "$G/data/dbus-1/services/$s.service"; done
A="${XDG_CONFIG_HOME:-$HOME/.config}"
for f in kdeglobals kxkbrc plasma-org.kde.plasma.desktop-appletsrc; do [ -f "$A/$f" ] && cp "$A/$f" "$G/config/"; done
D="${XDG_DATA_HOME:-$HOME/.local/share}"
for f in applications icons vantage; do [ -e "$D/$f" ] && ln -s "$D/$f" "$G/data/$f"; done
[ -S "$XDG_RUNTIME_DIR/pipewire-0" ] && ln -s "$XDG_RUNTIME_DIR/pipewire-0" "$G/calisma/pipewire-0"
# Başlatma isteklerini yakalar
printf '#!/bin/sh\necho "$@" >> "%s/baslatilan.txt"\n' "$C" > "$G/bin/systemd-run"; chmod +x "$G/bin/systemd-run"; : > "$C/baslatilan.txt"
# Deneme videoları oturumun içinde durur
mkdir -p "$G/v"; FF="ffmpeg -v error -y -nostdin"
$FF -f lavfi -i "testsrc2=s=1920x1080:r=60:d=20,noise=alls=10:allf=t" -f lavfi -i "sine=f=300:r=48000:d=20,volume='if(lt(mod(t,2),1),1,0.15)':eval=frame" -c:v h264_nvenc -preset p1 -b:v 12M -g 120 -c:a aac "$G/v/oyun klibi.mp4" 2>/dev/null || $FF -f lavfi -i "testsrc2=s=1920x1080:r=60:d=20" -f lavfi -i "sine=f=300:r=48000:d=20" -c:v libx264 -preset ultrafast -b:v 12M -g 120 -c:a aac "$G/v/oyun klibi.mp4"
$FF -f lavfi -i "testsrc2=s=720x1280:r=30:d=6" -c:v libx264 -preset ultrafast -b:v 6M "$G/v/telefon.mp4"
echo "video değil" > "$G/v/bozuk.mp4"
cat > "$G/ic.sh" <<'B'
kwin_wayland --virtual --no-lockscreen --width "${EN:-1920}" --height "${BOY:-1080}" --socket wayland-deneme >"$C/kwin.log" 2>&1 & KW=$!
for i in $(seq 100); do [ -S "$XDG_RUNTIME_DIR/wayland-deneme" ] && break; sleep .05; done
export WAYLAND_DISPLAY=wayland-deneme; dbus-update-activation-environment WAYLAND_DISPLAY QT_QPA_PLATFORM
tus() { "$DENE" tus "$@"; }; yaz() { "$DENE" yaz "$1"; }; fare() { "$DENE" fare "$@"; }
cek() { spectacle -b -n -f -o "$C/$1.png" >/dev/null 2>&1; for i in $(seq 60); do [ -s "$C/$1.png" ] && break; sleep .05; done; }
HATA=0; esit() { if [ "$2" = "$3" ]; then echo "tamam  $1"; else echo "HATA   $1: beklenen '$2', bulunan '$3'"; HATA=1; fi; }
trim() { "$TRIM" "$@"; }; son() { tail -n1 "$C/baslatilan.txt"; }
. "$ADIM"
kill $(jobs -p) 2>/dev/null || true; exit $HATA
B
export PATH="$G/bin:$PATH" XDG_RUNTIME_DIR="$G/calisma" XDG_CONFIG_HOME="$G/config" XDG_DATA_HOME="$G/data" XDG_CACHE_HOME="$G/cache" XDG_STATE_HOME="$G/state" \
  XDG_CURRENT_DESKTOP=KDE KDE_FULL_SESSION=true KDE_SESSION_VERSION=6 QT_QPA_PLATFORM=wayland QT_FORCE_STDERR_LOGGING=1 \
  KWIN_SCREENSHOT_NO_PERMISSION_CHECKS=1 QT_NO_XDG_DESKTOP_PORTAL=1
# IZIN=1: KWin izinleri gerçekteki gibi denetler (kurulu trim ile dene).
[ -n "${IZIN:-}" ] || export KWIN_WAYLAND_NO_PERMISSION_CHECKS=1
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET DBUS_SESSION_BUS_ADDRESS
timeout 110 dbus-run-session -- bash "$G/ic.sh"
