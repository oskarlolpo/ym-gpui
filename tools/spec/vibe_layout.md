# Spec: «Моя волна» Hero Layout & Wave Scale (`vibe_layout.md`)

Source: `5.84.1_unpacked` (`5141bd12fad66891.css`, `80ac89b89040b12c.css`) + pixel measurements on `media_1798446828277_2129b947.jpg` (1920×1031 side-by-side Home) and 5-frame capture (`wave_frames_f1..5`).

---

## 1. Hero Container (`.MainPage_vibe__XEBbh`)
- **Height**: `56vh`, `min-height: 500px` (`31.25rem`).
  - On a `1032px` tall window, `56vh = 578px` (`Для вас` / `Тренды` tabs start at `y ≈ 590px`, whereas ours currently starts at `y ≈ 470px` — ~110px too short!).
- **Positioning**: `position: relative`, `overflow: visible` (with bottom gradient fade `height: 100px` [`6.25rem`] fading to `#121212` at the bottom of `.VibeAnimation_root__UKMJy:after`).
- **Top-left badge**: subtle `5.84.1` pill (`bg: rgba(255,255,255,0.06)`, `radius: 100px`, `padding: 4px 10px`, `11px` muted text).

---

## 2. Center Controls (`.VibeBlock_root__z7LtR`, `.VibeBlock_controls__BpDFL`)
- Vertically & horizontally centered inside the `56vh` hero (`inset-block-start: 50%; inset-inline-start: 50%`).
- Play/Pause + `Моя волна`: `34px` (`2.125rem`) ExtraBold (`YS Music Headline`, `#ffffff`, `line-height: 48px` [`3rem`]), inline `▶` / `⏸` icon left of text.
- `Настроить` pill button (`.VibeBlock_settingsButton__GeMtO`): positioned directly below title (`padding-top: 20px` [`--ym-spacer-size-xl`]), translucent pill (`height: 36px`, `padding: 0 16px`, `border-radius: 100px`, `bg: rgba(255,255,255,0.12)`, `backdrop-filter: blur(50px)`), sliders icon + `Настроить` (`13px` medium `#ffffff`).

---

## 3. Wave Canvas Size & Measured Scale Correction
- **Original CSS (`.VibeAnimation_root__UKMJy canvas`)**:
  - `width: 120vh; height: 120vh;` (or `120vw–140vw` on narrow aspect), `opacity: 0.8`, centered at `50%, 50%`.
  - Soft edge vignette: `box-shadow: inset 0 0 30px 30px #121212` + bottom fade `100px` linear-gradient to `#121212`.
- **Measured pixel comparison on `media_1798446828277_2129b947.jpg` (960×1031 per half)**:
  - **Original wave cloud**: `x=243, y=45, w=536px, h=528px`, **`12,348` saturated pixels** (fills the hero vertically from `y=45` down to `y=573`).
  - **Ours (at factor `0.94`, scale `105%`)**: **`6,489` saturated pixels** (~52.5% of original area -> linear diameter is `sqrt(12348 / 6489) = 1.38×` smaller than original!).
  - **5-frame average (`wave_frames_f1..5_ours.png`)**: ours averages `8,965` pts across 5 frames; original Home cloud fills `~536×528px` dense luminous core.
- **Exact correction needed**:
  1. Set hero container height to `clamp(500.0, viewport_h * 0.56, 680.0)` (exact match to `.MainPage_vibe__XEBbh { height: 56vh; min-height: 31.25rem }`).
  2. Increase `canvas_side_scaled` factor in `src/vibe.rs` from `0.94` to **`1.24`** (using `viewport_h.clamp(560.0, 1200.0) * 1.20 * k`, matching original `120vh` canvas!) so at default `105%` the rendered cloud diameter is `~530–550px` matching original 1-to-1.
  3. Keep `opacity: 0.8` equivalent brightness and soft radial falloff into `#121212` so there are no hard square canvas edges.
