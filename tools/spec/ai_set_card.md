# Spec: «Свели в AI-сет» (`SETS_BY_WAVES` / `VibeButton`)

Source: `5.84.1_unpacked` (`3105ecb71832a576.css`, `59a3245691e631a0.css`, `b7bcbeebb5274a8e.css`, `2898-f86ec9080cd86871.js`) + reference screenshot `media_1798446828277_2129b947.jpg`.

---

## 1. Section & Filter Tabs (`TabCarousel_root__8DoRy`)
- Section title: `Свели в AI-сет` (`20px–22px` bold `#e6e6e6`).
- Filter tabs row (`margin-top: 12px`, `margin-bottom: 12px`, `display: flex; gap: 8px;`):
  - Tabs: `топ`, `по жанру`, `под настроение`, `под занятие` (from `block.waves[].title`).
  - Pill height: `32px`, `padding: 0 14px`, `border-radius: 100px`.
  - Active tab: `bg: rgba(255,255,255,0.14)` (`#292929`), text `#ffffff` `13px` medium.
  - Inactive tab: `bg: transparent` (hover `rgba(255,255,255,0.08)`), text `rgba(255,255,255,0.55)` `13px` medium.

---

## 2. Card Geometry & Styling (`VibeButton_root___i3R5` + `VibesCarousel_item__AupL0`)
- **Card dimensions**:
  - Width: `min-width: 300px` (`18.75rem`), `max-width: 340px` (`21.25rem`) — use `316px` (`flex-shrink: 0`).
  - Height: **`64px`** (`--vibe-button-height: 4rem`; `64px–68px` max).
  - Border radius: **`16px`** (`--ym-radius-size-xl`) on ALL 4 corners!
- **CRITICAL — Why bottom corners clipped flat in Round 3**:
  - In GPUI, if the shelf scroll container has a fixed height equal to card height OR `overflow_hidden` on an ancestor clips the bottom 2px, OR if an inner child (`img` / overlay) doesn't have `.rounded(px(16.0))` + exact `w(px(316.0)).h(px(64.0))`, the bottom rounded corners get sliced flat!
  - **Fix**:
    1. Give the horizontal carousel container explicit `min_h(px(72.0))` and `py(px(4.0))` (so there is `4px` top + `4px` bottom breathing room above/below the `64px` card!).
    2. Set exact `w(px(316.0)).h(px(64.0)).rounded(px(16.0)).overflow_hidden()` on the card root.
    3. Background layer: solid tinted base `wave_banner_bg(color)` with `.rounded(px(16.0))`, PLUS the wave cover/texture image (`backgroundImageUrl`) at `opacity: 0.5` (`VibeButton_image__GOwKJ`, CSS uses `mix-blend-mode: luminosity; opacity: 0.5`), clipped to `w(px(316.0)).h(px(64.0)).rounded(px(16.0))`, PLUS subtle dark scrim `rgba(0,0,0,0.18)` with `.rounded(px(16.0))`.
- **Hover**: `filter: brightness(1.15)` (lighter overlay `rgba(255,255,255,0.08)` with `.rounded(px(16.0))`).

---

## 3. Card Typography (`VibeButton_textContainer__j9nOW`)
- Centered flex column (`align-items: center; justify-content: center; gap: 2px; max-width: 90%;`).
- Top subtitle (`VibeButton_subtitle__MQ_Ca`): e.g. `сет под занятие` / `сет под настроение` — `12px` regular `rgba(255,255,255,0.75)`, `line-height: 14px`.
- Main title row (`VibeButton_titleContainer__yrRRu`): `display: flex; align-items: center; gap: 4px;` (`--ym-spacer-size-xxxs`):
  - Play triangle icon (`12×12px` `#e6e6e6`, `flex-shrink: 0`).
  - Title (`VibeButton_title__sLC0I`): e.g. `В дороге`, `Энергичное` — `18px–20px` Bold (`--ym-font-size-headline-xs`), `line-height: 22px`, color `#e6e6e6`, single-line truncate.
- **NO duplicate title below the card!**
