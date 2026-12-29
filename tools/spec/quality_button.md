# Spec: Player-Bar Quality / Sound Settings Button

Source: `5.84.1_unpacked` (`7443-582833cb33bb3fec.js` @236571 & @241919, `icons/sprite.svg`) + reference screenshots `media_1798446828277_2129b947.jpg` (sliders icon) & `media_1798442489106_5d5a261c.jpg` (`HQ+` badge).

---

## Exact Display Condition (From 5.84.1 + Mod Bundle)

```js
const qualityLabels = { lq: "LQ", nq: "NQ", hq: "HQ", lossless: "HQ+" };
const codecLabels = { mp3: "MP3", "he-aac": "HE-AAC", aac: "AAC", flac: "FLAC", "aac-mp4": "AAC", "he-aac-mp4": "HE-AAC", "flac-mp4": "FLAC" };
```

1. **When active stream quality/codec is known** (track is loaded/playing with resolved stream info):
   - If mod setting `show_codec_instead_of_quality_mark` is `true`: show codec text (`FLAC`, `AAC`, `MP3`, `HE-AAC`).
   - Otherwise: show quality mark (`HQ+` for lossless/FLAC, `HQ` for high, `NQ` for normal/balanced, `LQ` for low/efficient).
2. **When NO stream quality/codec is known yet** (idle, no track loaded, or paused before stream resolved — as seen in `media_1798446828277_2129b947.jpg` bottom-right):
   - Show the **horizontal sliders / sound settings icon** (`18×18px`, 2–3 horizontal lines with slider knobs, color `rgba(255,255,255,0.5)` hover `#ffffff`, active `#ffffff` when Sound Settings popover is open).

---

## Styling & Tooltip
- **Button**: `height: 32px`, `min-width: 32px`, `padding: 0 6px`, `border-radius: 6px`, transparent bg.
- **Text label** (when showing `HQ+` / `HQ` / `FLAC` etc.): `12px` bold, letter-spacing `0.3px`, color `rgba(255, 255, 255, 0.55)` default, `#e6e6e6` on hover or when Sound Settings popover is open (`.QualitySettings_button_active__Nivv_`).
- **Tooltip**:
  - Title: `Качество трека`
  - Description: e.g. `HQ+: FLAC 1411 kbps` (or `Не удалось получить качество трека` if unknown).
- **Click action**: Toggles the Sound Settings & Equalizer popover (`eq_modal_open`) anchored above this button.
