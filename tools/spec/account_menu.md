# Spec: Account Menu Popover & Bottom Payment Banner (`BarBelow`)

Source: `5.84.1_unpacked` (`c47dda2d80d517ad.css`, `951d1bfc069e4172.css`, `8eb3e1dae3dc13a6.css`, `7443-582833cb33bb3fec.js`, `1799-dfa34944933fc879.js`, `icons/sprite.svg`) + reference screenshot `media_1798446626561_4f2a9361.png`.

---

## 1. Account Menu Popover (`UserWidget-Dialog` / `UserProfile_dialog_desktop`)

In original 5.84.1, clicking the bottom-left sidebar user avatar opens the Yandex ID UserWidget popover anchored above the avatar.

### Container Geometry & Styling
- **Anchor**: `position: fixed`, bottom-left above player bar & avatar (`left: 20px` [`--ym-spacer-size-xl`], `bottom: 92px` above player bar).
- **Width**: `340px` (measured from `media_1798446626561_4f2a9361.png` 346px cropped width).
- **Background**: `#1f1f24` (`.UserWidget-Dialog_colorScheme_dark`).
- **Border**: `1px solid #333333` (`.UserProfile_dialog_desktop__0p006` `--ym-controls-color-primary-outline-enabled`).
- **Border radius**: `24px` (`1.5rem`, `.UserWidget-Dialog_platform_desktop`).
- **Shadow**: `0 0 2px rgba(0,0,0,0.1), 0 4px 12px rgba(0,0,0,0.3)`.
- **Padding**: `16px 16px 12px 16px` (header/promo area), menu rows full-width with `padding: 0 20px`.

### Top Bar (Row 1)
- Left: Yandex ID badge — red circle (`22×22px`, `#fc3f1d`) with white `Я` + white rounded pill (`24×22px`, `radius: 6px`, `#ffffff`) with black bold `ID` (`12px`), `gap: 4px`.
- Center: `64×64px` circular user avatar wrapped in a `2px` Plus gradient ring (`#ff5c4d -> #eb469f -> #8341ef -> #3f68f9`, `2px` inner dark gap).
- Right: `×` close button (`32×32px` hit area, icon `close_xs` `16×16px`, color `#e6e6e6`, hover `rgba(255,255,255,0.08)` circle).

### Identity Header (Centered)
- Login: `18px` bold `#ffffff` (e.g. `oskarlolpo`, from `app.state.login` / `account_status.login`).
- Subtitle (phone + login): `13px` regular `#8a8a93` (`rgba(255,255,255,0.5)`), e.g. `+7 996 ***-**-42 · oskarlolpo` (show masked phone if available from account API; otherwise show login/email — never invent a fake phone number).
- Verification pill (only if account unconfirmed / optional): rounded pill (`height: 32px`, `radius: 100px`, `bg: rgba(255,92,77,0.12)`, `padding: 0 14px`, `margin-top: 10px`), shield icon + `Подтвердите аккаунт` (`13px` medium `#ff6b5b`) + `>` chevron; opens `https://id.yandex.ru/security`.

### Promo / Payment Card (Conditional — only when Plus payment failed / debt)
- **Condition**: Show ONLY when account/communication status reports Plus payment failure or billing issue (do NOT hardcode/fake when subscription is healthy).
- Container: `margin: 14px 0 8px 0`, `border-radius: 16px`, `bg: #2a252a` (dark warm-tinted card), `padding: 16px`, `height: 112px`, `overflow: hidden`, clickable -> `https://plus.yandex.ru/my`.
- Left text column:
  - Title: `Не прошла оплата за Плюс` (`15px` bold `#ff6b5b`, 2 lines).
  - Subtitle: `Привяжите карту, чтобы подписка...` (`12px` regular `#d46b63`, `margin-top: 4px`).
- Right side: tilted dark credit card graphic (`0000 0000 0000 0000`) + coral warning triangle `!`.

### Menu Rows (Exact order, icons, colors, actions)
- Row height: `44px` (`52px` for `Плюс` with subtitle), `padding: 0 16px`, `border-radius: 10px`, hover `rgba(255,255,255,0.06)`.
- Left icon: `20×20px` (`#e6e6e6`), `gap: 14px` to label (`14px` regular `#ffffff`).
- Dividers: `1px solid rgba(255,255,255,0.08)`, `margin: 6px 16px`.

| # | Icon (`sprite.svg` / custom) | Label | Right / Sub | Action |
|---|---|---|---|---|
| 1 | `plusOutlined` (circled `+`, `20px`) | `Плюс` | Subtitle `Подписка активна` (`12px`, `rgba(255,255,255,0.5)`) + right gradient pill (`height: 24px`, `radius: 100px`, `bg: linear-gradient(90deg, #ff5c4d, #eb469f 30%, #8341ef 75%, #3f68f9)`, white bold `0` + circled `+`) | Open `https://plus.yandex.ru` |
| 2 | Rounded square `ID` icon (`20px`) | `Управление аккаунтом` | — | Open `https://id.yandex.ru` |
| 3 | `settings_xs` (gear, `20px`) | `Настройки` | — | Close menu, `settings_subpage = Root`, navigate `Page::Settings` |
| 4 | Paper-plane / send icon (`20px`) | `Чат с поддержкой` | — | Open `https://yandex.ru/support/music/` |
| 5 | Globe icon (`20px`) | `Русский` (current lang label) | — | Cycle `ru -> en -> kk -> uz`, save `config.lang`, call `api::set_lang` |
| — | *Divider* | | | |
| 6 | Screen/theme icon (`20px`) | `Внешний вид` | — | Toggle `sidebar_collapsed` or open Mod Appearance |
| — | *Divider* | | | |
| 7 | User + arrow icon (`20px`) | `Сменить аккаунт` | — | Close menu & `this.logout()` |

---

## 2. Red Bottom Banner (`BarBelow_root__KFexT`)

- **Data source & Condition**: In 5.84.1 (`1799-*.js`, `7443-*.js` module `86823`), `BarBelow` is driven by the server `Communication` / `dynamicPagesResource` (`anchorId = ON_START_BAR_BELOW`, `bgColor`, `title`, `text`, `buttons[]`). Specifically, the red banner `Не прошла оплата за Плюс. Проверьте карту или привяжите новую` + button `К картам` appears ONLY when the server returns a `barBelow` communication item (or `account/status` reports an active Plus payment failure / unpaid debt).
- **Rule**: Never hardcode-show this banner when account status says Plus is valid/paid or when no payment-failed signal is present in API response. Wire a real `bar_below: Option<BarBelowBanner>` field populated from account/communication status; if `None`, do not render it.
- **Exact CSS when visible** (`951d1bfc069e4172.css`, `8eb3e1dae3dc13a6.css`):
  - Grid row: below `playerbar`, `height: 80px` (`--balbelow-height: 5rem`), `margin-top: 8px` (`--gap-between-contents`).
  - Background: server `bgColor` (e.g. `#b5564d` / terracotta red in user screenshot), `border: 1px solid rgba(255,255,255,0.04)`, `border-radius: 12px` (`--ym-radius-size-l`).
  - Layout: `display: flex; align-items: center; justify-content: center; gap: 16px; padding: 0 16px;`.
  - Text (`BarBelow_title__hBNPY`): `14px` medium `#e6e6e6`, `line-height: 20px`.
  - Button: white pill (`height: 40px`, `border-radius: 100px`, `bg: #ffffff`, text `#000000` `14px` medium, `padding: 0 20px`), clicking opens `https://plus.yandex.ru/my` (or action URL).
