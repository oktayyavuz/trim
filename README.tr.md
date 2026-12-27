# Trim

KDE Plasma 6 için video kesici. Keser, kırpar ve videoyu istediğin boyuta sığdırır: Discord için 10 MB, WhatsApp için 16 MB ya da senin yazdığın bir sınır.

[English](README.md)

- **Boyuta sığdırma:** sınır asla aşılmaz. Trim önce videonun üç yerinden örnek alıp farklı görüntü boyu ve kare hızlarını dener, kaynağa en yakın olanı seçer (VMAF ile ölçer), sonra bütün videoyu kodlar. Sonuç sınırı aşarsa kendisi yeniden dener.
- **Sonucu önceden gör:** kaydetmeden, şimdiki hâli ile küçülmüş hâlini aynı karede yan yana gösterir.
- **Kayıpsız kesim:** H.264 ve HEVC videolar tam istediğin karede kesilir; yalnız kesim yerindeki birkaç kare yeniden kodlanır, gerisi olduğu gibi kopyalanır. Kare sayısı ve ek yerleri kaydettikten sonra denetlenir.
- Birden çok parça, kırpma (16:9, 9:16, 1:1...), döndürme, ayna, hız, ses, GIF.
- Birden çok videoyu birlikte bırakırsan hepsi sırayla küçültülür.
- Özgün dosyaya dokunmaz. Program kapansa da kurgu kaybolmaz, yarım kalan dosya bırakmaz. Telefon videolarındaki konum bilgisi varsayılan olarak silinir.

| Tuş | |
|---|---|
| Boşluk | oynat, duraklat |
| Sol, Sağ (Shift ile 1 sn) | kare kare gez |
| I, O | başı ya da sonu buraya getir |
| S, Delete | böl, seçili parçayı çıkar |
| C, R, H, M | kırp, döndür, aynala, sesi kapat |
| Tekerlek, Artı, Eksi | zaman çizgisini yakınlaştır |
| Ctrl+Z, Ctrl+S, Ctrl+C | geri al, kaydet, kaydedileni kopyala |

## Kurulum

```bash
sudo pacman -S --needed rust ffmpeg qt6-multimedia-ffmpeg kirigami
./kur.sh
```

Yalnız senin kullanıcına kurulur, Dolphin'in sağ tık menüsüne eklenir. `./kaldir.sh` geri alır. NVIDIA kartı varsa AV1 ve uzun videolarda kullanılır; yoksa işlemciyle yapılır.

## Bilmen gerekenler

- VP9 ve AV1 videolarda tam karede kayıpsız kesim yapılmaz; bunlar yüksek kaliteyle yeniden kodlanır.
- AV1 aynı boyutta daha temiz görünür ama eski telefonlarda açılmayabilir. Varsayılan H.264'tür.

## Testler

`cargo test -p trim-cekirdek` kare numarası taşıyan gerçek videolar üretip kesimin doğru karede olduğunu tek tek denetler. `testler/hepsi.sh` programı görünmez bir KWin oturumunda kullanır; [Stash](https://github.com/oktayyavuz/stash)'teki `dene` yardımcısını ister.

## Lisans

[GPL-3.0](LICENSE)
