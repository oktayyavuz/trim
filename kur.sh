#!/usr/bin/env bash
# Trim'i yalnız bu kullanıcıya kurar. Yönetici yetkisi istemez.
#   ./kur.sh                kur
set -euo pipefail
cd "$(dirname "$(realpath "$0")")"
KIMLIK=io.github.oktayyavuz.trim
VERI="${XDG_DATA_HOME:-$HOME/.local/share}"; KOMUT="$HOME/.local/bin"
for a in "$@"; do
  case "$a" in
    -h|--yardim|--help) sed -n '2,3p' "$0" | cut -c3-; exit 0 ;;
    *) echo "Bilinmeyen seçenek: $a" >&2; exit 2 ;;
  esac
done
eksik=()
[ -x hazir/trim ] || command -v cargo >/dev/null || eksik+=("cargo (Rust)")
command -v ffmpeg >/dev/null || eksik+=("ffmpeg")
command -v ffmpeg >/dev/null && { ffmpeg -hide_banner -filters 2>/dev/null | grep " libvmaf " >/dev/null || eksik+=("libvmaf destekli ffmpeg"); }
QML="$(qtpaths6 --query QT_INSTALL_QML 2>/dev/null || echo /usr/lib/qt6/qml)"
for m in org/kde/kirigami QtQuick/Dialogs QtMultimedia; do [ -d "$QML/$m" ] || eksik+=("$m"); done
if [ ${#eksik[@]} -gt 0 ]; then echo "Kurulamadı, şunlar eksik:" >&2; printf '  - %s\n' "${eksik[@]}" >&2; exit 1; fi

if [ -x hazir/trim ]; then IKILI=hazir/trim; else
  # Derleme proje klasörünün dışında yapılır.
  D="${TRIM_DERLEME:-}"
  if [ -z "$D" ]; then mkdir -p "${XDG_CACHE_HOME:-$HOME/.cache}"; D="$(mktemp -d "${XDG_CACHE_HOME:-$HOME/.cache}/trim-derleme.XXXXXX")"; trap 'rm -rf "$D"' EXIT; fi
  echo "Derleniyor, bir iki dakika sürebilir..."
  CARGO_TARGET_DIR="$D" cargo build --release --locked --quiet
  IKILI="$D/release/trim"
fi
mkdir -p "$KOMUT" "$VERI/applications" "$VERI/icons/hicolor/512x512/apps" "$VERI/kio/servicemenus"
install -m755 "$IKILI" "$KOMUT/trim"
install -m644 simge/trim.png "$VERI/icons/hicolor/512x512/apps/trim-video.png"
TURLER="video/mp4 video/x-matroska video/webm video/quicktime video/x-msvideo video/mp2t video/x-flv video/x-ms-wmv video/mpeg video/3gpp"
cat > "$VERI/applications/$KIMLIK.desktop" <<D
[Desktop Entry]
Type=Application
Name=Trim
GenericName=Video kesici
Comment=Videoyu kes, kırp, istediğin boyuta sığdır
Exec=$KOMUT/trim %F
Icon=trim-video
Terminal=false
Categories=AudioVideo;Video;AudioVideoEditing;Qt;KDE;
Keywords=video;kes;kırp;küçült;sıkıştır;discord;gif;trim;cut;compress;
MimeType=${TURLER// /;};
D
# Dolphin'de videoya sağ tıklayınca
cat > "$VERI/kio/servicemenus/$KIMLIK.desktop" <<D
[Desktop Entry]
Type=Service
MimeType=${TURLER// /;};
Actions=ac
X-KDE-Priority=TopLevel

[Desktop Action ac]
Name=Trim ile kes ya da küçült
Icon=trim-video
Exec=$KOMUT/trim %F
D
chmod +x "$VERI/kio/servicemenus/$KIMLIK.desktop"
kbuildsycoca6 >/dev/null 2>&1 || true
dbus-send --session --type=signal /KIconLoader org.kde.KIconLoader.iconChanged int32:0 2>/dev/null || true
echo "Trim kuruldu. Menüde Trim olarak duruyor; Dolphin'de bir videoya sağ tıklayarak da açabilirsin."
