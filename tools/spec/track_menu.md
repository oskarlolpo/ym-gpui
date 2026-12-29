# Spec: Track Context Menu (`...`)

Source: `5.84.1_unpacked` (`3105ecb71832a576.css`, `icons/sprite.svg`) + reference screenshot `media_1798446697796_84fc0c5a.jpg`.

---

## Container
- **Anchor**:
  - From player bar `...`: anchored above the `...` button (`bottom: player_bar_h + 8px`, aligned to left edge of `...` button, clamped inside viewport).
  - From track row `...`: anchored near the clicked row's `...` button (clamped inside viewport, flipping upward if near bottom).
- **Width**: `256px` (`min-width: 248px`, `max-width: 280px`).
- **Background**: `#1a1a1a` (`--ym-background-color-primary-enabled-popover`).
- **Border**: `1px solid rgba(255, 255, 255, 0.06)` (`--ym-outline-color-primary-disabled`).
- **Border radius**: `16px` (`--ym-radius-size-xl`).
- **Shadow**: `0 4px 16px rgba(0, 0, 0, 0.45)`.
- **Padding**: `8px 0` (vertical padding inside container).

---

## Menu Item Styling
- **Height**: `40px` per row.
- **Padding**: `0 16px`.
- **Hover**: `background: rgba(255, 255, 255, 0.08)` (`--ym-surface-color-primary-enabled-list`).
- **Layout**: `display: flex; align-items: center; gap: 12px;`
  - Left icon: `20×20px` (`sprite.svg` `*_xxs` icons), color `#e6e6e6` (disabled `#4d4d4d`).
  - Label: `14px` regular `#e6e6e6` (`--ym-controls-color-primary-text-enabled_variant`), `flex-grow: 1`, `truncate`.
  - Submenu right arrow (for items 7 & 8): `menuArrow_xxs` (`12×12px` filled right triangle `▸`), color `rgba(255, 255, 255, 0.5)`.

---

## Exact 11 Items (Order, Icon ID, Label, Action)

| # | Sprite Icon ID | Label | Right | Action / Core Wiring |
|---|---|---|---|---|
| 1 | `like_xxs` (or `liked_xxs` `#ffcc33` when liked) | `Нравится` (or `Не нравится` / `Убрать из «Мне нравится»` when liked — keep `Нравится` with filled heart when liked) | — | `Cmd::LikeTrack` / toggle like |
| 2 | `trailer_xxs` | `Трейлер` | — | Play 30s trailer (`yamusic_core::player::trailer` if available; if track has no trailer, show disabled) |
| 3 | `vibe_xxs` | `Моя волна по треку` | — | Start wave seeded by track (`Source::Seed(format!("track:{}", track.id))`) |
| 4 | `download_xxs` (`downloaded_xxs` if cached) | `Скачать` | — | Offline cache download (`download_track`) |
| 5 | `download_xxs` | `Скачать в файл` | — | Mod feature: save track audio file to disk (Downloads / configured dir; if not wired yet, show disabled with tooltip) |
| 6 | `dislike_xxs` | `Не нравится` | — | `Cmd::DislikeTrack` (skip if currently playing) |
| 7 | `addToPlaylist_xxs` | `Добавить в плейлист` | `menuArrow_xxs` (`▸`) | Opens side submenu (to right, flipping left if near edge) listing user's created playlists (`app.state.playlists`); clicking calls core API to add track to playlist |
| 8 | `share_xxs` | `Поделиться` | `menuArrow_xxs` (`▸`) | Opens side submenu: `Скопировать ссылку` (`https://music.yandex.ru/album/{album_id}/track/{track_id}` to clipboard + toast) |
| 9 | `album_xxs` | `Перейти к альбому` | — | Navigate to `Page::Album(album_id)` (disabled if no album_id) |
| 10 | `artist_xxs` | `Перейти к исполнителю` | — | Navigate to `Page::Artist(artist_id)` (disabled if no artist_id) |
| 11 | `info_xxs` | `О треке` | — | Open `RightDrawer::TrackInfo` (`track_panel.md`) for this track |

## Submenu Container
- Same styling as parent (`#1a1a1a`, `1px solid rgba(255,255,255,0.06)`, `radius: 16px`, `shadow`, `w: 220px`, `max-height: 320px` scrollable).
- Opens on hover or click of items 7 & 8, positioned flush to the right (`left: parent_right + 4px`) aligned with the hovered row.
