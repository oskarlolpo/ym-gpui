# Spec: Settings Page & Complete `YandexMusicModClient` Settings (`settings_and_mod.md`)

Source: `5.84.1_unpacked\app\_next\static\chunks\app\(product)\(app)\settings\page-7b438de97831ead4.js`, `eeb85be8956d30af.css`, `%APPDATA%\YandexMusic\config.json` (read-only), and reference screenshot `media_1798446697796_84fc0c5a.jpg`.

---

## 1. Original Settings Page Layout (`SettingsPage_root__BB4lC`, `eeb85be8956d30af.css`)

- **Header**:
  - Back button (`36×36px` circle, `bg: rgba(255,255,255,0.08)`, `arrowLeft_xxs`) + `Настройки` (`24px` Bold `YS Music Headline`, `#e6e6e6`), `gap: 12px`, `padding: 20px 24px 12px 24px`.
- **Content container** (`SettingsPage_content__cR6Ra`):
  - `padding: 16px 24px 32px 24px`, `max-width: 560px` (original list column is ~500–540px wide, clean flat rows with NO heavy card boxes!).
- **Row styling** (`SettingsListButtonItem` / `SettingsListLinkItem` / `SettingsListToggleItem`):
  - Padding: `14px 0`, `display: flex; align-items: center; justify-content: space-between; gap: 16px;`.
  - Left column (`gap: 4px`):
    - Title: `15px` medium `#e6e6e6` (`--ym-controls-color-primary-text-enabled_variant`).
    - Description (optional): `13px` regular `rgba(255, 255, 255, 0.5)` (`--ym-controls-color-primary-text-enabled`).
  - Right side:
    - Toggle rows: `ios_toggle` (`32×20px`, ON `#ffcc33` / black knob, OFF `rgba(255,255,255,0.08)` / gray knob).
    - Button/Link/Subpage rows: `arrowRight_xxs` (`16×16px`, `rgba(255,255,255,0.5)` shifting `+4px` right on hover).

---

## 2. Exact Root Rows Order (Original 5.84.1 + Mod Client)

### Standard 5.84.1 Rows (in exact order on `media_1798446697796_84fc0c5a.jpg`)
1. **`Офлайн-режим`** — `Слушайте скачанное без интернета` | `ios_toggle` (`config.offline_mode`)
2. **`Очистить память`** — `Скачано N треков (X MB)` | button (clears cover/track cache + toast)
3. **`Эквалайзер`** — `Включен` / `Выключен` | button (`>` -> opens Sound Settings & Equalizer popover `eq_modal_open = true`)
4. **`Уточнить предпочтения`** — `Если ваши музыкальные предпочтения поменялись, уточните это здесь` | button (`>` -> opens `https://music.yandex.ru/settings/preferences` via `open_external_url`)
5. **`Импорт медиатеки`** — `Перенесите плейлисты из других сервисов на Яндекс Музыку` | link (`>` -> opens `https://music.yandex.ru/import` via `open_external_url`)
6. **`Показывать раздел «Детям»`** | `ios_toggle` (`config.show_kids_section`)
7. **`Показывать раздел «Подкасты и книги»`** | `ios_toggle` (`!config.hide_nav_nonmusic`)
8. **`Горячие клавиши`** | button (`>` -> opens `SettingsSubpage::Hotkeys`)
9. **`О приложении`** — `Версия 5.84.1 / Rust GPUI / Мод 1.45.6` | button (`>` -> opens `SettingsSubpage::About` with support links + live RAM/CPU Electron vs Rust metrics)

### `YandexMusicModClient` Section (directly below on Settings root, matching exact mod grouping & Russian labels!)
Each row opens its subpage/modal (`SettingsSubpage::Mod*` with `< Настройки` back button):

10. **`Discord RPC`** — `Настройки интеграции с Discord` (`>`)
11. **`Анимация Моей Волны`** — `Настройка анимации Моей Волны` (`>`)
12. **`Поведение Моей Волны`** — `Настройка поведения Моей Волны` (`>`)
13. **`Панель плеера`** — `Настройки элементов на панели плеера` (`>`)
14. **`Настройки аудио`** — `Нормализация громкости и пространственный звук` (`>`)
15. **`Поведение окна`** — `Настройки поведения окна приложения` (`>`)
16. **`Миниплеер`** — `Настройки поведения миниплеера` (`>`)
17. **`Скробблинг`** — `Авторизация в Last.fm и другие настройки` (`>`)
18. **`Скачивание треков`** — `Настройки оффлайн прослушивания, а также скачивания в файл` (`>`)
19. **`Системные настройки`** — `Автозапуск, аппаратное ускорение и т.п.` (`>`)
20. **`Обновления`** — `Настройки обновлений как программы, так и модификации` (`>`)
21. **`Ynison Remote`** — `Настройки кроссплеерного управления` (`>`)
22. **`Режим разработчика`** — `Разблокирует Chromium Devtools и dev панель в правом нижнем углу` (disabled: *не поддерживается в Rust-версии*)
23. **`Остальные настройки`** — `Откроется config.json` (button: opens `%APPDATA%\ym-gpui\mod_settings.json` in default editor!)

---

## 3. Complete Mod Feature Spec (Exact Labels, Controls, Defaults, Rust Feasibility)

All persisted in `%APPDATA%\ym-gpui\mod_settings.json` with `#[serde(default)]`. Sliders MUST use live apply during drag and save ONLY on mouse-up!

### A. `Discord RPC` (`modFeatures.discordRPC`)
| Russian Label | Description | Control | Default | Rust Support |
|---|---|---|---|---|
| `Включить интеграцию с Discord` | — | Toggle | `true` | **Yes** (wire to `discord_rpc.rs`) |
| `Отображать статус с других устройств (Ynison)` | `Использует данные о воспроизведении с других устройств` | Toggle | `false` | Disabled (`не поддерживается в Rust-версии`) |
| `Тип отображения статуса` | `Что будет отображаться в коротком статусе` | Dropdown (`Платформа`, `Артист`, `Трек`) | `0` (`Платформа`) | **Yes** (`statusDisplayType`) |
| `Локализация платформы в статусе` | — | Dropdown (`Английский`, `Русский`) | `Английский` | **Yes** |
| `Отображать Альбом` | `Отображать ли название альбома в статусе` | Toggle | `true` | **Yes** |
| `Отображать Версию трека` | `Отображать ли версию трека в статусе` | Toggle | `true` | **Yes** |
| `Отображать маленькую иконку` | `Отображать ли иконку статуса воспроизведения (Playing, Paused)` | Toggle | `false` | **Yes** |
| `Отображать кнопки` | `Отображает кнопки-ссылки в статусе` | Toggle | `true` | **Yes** |
| `Переопределить эксперимент Глубоких ссылок` | `Уберёт ссылку открывающую приложение т.к. это сделает ссылка на сайт` | Toggle | `false` | **Yes** |
| `Отображать кнопку на Гитхаб` | `Отображает кнопку установки мода` | Toggle | `true` | **Yes** |
| `Таймер бездействия` | `Через сколько в минутах активность автоматически отчистится` | Slider/Number (`0..60`, step `1`) | `15` | **Yes** |
| `Повторное подключение к Discord` | `Интервал повторных попыток подключения к Discord при потере соединения (в секундах, 0 — отключает)` | Slider/Number (`0..120`, step `5`) | `30` | **Yes** |

### B. `Анимация Моей Волны` (`modFeatures.vibeAnimationEnhancement`)
| Russian Label | Description | Control | Default | Rust Support |
|---|---|---|---|---|
| `Отключить отрисовку анимации Волны` | `Значительно увеличивает производительность на слабом железе` | Toggle | `false` | **Yes** |
| `Реакция анимации Волны на любые треки` | `Анимация будет реагировать на треки запущенные не через Мою Волну` | Toggle | `true` | **Yes** |
| `Ограничение FPS` | `Верхняя граница FPS. Чем больше, тем плавнее анимация` | Slider (`15..144`, step `5`) | `60` | **Yes** |
| `Интенсивность реакции на трек` | `Чем больше, тем сильнее анимация ускоряется под трек` | Slider (`0.5..5.0`, step `0.1`) | `2.5` | **Yes** |
| `Подстраивать скорость анимации под Энергию трека` | `Анимация будет подстраивать скорость под Энергию трека в реальном времени` | Toggle | `true` | **Yes** |
| `Смягчать динамическую энергию` | `Изменения скорости трека будут более плавными` | Toggle | `true` | **Yes** |
| `Коэффициент смягчения энергии` | `Чем меньше, тем сильнее сглаживаются изменения скорости анимации` | Slider (`0.05..1.0`, step `0.05`) | `0.2` | **Yes** |
| `Масштаб Волны (%)` | *(existing Rust mod setting)* | Slider (`60..180`, step `5`) | `105` | **Yes** |

### C. `Поведение Моей Волны`
| Russian Label | Description | Control | Default | Rust Support |
|---|---|---|---|---|
| `Запускать воспроизведение трека при старте приложения` | `Запустит последний играющий трек сразу после старта приложения` | Toggle | `false` | **Yes** |
| `Музыка без остановки` | `После окончания воспроизведения очереди, запустится волна` | Toggle | `true` | **Yes** |

### D. `Панель плеера` (`modFeatures.playerBarEnhancement`)
| Russian Label | Description | Control | Default | Rust Support |
|---|---|---|---|---|
| `Вернуть белую кнопку Play` | `Иначе кнопка будет жёлтой` | Toggle | `true` | **Yes** |
| `Поменять местами Дизлайк и Лайк` | `Чтобы их положение соответствовало остальным платформам` | Toggle | `true` | **Yes** |
| `Повтор трека в Моей Волне` | `Кнопка повтора будет доступна даже если играет Волна` | Toggle | `true` | **Yes** |
| `Отображать кодек` | `Отображает кодек вместо качества трека` | Toggle | `false` | **Yes** |
| `Всегда отображать временные метки` | `Отображает временные метки независимо от положения курсора` | Toggle | `false` | **Yes** |
| `Отключить цвета треков` | `Панель перестанет перекрашиваться под каждый трек` | Toggle | `false` | **Yes** |
| `Всегда расширенная` | `Панель будет всегда широкой, независимо от размера окна приложения` | Toggle | `false` | **Yes** |
| `Инвертировать скролл громкости` | — | Toggle | `true` | **Yes** |

### E. `Настройки аудио`
| Russian Label | Description | Control | Default | Rust Support |
|---|---|---|---|---|
| `Нормализация громкости (R128)` | `Приводит громкость треков к единому уровню.` | Toggle | `true` | **Yes** (or disabled with note if core lacks R128 hook) |
| `Шкала громкости (Логарифмическая)` | `Децибелы (точная) vs Квадратичная` | Toggle | `true` | **Yes** (`set_log_volume`) |
| `Пространственный звук` | `Включает поддержку пространственного аудио` | Toggle | `false` | Disabled (`не поддерживается в Rust-версии`) |

### F. `Поведение окна` (`modFeatures.windowBehavior` + `taskBarExtensions`)
| Russian Label | Description | Control | Default | Rust Support |
|---|---|---|---|---|
| `Стартовая страница` | `Страница по умолчанию при запуске` | Dropdown (`Главная`, `Поиск`, `Подкасты и книги`, `Коллекция`) | `/` (`Главная`) | **Yes** |
| `Сохранять размер окна` | `Сохраняет размер окна при перезапуске` | Toggle | `true` | **Yes** |
| `Сохранять положение окна` | `Сохраняет положение окна при перезапуске` | Toggle | `false` | **Yes** |
| `Сворачивать в трей при закрытии` | `Если включено, свернётся в трей. Иначе приложение закроется полностью` | Toggle | `true` | **Yes** (`tray.rs`) |
| `Включить улучшенное превью окна на панели задач` | `Добавляет кнопки управления воспроизведением на превью окна в панели задач` | Toggle | `false` | Disabled (`не поддерживается в Rust-версии`) |
| `Использовать обложку трека в превью окна` | `Если трек играет, заменяет динамичное превью на картинку обложки трека` | Toggle | `false` | Disabled (`не поддерживается в Rust-версии`) |

### G. `Миниплеер` (`modFeatures.miniplayer`)
- `Сохранять размер окна`, `Сохранять положение окна`, `Не отображать окно в таскбаре`, `Всегда отображать временные метки` — show cleanly disabled with note `не поддерживается в Rust-версии` until miniplayer window is implemented.

### H. `Скробблинг` (`modFeatures.scrobblers.lastfm`)
- `Скробблинг в LastFM`, `Разделитель` (`Нет` / `&` / `|` / `,`), `Синхронизировать лайки` — show disabled with note `не поддерживается в Rust-версии` (no Last.fm OAuth in Rust client yet).

### I. `Скачивание треков` (`modFeatures.downloader`)
- `Скачивать только в MP3`, `Скачивать текстомузыку` (`Если возможно, записывать синхронный текст трека в метаданные файла`), `Путь для файлов по умолчанию`, `Путь для кеша` — persist path/options in `ModSettings` (mark unsupported ones disabled with note `не поддерживается в Rust-версии`).

### J. `Системные настройки`
| Russian Label | Description | Control | Default | Rust Support |
|---|---|---|---|---|
| `Глобальные горячие клавиши` | `Настроить комбинации можно в Настройки -> Остальные настройки` | Toggle | `true` | **Yes** (`media_keys.rs`) |
| `Предотвращать отключение монитора` | `Если включено и окно ЯМ видно на экране, монитор не уйдёт в сон от бездействия` | Toggle | `true` | **Yes** (`SetThreadExecutionState` on Windows, or disabled if not wired) |
| `Запускать приложение при старте системы` | — | Toggle | `false` | **Yes** (or disabled with note if not wired) |
| `Запускать свернутым` | `Если включено, приложение запустится свернутым в трей` | Toggle | `false` | **Yes** |
| `Включить аппаратное ускорение` | `Настоятельно рекомендуется не выключать.` | Toggle (locked ON) | `true` | Disabled (`GPUI всегда использует GPU`) |
| `Отправлять анонимную статистику` | `Отключит отправку статистики Мода его разработчику.` | Toggle | `false` | Disabled (`не поддерживается в Rust-версии`) |

### K. `Обновления` & `Ynison Remote`
- `Обновления` (`Проверять обновления приложения`, `Получать обновления приложения сразу же`, `Проверять обновления модификации`) & `Ynison Remote` — show cleanly disabled with note `не поддерживается в Rust-версии`.
