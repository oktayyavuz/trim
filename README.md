# Trim

A video cutter for KDE Plasma 6. It cuts, crops and fits a video into the size you need: 10 MB for Discord, 16 MB for WhatsApp, or a limit you type in. The interface is in Turkish.

[Türkçe](README.tr.md)

- **Fit to size:** the limit is never exceeded. Trim samples three spots of the video, tries several resolutions and frame rates, keeps the one closest to the source (measured with VMAF) and then encodes the whole thing. If the result is over the limit it tries again on its own.
- **See the result first:** before saving, the current frame and the compressed one are shown side by side.
- **Lossless cuts:** H.264 and HEVC videos are cut at the exact frame. Only the few frames around the cut are re-encoded, the rest is copied. Frame count and joints are checked afterwards.
- Multiple segments, cropping (16:9, 9:16, 1:1...), rotation, mirroring, speed, volume, GIF.
- Drop several videos at once to shrink them one after another.
- The original file is never touched. Your edit survives closing the app, and no half-written files are left behind. Location data in phone videos is removed by default.

| Key | |
|---|---|
| Space | play, pause |
| Left, Right (Shift for 1 s) | step frame by frame |
| I, O | move the start or end here |
| S, Delete | split, remove the selected segment |
| C, R, H, M | crop, rotate, mirror, mute |
| Wheel, Plus, Minus | zoom the timeline |
| Ctrl+Z, Ctrl+S, Ctrl+C | undo, save, copy the saved file |

## Install

```bash
sudo pacman -S --needed rust ffmpeg qt6-multimedia-ffmpeg kirigami
./kur.sh
```

It installs for your user only and adds an entry to Dolphin's context menu. `./kaldir.sh` removes it. An NVIDIA card is used for AV1 and long videos when present; otherwise the CPU does the work.

## Good to know

- VP9 and AV1 videos can't be cut losslessly at an exact frame; those are re-encoded at high quality.
- AV1 looks cleaner at the same size but may not play on older phones. H.264 is the default.

## Tests

`cargo test -p trim-cekirdek` generates real videos that carry their frame numbers and checks every cut frame by frame. `testler/hepsi.sh` drives the app in an invisible KWin session and needs the `dene` helper from [Stash](https://github.com/oktayyavuz/stash).

## License

[GPL-3.0](LICENSE)
