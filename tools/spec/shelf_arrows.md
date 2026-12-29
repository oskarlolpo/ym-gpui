# Spec: Shelf `<` `>` Carousel Arrow Buttons (`shelf_arrows.md`)

Source: `5.84.1_unpacked` (`b7bcbeebb5274a8e.css`, `24f9aaaa1d85a2a9.css`, `icons/sprite.svg`) + reference screenshots `media_1798444292414_c6718d84.png`, `media_1798446828277_2129b947.jpg`.

---

## Container (`CarouselControls_root__E_hwc`)
- Position: right side of each horizontal shelf header row (`display: flex; align-items: center; gap: 10px;` [`--ym-spacer-size-s`]).
- Visibility:
  - Default (section NOT hovered): **dim/subtle** (`opacity: 0` in vanilla desktop until section hover, or very subtle `rgba(255,255,255,0.16)` when always-visible so user knows carousel scrolls).
  - Section hovered (`app.hovered_shelf == Some(shelf_id)`): full visibility (`opacity: 1`).

---

## Button States (`CarouselControls_control` / `SliderControls_control`)
- **Size**: `36×36px` circle (`rounded-full`).
- **Icons**: `arrowLeft_xxs` and `arrowRight_xxs` (`16×16px` crisp chevron).
- **States**:
  1. **Default (enabled, not hovered)**:
     - Background: `rgba(255, 255, 255, 0.06)` (or `rgba(0, 0, 0, 0.35)` with backdrop blur).
     - Border: `1.5px–2px solid rgba(255, 255, 255, 0.25)` (`--ym-controls-color-secondary-text-enabled` subtle ring).
     - Icon color: `rgba(255, 255, 255, 0.55)`.
  2. **Hovered (enabled)**:
     - Background: `rgba(255, 255, 255, 0.14)`.
     - Border: `2px solid rgba(255, 255, 255, 0.65)` (`--ym-controls-color-secondary-text-hovered`).
     - Icon color: `#e6e6e6` / `#ffffff`.
  3. **Disabled (at start/end of scroll)**:
     - Background: `transparent`.
     - Border: `2px solid rgba(255, 255, 255, 0.08)` (`--ym-controls-color-secondary-text-disabled`).
     - Icon color: `rgba(255, 255, 255, 0.12)` (dim, non-interactive).
