# Роадмап: Яндекс Музыка 5.84.1 Classic (Rust + GPUI)

Правило приёмки для каждого этапа: спецификация по реальному CSS/JSX из `5.84.1_unpacked` → правки в коде → `cargo clippy -j 3 -- -D warnings` + `cargo build --release -j 3` → живые 2×/3× кропы против запущенного оригинала `Яндекс Музыка.exe` через `tools/visual_inspect.ps1 -Mode crop`.

## Сводка по этапам

| Этап | Раздел / «кусок пирога» | Статус | Что проверяем / делаем |
| --- | --- | --- | --- |
| **1** | Оболочка, TitleBar, Сайдбар, Меню аккаунта, Баннер Плюса | Готово по кропам (5/5) | `titlebar.rs`, `sidebar.rs`, `account_menu.rs`, условный `BarBelow` |
| **2** | Главная, «Моя волна», «Свели в AI-сет», Стрелки полок | Готово по кропам (3/3) | Hero `576px`, волна `diam_ratio = 1.028`, luminosity-текстура AI-сетов, `<` `>` |
| **3** | Плеер-бар, Громкость, Таймлайн, «Настройки звука» / EQ, Меню трека (11 п.), «О треке», Очередь, Текст песни | Готово по кропам (5/5) | `player_bar.rs`, `drawers.rs`, `track_menu.rs`, `track_panel.rs`, `queue.rs`, `exclamation_xxs` |
| **4** | Настройки `5.84.1` + все 14 разделов `YandexMusicModClient` | Готово по кропам (2/2) | `settings.rs`, `mod_settings.rs`, `discord_rpc.rs`, `media_keys.rs`, `tray.rs` |
| **5** | **Поиск (`Search`) и Коллекция (`Collection`)** | Готово по живым скринам (`stage5_search_fixed.png`, `stage5_collection_real.png`) | Sticky-шапки Поиска и Коллекции, убран дубликат вкладок `Популярное / История`, `MIXES_MUSIC` переведён в адаптивную сетку `MixesGrid`, hover-стрелки на `Мой 2026` |
| **6** | **Страницы сущностей**: `Likes`, `Playlist`, `Album`, `Artist`, `History` | **Готово по живым скринам** (`stage6_pages_overview.png`, `stage6_history_and_menu.png`) | Шапки `PageHeaderBase` (`204×204` + градиент), фильтр/сортировка «Мне нравится», нумерация `TrackAlbum`, релиз + полки `<` `>` у Артиста, группы `MusicHistoryBlock`, контекстное меню `...` |
| **7** | **Вспомогательные разделы и модалки**: `NonMusic`, `Concerts`, `Wave Settings Modal`, `Login` | **Готово по живым скринам** (`stage7_wave_modal_sheet.png`, `stage7_concerts_sheet.png`, `stage7_nonmusic_sheet.png`; `Login` проверен по сборке) | «Книги и подкасты» (`< >`, скелетоны/retry), «Концерты» (`< >`, бейдж даты с тенью, empty state), «Настройка волны» (`410px`, мгновенное применение, сброс `reset_xxs`), экран входа (`musicLogo`, `open_external_url`, отмена кода), фикс `render_history` (`track_row_with_id`) |
| **8** | **Микро-анимации и поведение** | **Следующий этап** | Базовый слой 60 FPS уже внедрён; добить: hover-анимации карточек/кнопок, скроллбар, скелетоны загрузки, тултипы иконкам свёрнутого сайдбара, переход цвета плеер-бара при смене трека |
| **9** | **Системные фичи Windows** | В очереди | `Windows SMTC` (медиа-оверлей с обложкой), `Taskbar Thumbnail Toolbar` (`ITaskbarList3`), отдельное окно `Miniplayer` (по кнопке pop-out в TitleBar) |
| **10** | **Аудит памяти и производительности** | Утечка `RenderImage` исправлена (`drop_image`) | `covers.rs` (`MAX_CACHED_COVERS = 160` + `take_dropped()`), `wave_banner_render_image` (`take_dropped_wave_banners()`), оба дренируются через `window.drop_image` в `app.rs::render()`. Нужен 1-часовой замер `PrivWS_MB` (до фикса было `95.5 → 214.3 МБ`). |

## Порядок работы («едим слона по кусочкам»)
1. Берём **один** этап (начинаем с **Этапа 5: Поиск и Коллекция**).
2. Вытаскиваем реальные CSS/JSX токены из `5.84.1_unpacked` → правим только файлы этого этапа.
3. Сборка (`clippy -j 3`, `release -j 3`), запуск `ym-gpui.exe`, сверка 3× кропами против оригинала `5.84.1`.
4. Отмечаем этап закрытым в `ROADMAP.md` и `HANDOFF.md`, переходим к следующему.
