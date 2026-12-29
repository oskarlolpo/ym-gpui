# Spec: Queue Drawer & Fullscreen Player Queue View

Source: `5.84.1_unpacked` (`adc6433d774e1e71.css`, `icons/sprite.svg`) + reference screenshot `media_1798446724929_9c1a29d3.jpg` (left side = original fullscreen player with queue).

---

## 1. Fullscreen Player with Queue (`FullscreenPlayerDesktop` + `PlayQueue_root__ponhw`)

When clicking the **Queue** button (`playQueue_xs`) in the player bar OR switching to Queue inside Fullscreen Player, original 5.84.1 opens the **Fullscreen Player overlay** with a **2-column split**:

### Background & Header
- Full-window overlay covering the entire client area below the 32px titlebar (`background: var(--player-average-color-background, #141414)` — deep muted album-color tint, e.g. `#262626`–`#2b2b2b` with subtle ambient vignette).
- Top-right circular collapse button (`FullscreenPlayerDesktop_closeButton__MQ64s`): `40×40px` circle, `bg: rgba(255,255,255,0.08)` (hover `rgba(255,255,255,0.14)`, `scale(1.05)`), icon `arrowDown_xs` (`18×18px` `#ffffff`), positioned `top: 44px; right: 44px`.

### Left Column (~45% width, vertically centered)
- Large Album Cover: square `360×360px` (scales responsively `280px–420px`), `border-radius: 12px`, subtle shadow.
- Below cover (`margin-top: 20px`, centered):
  - Track title (`16px` bold `#ffffff`) + inline `exclamation_xxs` (`15×15px`, `rgba(255,255,255,0.5)`).
  - Artist name (`14px` regular `rgba(255,255,255,0.55)`, `margin-top: 4px`).
  - Subtle `1px` horizontal progress/divider bar (`rgba(255,255,255,0.12)`, `margin-top: 16px`, same width as cover).

### Right Column (`PlayQueue_root__ponhw`, ~50% width, top/bottom fade masks `9vh`)
- **Now Playing block** (`--now-playing-block-height-px: 126px`):
  - Context eyebrow: `Сейчас играет Моя волна` (or playlist/album source name, `13px` regular `rgba(255,255,255,0.55)`).
  - Context heading: `Моя волна` (or source title, `22px` bold `#ffffff`, `margin-top: 2px`, `margin-bottom: 16px`).
  - Current track row (`height: 52px`, `padding: 6px 8px`, `border-radius: 8px`, hover `rgba(255,255,255,0.08)`):
    - `40×40px` cover with centered white play/pause circle overlay (`24×24px` white circle + dark triangle/bars).
    - Title (`14px` bold `#ffffff`) + inline `exclamation_xxs` + Artist (`13px` `rgba(255,255,255,0.55)`).
    - Right: duration (`13px` `rgba(255,255,255,0.55)`, e.g. `02:59`).
- **Up Next section** (`margin-top: 24px`):
  - Heading: `Далее в очереди` (`14px` bold `#ffffff`, `margin-bottom: 10px`).
  - Scrollable track rows (same `52px` row layout: `40×40px` `radius: 6px` cover, title + explicit icon + artist, right duration `02:49`; clicking plays that queue index).

---

## 2. Compact Right Queue Drawer (Optional / Side Mode)
- If opened as a right drawer alongside a page (e.g. non-fullscreen): `w: 360px`, `#1a1a1a` bg, `border-left: 1px solid rgba(255,255,255,0.06)`, same `Сейчас играет` / `Далее в очереди` sections + track rows with cover, title, artist, duration, and `×` close button.
- Clicking the Queue icon in the player bar should toggle the fullscreen-queue view (1-to-1 with `media_1798446724929_9c1a29d3.jpg` left) or support switching seamlessly between Queue and Lyrics tabs inside Fullscreen Player!
