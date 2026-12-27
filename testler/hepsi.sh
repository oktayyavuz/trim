#!/usr/bin/env bash
# Bütün davranış testleri yan yana.   hepsi.sh <trim> <dene> <çıktı klasörü>
cd "$(dirname "$(realpath "$0")")"; export EN=1600 BOY=1000; S=0; P=()
for t in kurgu kayit; do ./oturum.sh "$1" "$2" "$3/$t" "$t.sh" > "$3/$t.txt" 2>&1 & P+=($!); done
for p in "${P[@]}"; do wait $p || S=1; done; grep -hE '^(tamam|HATA)' "$3"/*.txt; exit $S
