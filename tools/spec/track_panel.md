# Spec: Right «О треке» Panel (`TrackAboutModalDesktop`)

Source: `5.84.1_unpacked` (`0793a93c4e0b1284.css`, `62d3ddd7c50364fa.css`, `icons/sprite.svg`) + reference screenshot `media_1798446697796_84fc0c5a.jpg` (right half).

---

## Container (`TrackAboutModalDesktop_root`)
- **Position**: Floating right-side card inside main workspace (above player bar, below titlebar), `inset-top: 40px` (`--ym-spacer-size-xxxxl`), `inset-right: 12px`, `bottom: player_bar + 12px`.
- **Width**: `430px` (`max-width: 26.875rem`, responsive `380px–430px`).
- **Background**: `#1a1a1a` (`--ym-background-color-primary-enabled-popover`).
- **Border**: `1px solid rgba(255, 255, 255, 0.04)`.
- **Border radius**: `20px` (`1.25rem`).
- **Padding**: `20px 24px` (header & scrollable content).

---

## Header Section (`TrackAboutModalDesktop_header`)
- Top row:
  - Left: muted type label `Трек` (`12px` regular `rgba(255, 255, 255, 0.5)`) + inline `exclamation_xxxs` (`12×12px`, `rgba(255,255,255,0.5)`) if track is explicit (`gap: 6px`).
  - Right: circular close button `36×36px` (`rounded-full`, `bg: rgba(255,255,255,0.08)`, hover `rgba(255,255,255,0.14)`, icon `close_xs` `16×16px` `#e6e6e6`).
- Big Track Title: `32px`–`36px` ExtraBold/Black (`YS Music Headline`, `line-height: 1.08`, color `#ffffff`, wraps cleanly up to 2–3 lines, e.g. `Вредные\nпривычки`).
- Artist Link (`TrackAboutModalDesktop_artistLink`): `14px` medium `rgba(255, 255, 255, 0.5)` (hover `#e6e6e6`), clickable -> `Page::Artist(artist_id)`.
- Action Row (`margin-top: 16px`, `display: flex; align-items: center; gap: 10px;`):
  1. Primary yellow pill button: `▶ Слушать` (or `⏸ Пауза` if this track is playing) — `height: 40px`, `padding: 0 20px`, `border-radius: 100px`, `bg: #ffcc33` (hover `#ffd966`), text `#000000` `14px` medium, `gap: 6px`.
  2. Round Heart button: `40×40px` circle, `bg: rgba(255,255,255,0.08)` (hover `rgba(255,255,255,0.14)`), icon `like_xxs` `#e6e6e6` (or `liked_xxs` `#ffcc33`).
  3. Round `...` button: `40×40px` circle, `bg: rgba(255,255,255,0.08)` (hover `rgba(255,255,255,0.14)`), icon `more_xxs` `#e6e6e6`, opens the Track Context Menu (`track_menu.md`).

---

## Scrollable Content (`TrackAboutModalDesktop_content`, `gap: 24px`, `margin-top: 24px`)

### Block 1: `Альбом` (`TrackModalAlbum_root`)
- Heading: `Альбом` (`20px` bold `#e6e6e6`, `margin-bottom: 12px`).
- Album Row (clickable -> `Page::Album(album_id)`):
  - `52×52px` rounded album cover (`border-radius: 6px`).
  - Column (`gap: 2px`):
    - Album title (`16px` bold `#ffffff`, e.g. `Sense Of Human`) + inline `arrowRight_xxs` (`14×14px`, `rgba(255,255,255,0.5)`).
    - Track count / year (`13px` regular `rgba(255,255,255,0.5)`, e.g. `20 треков`).

### Block 2: `Похожие треки` (`TrackModalSimilarTracks`)
- Heading: `Похожие треки` (`20px` bold `#e6e6e6`, `margin-bottom: 12px`).
- Vertical list of compact track rows (loaded from `api.track_similar(track_id)`):
  - Row height: `56px`, `padding: 4px 8px`, `border-radius: 8px`, hover `rgba(255,255,255,0.08)`.
  - Left: `44×44px` cover (`radius: 6px`), `gap: 12px`.
  - Middle (`flex: 1`, `min-w: 0`): title (`14px` medium `#e6e6e6`, truncate) + artist (`13px` regular `rgba(255,255,255,0.5)`, truncate).
  - Right: heart button (`like_xxs`, `18px`, `rgba(255,255,255,0.5)`) + duration (`13px` tabular-nums `rgba(255,255,255,0.5)`, e.g. `02:44`, `margin-left: 16px`).
  - Clicking row plays that track.
