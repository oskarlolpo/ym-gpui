# Round 5 Spec: Smooth 60 FPS Animations & Screen Bugfixes (`round5_bugs_and_anims.md`)

Source: `5.84.1_unpacked` CSS/JS animation tokens + live inspection of `ym-gpui.exe` (`PID 12784`) vs original `Яндекс Музыка.exe` (`PID 12704`) in `r5_audit_compare.png` + code audit of `src/`.

---

## 1. Official 5.84.1 Animation Tokens (From `00dc84ae3c2bcf0b.css` & component CSS)

- **Global base transition**: `--ym-duration-transition: 0.3s` (`300ms`), `--ym-duration-transition-delay: 0.1s` (`100ms`).
- **Modals / Popovers (`AccountMenu`, `SoundSettings/EQ`, `TrackMenu`)**:
  - Duration: `180ms–220ms` (`speed ≈ 16.0` in exponential `approach`), ease-out fade (`opacity: 0 -> 1`) + subtle vertical slide (`translateY(+8px -> 0)` on open, reverse on close while `t > 0.01`).
- **Right Slide-in Panel (`TrackAboutModalDesktop` — «О треке»)**:
  - Duration: `~260ms` (`speed ≈ 12.0`), ease-out fade + horizontal slide from right (`translateX(+28px -> 0)`).
- **Fullscreen Queue (`PlayQueue` / `FullscreenPlayerDesktop`)**:
  - Duration: `~300ms` (`speed ≈ 11.0`, matching existing `anim_lyrics_open`!), ease-out slide-up (`translateY(+40px -> 0)`) + fade (`opacity: 0 -> 1`).
- **Page Transitions**:
  - Duration: `~200ms` (`speed ≈ 14.0`), `opacity: 0 -> 1` (reset `anim_page_fade = 0.0` on `navigate()`).
- **Smooth Horizontal Shelf Scroll (`<` / `>`)**:
  - Currently `app.rs:1415` `scroll_shelf()` **jumps instantaneously** (`handle.set_offset(gpui::point(px(next_x), cur.y))`).
  - Fix: store `shelf_scroll_targets: HashMap<String, f32>` in `YandexMusicApp` and interpolate `cur.x -> target_x` inside `step_ui_animations()` (`speed ≈ 11.0`, snap & remove entry when `|target_x - cur_x| < 0.8`). Zero CPU at rest because `on_next_frame` stays armed only while `shelf_scroll_targets` is non-empty!
- **Toggle Switch (`ios_toggle`)**:
  - Track/knob transition matches `--ym-duration-transition` (`180ms–220ms`) — optional smooth knob offset when toggled.
- **Wave Settings Modal & Fullscreen Vibe**:
  - Also animate cleanly (`anim_lyrics_open` already works smoothly for lyrics!).

---

## 2. Live Visual & Functional Bugs Found (Grouped by Owner)

### `@sound-ui` (`src/app.rs`, `src/ui/account_menu.rs`, `src/ui/titlebar.rs`, `src/ui/sidebar.rs`)
1. **Expand `step_ui_animations()` in `src/app.rs`**:
   - Add `pub anim_account_pop: f32`, `pub anim_eq_pop: f32`, `pub anim_track_menu_pop: f32`, `pub anim_track_panel: f32`, `pub anim_queue_fs: f32`, `pub anim_page_fade: f32`.
   - Add `shelf_scroll_targets: std::collections::HashMap<String, f32>` and make `scroll_shelf(key, delta_x)` set a clamped target instead of jumping directly; ease all active targets in `step_ui_animations()` (`speed = 11.0`, remove when `< 0.8px`).
   - Clamp `target_x` against `-handle.max_offset().x.max(0.0)` so clicking `>` never overshoots past the end of the shelf!
   - Reset `self.anim_page_fade = 0.0` inside `navigate()`.
   - Keep `account_menu`, `eq_modal`, `track_menu`, `track_panel`, `fullscreen_queue` mounted in `ym-root` while their `anim_* > 0.01` so close transitions animate out smoothly (make click-outside backdrop pointer-transparent/disabled when `!*_open`).
2. **`src/ui/account_menu.rs`**:
   - Wire `anim_account_pop` (`opacity(t)` + `bottom: 92px - (1.0 - t) * 8.0`).
   - Check `render_account_menu` does not block clicks while fading out (`t > 0.01 && !open`).

### `@menus-ui` (`src/ui/drawers.rs`, `src/ui/player_bar.rs`, `src/ui/track_menu.rs`, `src/ui/track_panel.rs`, `src/ui/queue.rs`)
1. **Sound Settings & EQ Popover (`src/ui/drawers.rs:render_audio_eq_modal`)**:
   - Wire `anim_eq_pop` (`opacity(t)` + `bottom: bar_h + 40px - (1.0 - t) * 8.0`).
2. **Track Context Menu (`src/ui/track_menu.rs`)**:
   - Wire `anim_track_menu_pop` (`opacity(t)` + `translateY` / `bottom` `+(1.0 - t) * 6.0` slide-up).
3. **«О треке» Right Panel (`src/ui/track_panel.rs`)**:
   - Wire `anim_track_panel` (`opacity(t)` + slide from right `right: 12px - (1.0 - t) * 32.0`).
4. **Fullscreen Queue (`src/ui/queue.rs`)**:
   - Wire `anim_queue_fs` (`opacity(t)` + slide up `top: 32px + (1.0 - t) * 44.0`).
5. **Compact Queue Drawer (`src/ui/drawers.rs:render_right_drawer`)**:
   - Wire smooth `opacity(t)` / subtle slide when switching drawers so it doesn't snap.
6. **Player Bar (`src/ui/player_bar.rs`)**:
   - Keep `anim_vol_pop` and `anim_timeline_hover` crisp; verify `quality` button stays consistent (`HQ+` when resolved, sliders icon when idle/unknown) and explicit icon uses `exclamation_xxs`.

### `@screens-ui` (`src/ui/home.rs`, `src/ui/mod.rs`, `src/ui/pages.rs`, `src/theme.rs`, `src/vibe.rs`)
1. **CRITICAL — Left-edge card clipping in scrolled shelves (`r5_audit_compare.png` right side!)**:
   - Look at `r5_audit_compare.png` right side: in `В стиле`, the leftmost card title is clipped to **`HANTASMAGORIA`** (missing the leading **`P`** of `PHANTASMAGORIA`!). Also look at `Свели в AI-сет` top row: when scrolled, the left edge of the shelf container slices cleanly mid-card right against the sidebar padding with NO smooth fade or left inset.
   - Root cause: check `shelf()` in `src/ui/mod.rs` — horizontal scroll container starts flush at `pl(0)` inside the padded section, so `scroll_handle` or `overflow_hidden` clips the first glyph/rounded corner at `x = 0` when scrolled or even at rest. Ensure consistent `px(24.0)` section padding and `pr(px(24.0))` inside the horizontal track with `min_w_0()` and proper `pl(px(0))` alignment so text never loses its first letter (`PHANTASMAGORIA`, not `HANTASMAGORIA`)!
2. **Smooth Shelf Arrows (`src/ui/mod.rs`)**:
   - Once `@sound-ui` switches `scroll_shelf` to smooth interpolation, verify `<` and `>` step smoothly (~`480px–600px` per click, clamped to bounds) and update enabled/disabled state dynamically.
3. **Page Fade-in (`src/ui/mod.rs` / `src/app.rs` content area)**:
   - Wire `app.anim_page_fade` (`opacity(t)`) onto the active page content container so switching between Home / Search / Collection / Playlist / Album / Artist / Settings fades smoothly over ~200ms.
4. **Subpage Circular Back Buttons (`src/ui/pages.rs`)**:
   - Verify `Playlist`, `Album`, `Artist`, `Likes`, `History`, and `Concerts` pages ALL have the exact 5.84.1 `36×36px` circular `<` back button (`bg: rgba(255,255,255,0.08)`, `arrowLeft_xxs`) next to their page heading (matching `Settings`!), since the TitleBar `<` was removed.
5. **AI-set filter tabs pinned scroll (`r5_audit_compare.png` right top)**:
   - Notice in `r5_audit_compare.png` that when scrolling down on Home, the AI-set cards look cleanly rounded and textured, AND `В стиле` / `Концерты для вас` render crisply — fix the left-edge `HANTASMAGORIA` clip and add consistent vertical section spacing (`gap(24px–28px)`).
6. **`vibe.rs` & Hero**:
   - Keep calibrated `1.24` wave factor and `576px` hero height intact; verify no regression.
