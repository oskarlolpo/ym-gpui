# Spec: Explicit / Content Warning Icon & Player-Bar Title Row

Source: `5.84.1_unpacked` (`8740-77dc5d1f132740fd.js`, `9615-8cc4d4d8533662f6.js`, `icons/sprite.svg`) + reference screenshot `media_1798446671611_f82ad83e.png`.

---

## 1. Explicit Mark Icon (DELETE custom `E` badge!)

In Russian Yandex Music 5.84.1 (`8740-*.js`), `ExplicitMark` selects the sprite icon from `ExplicitModel.explicitDisclaimer`:
- `exclamationIcon` (and default fallback for `contentWarning === "explicit"`): **`exclamation`** — a circled `!` (looks like a circled `i`/`!` in `media_1798446671611_f82ad83e.png`).
- `explicitIcon`: `explicit` (only if disclaimer explicitly specifies `explicitIcon`).
- `age18Icon`: `adult` (18+).

### Exact SVG Paths from `sprite.svg`
- **Player bar / track rows / fullscreen** (`exclamation_xxs`, `viewBox="0 0 20 20"`, render size `16×16px`, color `rgba(255, 255, 255, 0.5)` `--ym-controls-color-primary-text-enabled`):
```xml
<svg viewBox="0 0 20 20" fill="none">
  <path fill-rule="evenodd" clip-rule="evenodd" d="M8.09999 4.35005C5.11766 4.35005 2.69999 6.76771 2.69999 9.75005C2.69999 12.7324 5.11766 15.15 8.09999 15.15C11.0823 15.15 13.5 12.7324 13.5 9.75005C13.5 6.76771 11.0823 4.35005 8.09999 4.35005ZM0.899994 9.75005C0.899994 5.7736 4.12354 2.55005 8.09999 2.55005C12.0764 2.55005 15.3 5.7736 15.3 9.75005C15.3 13.7265 12.0764 16.95 8.09999 16.95C4.12354 16.95 0.899994 13.7265 0.899994 9.75005ZM7.19999 10.2V5.70005H8.99999V10.2H7.19999ZM8.09999 13.8C8.72131 13.8 9.22499 13.2964 9.22499 12.675C9.22499 12.0537 8.72131 11.55 8.09999 11.55C7.47867 11.55 6.97499 12.0537 6.97499 12.675C6.97499 13.2964 7.47867 13.8 8.09999 13.8Z" fill="currentColor"/>
</svg>
```
- **Small metadata / Track Info panel** (`exclamation_xxxs`, `viewBox="0 0 18 18"`, render size `13×13px`, color `rgba(255, 255, 255, 0.5)`).

**Rule**: Delete our custom `E` pill/box badge everywhere (player bar, fullscreen player, track rows, track info panel) and render the exact `exclamation_xxs` SVG asset!

---

## 2. Player-Bar Left Track Info Row (`media_1798446671611_f82ad83e.png`)
- Cover: `48×48px` (`border-radius: 6px`), `margin-right: 12px`.
- Title row (`display: flex; align-items: center; gap: 6px; min-width: 0;`):
  - Track title: `14px` Bold `#e6e6e6`, single-line with `overflow: hidden; text-overflow: ellipsis; white-space: nowrap;`, `min-width: 0` (soft right edge fade/truncate when long, never pushes `...` button out of sight).
  - Explicit icon (`exclamation_xxs`, `15×15px`, `flex-shrink: 0`, `rgba(255,255,255,0.5)`).
  - `...` button (`more_xxs`, `18×18px`, `flex-shrink: 0`, `rgba(255,255,255,0.5)` hover `#ffffff`, opens `track_menu.md` anchored above it).
- Artist row: `13px` Medium `rgba(255, 255, 255, 0.5)` (hover `#e6e6e6`), single-line truncated, clickable -> `Page::Artist`.
