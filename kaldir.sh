#!/usr/bin/env bash
# Trim'i kaldırır. Videolarına dokunmaz.
#   ./kaldir.sh             programı kaldır, son kurguları sakla
#   ./kaldir.sh --hepsi     son kurguları da sil
set -euo pipefail
KIMLIK=io.github.oktayyavuz.trim
VERI="${XDG_DATA_HOME:-$HOME/.local/share}"
rm -f "$HOME/.local/bin/trim" "$VERI/applications/$KIMLIK.desktop" "$VERI/kio/servicemenus/$KIMLIK.desktop" "$VERI/icons/hicolor/512x512/apps/trim-video.png"
if [ "${1:-}" = "--hepsi" ]; then rm -f "${XDG_STATE_HOME:-$HOME/.local/state}/trim/son.json"; fi
kbuildsycoca6 >/dev/null 2>&1 || true
echo "Trim kaldırıldı."
