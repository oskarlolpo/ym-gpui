# Spec: TitleBar, Window Controls & Page-Level Back Buttons

Source: `5.84.1_unpacked` (`3105ecb71832a576.css`, `2b12a1ee93969d38.css`, `951d1bfc069e4172.css`, `5939-73a39899b6fab945.js`) + reference screenshots `media_1798446828277_2129b947.jpg`, `media_1798446697796_84fc0c5a.jpg`.

---

## 1. TitleBar (`TitleBar_root__QjdOZ`)

- **Height**: `32px` (`--title-bar-height: var(--ym-spacer-size-xxxl)` = `2rem`).
- **Position**: Full-width top drag region (`inset-block-start: 0; width: 100%`), `display: flex; flex-direction: row; align-items: center; justify-content: flex-end;`.
- **CRITICAL — NO `<` BACK BUTTON IN TITLEBAR**:
  - Original 5.84.1 has **NOTHING** on the left side of the TitleBar (no `<` arrow, no nav buttons). The left side above the sidebar is completely empty `#0d0d0d` drag space.
  - Remove any `<` back arrow from `render_titlebar`!
- **Main layout top padding**: `.DefaultLayout_root_applicationPreserveTitleBar__ygJtq` has `padding-top: 32px` (`--ym-spacer-size-xxxl`) so the sidebar and main content card sit cleanly below the 32px titlebar.

---

## 2. Window Control Buttons (`TitleBar_button__9MptL`)

4 buttons on the right, in exact order: **MiniPlayer (PiP)**, **Minimize**, **Maximize / Restore**, **Close**.

- **Button hit area**: `width: 46px` (`--title-bar-button-width: 2.875rem`), `height: 32px` (`--title-bar-height`), `padding: 0`, `border-radius: 0`, `background: transparent`.
- **Icon color**: `#e6e6e6` (`--ym-controls-color-primary-text-enabled_variant`).
- **Hover background**:
  - MiniPlayer / Minimize / Maximize: `rgba(255, 255, 255, 0.12)` (`--ym-controls-color-secondary-default-hovered`).
  - Close (`TitleBar_closeButton__Epxh7:hover`): `#f23f42` (`--title-bar-close-button-color`), icon `#ffffff`.
- **Icons** (thin crisp 1px stroke, `10px–12px` visual glyph centered in `46×32px`):
  1. **MiniPlayer / Compact**: small rectangle outline (`11×9px`, 1px stroke) with a tiny filled/outlined square in top-right corner (or pop-out box icon — NOT diagonal resize arrows!).
  2. **Minimize**: horizontal 1px line (`10px` wide).
  3. **Maximize / Restore**: crisp `9×9px` 1px-stroke square outline (or overlapping double-square when maximized).
  4. **Close**: crisp `10×10px` 1px-stroke `×`.

---

## 3. Page-Level Back Buttons (Where `<` Actually Lives)

In 5.84.1, `<` back buttons live **inside subpage headers** (never in the window titlebar):
- **Home / Collection / Search / Podcasts**: NO back button.
- **Settings (`Настройки`), Album, Artist, Playlist, Likes, History, User Subpages**:
  - Circular back button directly to the left of the page title (`gap: 12px` [`--ym-spacer-size-m`]).
  - Size: `36×36px` (`rounded-full`).
  - Background: `rgba(255, 255, 255, 0.08)` (`--ym-controls-color-secondary-default-enabled`), hover `rgba(255, 255, 255, 0.12)`.
  - Icon: `arrowLeft_xxs` (`16×16px`), color `#e6e6e6` (or `rgba(255,255,255,0.6)` -> `#ffffff` on hover).
  - Reference: `media_1798446697796_84fc0c5a.jpg` top-left of Settings (`< Настройки`).

---

## 4. Sidebar (`NavbarDesktop`, `951d1bfc069e4172.css`)

- Collapsed width: `76px` (`--navbar-width-collapsed`), centered vertical column.
- Top: Yandex Music red starburst logo (`32×32px`), `margin-top: 8px`, `margin-bottom: 16px`.
- Nav icons (`44×44px` hit target, `24×24px` icon, `color: rgba(255,255,255,0.5)` active `#ffffff`):
  1. Search (magnifying glass)
  2. Main (music note — active `#ffffff` on Home)
  3. Podcasts / Books (ticket/book icon — hidden if `hide_nav_nonmusic`)
  4. Kids / Vibe / Feed (speech-bubble/note icon)
  5. Collection (heart-in-shield / `collection` icon)
- Pinned playlist covers: `40×40px` squares (`border-radius: 6px`, `gap: 8px`).
- Bottom avatar container (`NavbarDesktopUserWidget_userProfileContainer__ha3Tm`): `height: 72px` (`--player-bar-height`), centered `34×34px` (`--user-id-size: 2.125rem`) circular avatar with Plus ring, hover `scale(1.05)`.
