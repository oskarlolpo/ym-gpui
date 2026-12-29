//! Главная сущность GPUI-приложения: состояние, мост с `yamusic-core`,
//! фоновые API-запросы (включая серверный скелет `/landing/skeleton/main`),
//! генерация мягкой GPU-текстуры «Моей волны», авторизация и горячие клавиши.

use crate::covers::CoverCache;
use crate::metrics::{self, ProcessMetrics};
use crate::mod_settings::ModSettings;
use crate::secret;
use crate::theme::{self, c, ca};
use crate::ui;
use crate::vibe;
use gpui::prelude::FluentBuilder;
use gpui::{
    App, ClipboardItem, Context, Entity, FocusHandle, Focusable, InteractiveElement, IntoElement,
    KeyDownEvent, MouseButton, MouseMoveEvent, ParentElement, Render, RenderImage, ScrollHandle,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};
use yamusic_core::api::auth::{self, DeviceCode, Poll};
use yamusic_core::api::history::{self, Day};
use yamusic_core::api::landing::{LBlock, Skeleton, parse_block, parse_skeleton};
use yamusic_core::api::{
    Album, Api, ArtistFull, Collection, Lyrics, Pin, Playlist, Search, SearchLanding, Track,
    WaveSettingGroup, QUALITY,
};
use yamusic_core::config::Config;
use yamusic_core::player::{After, Cmd, ListKind, Loudness, Player, Repeat, Shared, Source, Status};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Page {
    Home,
    NonMusic,
    Concerts,
    Search,
    Collection,
    Likes,
    Playlist { uid: String, kind: String },
    Album { id: String },
    Artist { id: String },
    ArtistFamiliar { id: String, name: String },
    History,
    Settings,
}

#[derive(Clone, Debug)]
pub struct BarBelowBanner {
    pub text: String,
    pub button_label: String,
    pub url: String,
    pub bg_color: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SettingsSubpage {
    #[default]
    Root,
    Hotkeys,
    About,
    ModDiscord,
    ModVibeAnim,
    ModVibeBehavior,
    ModPlayerBar,
    ModAudio,
    ModWindow,
    ModMiniplayer,
    ModScrobbling,
    ModDownloader,
    ModSystem,
    ModUpdates,
    ModYnison,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum SettingsSlider {
    DiscordAfk = 0,
    DiscordReconnect = 1,
    VibeMaxFps = 2,
    VibeIntensity = 3,
    VibeSmoothEnergy = 4,
    VibeScale = 5,
}

#[derive(Clone, Debug)]
pub enum SearchHistoryEntry {
    Track(Box<Track>),
    Entity {
        title: String,
        subtitle: String,
        cover: Option<String>,
        target: String,
        round: bool,
        explicit: bool,
        is_album: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchTab {
    Popular,
    History,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RightDrawer {
    None,
    Queue,
    Lyrics,
    TrackInfo,
}

#[derive(Clone, Debug)]
pub enum ToastIcon {
    Cover(Option<String>),
    Icon { name: &'static str, dimmed: bool },
}

#[derive(Clone, Debug)]
pub struct AppNotification {
    pub icon: ToastIcon,
    pub prefix: String,
    pub highlight: Option<String>,
    pub suffix: String,
    pub link_label: Option<String>,
    pub link_page: Option<Page>,
    pub created_at: Instant,
}

#[derive(Clone, Debug)]
pub struct EntityMenuTarget {
    pub title: String,
    pub subtitle: String,
    pub cover: Option<String>,
    pub target: String,
    pub round: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputFocus {
    None,
    Search,
    Token,
    LikesFilter,
}

pub enum AuthFlow {
    Idle,
    RequestingCode,
    WaitingCode { code: DeviceCode },
    Error(String),
}

pub enum AppMsg {
    HomeSkeletonLoaded {
        skeleton: Option<Skeleton>,
        landing: Option<SearchLanding>,
        wave_groups: Vec<WaveSettingGroup>,
        pins: Vec<Pin>,
        likes_count: u64,
        avatar: Option<String>,
        collection_hue: Option<f64>,
        account_phone: Option<String>,
        account_unconfirmed: bool,
        bar_below: Option<BarBelowBanner>,
    },
    NonMusicSkeletonLoaded(Option<Skeleton>),
    SearchSkeletonLoaded(Option<Skeleton>),
    CollectionSkeletonLoaded(Option<Skeleton>),
    ConcertsLoaded(Option<LBlock>),
    LandingBlockLoaded {
        uri: String,
        block: LBlock,
    },
    CollectionLoaded(Result<Collection, String>),
    LikesLoaded(Result<Vec<Track>, String>),
    PlaylistLoaded {
        uid: String,
        kind: String,
        res: Result<(Playlist, Vec<Track>), String>,
    },
    AlbumLoaded {
        id: String,
        res: Result<(Album, Vec<Track>), String>,
    },
    ArtistLoaded {
        id: String,
        res: Box<Result<ArtistFull, String>>,
    },
    FamiliarLoaded {
        id: String,
        res: Result<(Vec<Track>, Vec<Track>), String>,
    },
    HistoryLoaded(Result<Vec<Day>, String>),
    SearchLoaded {
        query: String,
        res: Result<Search, String>,
    },
    SearchHistoryLoaded(Result<Vec<SearchHistoryEntry>, String>),
    SearchHistoryCleared(Result<(), String>),
    LyricsLoaded {
        track_id: String,
        res: Result<Lyrics, String>,
    },
    DeviceCodeReady(Result<DeviceCode, String>),
    DevicePollDone(Result<auth::Token, String>),
    DownloadDone {
        track_id: String,
        title: String,
        res: Result<String, String>,
    },
    TrackInfoLoaded {
        track_id: String,
        album: Option<(Album, usize)>,
        similar: Vec<Track>,
    },
    UserPlaylistsLoaded(Result<Vec<Playlist>, String>),
    AddToPlaylistDone {
        playlist_title: String,
        res: Result<(), String>,
    },
    TrailerLoaded {
        title: String,
        res: Result<Vec<Track>, String>,
    },
    PinsLoaded(Vec<Pin>),
    EntityLiked {
        target: String,
        liked: bool,
        res: Result<(), String>,
    },
    TargetTracksLoaded {
        kind: ListKind,
        id: String,
        title: String,
        tracks: Vec<Track>,
    },
}

pub struct YandexMusicApp {
    pub focus_handle: FocusHandle,
    pub main_scroll: ScrollHandle,
    pub drawer_scroll: ScrollHandle,
    pub pins_scroll: ScrollHandle,
    pub shelf_scrolls: std::cell::RefCell<HashMap<String, ScrollHandle>>,
    pub user_avatar: Option<String>,
    pub account_phone: Option<String>,
    pub account_unconfirmed: bool,
    pub bar_below: Option<BarBelowBanner>,
    pub collection_hue: Option<f64>,
    pub hovered_card: Option<String>,
    pub hovered_mix_card: Option<String>,
    pub hovered_shelf: Option<String>,
    pub hovered_track_row: Option<String>,
    pub hovered_scrollbar: Option<&'static str>,
    pub hovered_player_btn: Option<&'static str>,
    pub scrollbar_drag: Option<ui::scrollbar::ScrollbarDrag>,
    pub eq_presets_scroll: ScrollHandle,
    pub tracks_played_in_session: usize,
    pub last_scroll_y: f32,
    pub scrollbar_active_until: Option<Instant>,
    pub anim_scrollbar_alpha: f32,
    pub liked_entities: std::collections::HashSet<String>,
    pub downloading_track_id: Option<String>,
    pub row_menu_track: Option<Track>,
    pub entity_menu: Option<EntityMenuTarget>,
    pub likes_filter: String,
    pub likes_sort: u8,
    pub artist_show_all_popular: bool,
    pub history_day_tab: usize,

    pub player: Player,
    pub config: Config,
    pub api: Option<Arc<Api>>,
    pub covers: CoverCache,
    pub state: Shared,
    pub metrics: ProcessMetrics,

    // Навигация
    pub page: Page,
    pub back_stack: Vec<Page>,
    pub forward_stack: Vec<Page>,
    pub viewport_width: f32,
    pub sidebar_collapsed: bool,
    pub search_tab: SearchTab,
    pub drawer: RightDrawer,
    pub fullscreen_vibe: bool,
    pub lyrics_fullscreen: bool,
    pub fullscreen_lyrics_shown: bool,
    pub eq_modal_open: bool,
    pub wave_settings_open: bool,
    pub account_menu_open: bool,
    pub settings_subpage: SettingsSubpage,
    pub settings_open_dropdown: Option<&'static str>,
    pub settings_dragging_slider: Option<SettingsSlider>,
    pub settings_slider_bounds:
        [std::rc::Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>; 6],

    // Ввод текста
    pub input_focus: InputFocus,
    pub search_query: String,
    pub token_input: String,
    pub auth_flow: AuthFlow,

    // Главная + Серверный скелет (Для вас / Тренды / Новые релизы)
    pub pins: Vec<Pin>,
    pub home_skeleton: Option<Skeleton>,
    pub home_tab: usize,
    pub home_loading: bool,
    pub nonmusic_skeleton: Option<Skeleton>,
    pub nonmusic_tab: usize,
    pub nonmusic_loading: bool,
    pub search_skeleton: Option<Skeleton>,
    pub search_skeleton_loading: bool,
    pub search_history_items: Vec<SearchHistoryEntry>,
    pub search_history_loading: bool,
    pub search_history_loaded: bool,
    pub collection_skeleton: Option<Skeleton>,
    pub collection_skeleton_loading: bool,
    pub landing_blocks: HashMap<String, LBlock>,
    pub home_landing: Option<SearchLanding>,
    pub wave_groups: Vec<WaveSettingGroup>,
    pub selected_wave_seeds: Vec<String>,
    pub likes_count: u64,

    pub collection: Option<Collection>,
    pub collection_loading: bool,

    pub likes_tracks: Vec<Track>,
    pub likes_loading: bool,

    pub active_playlist: Option<(Playlist, Vec<Track>)>,
    pub active_playlist_loading: bool,

    pub active_album: Option<(Album, Vec<Track>)>,
    pub active_album_loading: bool,

    pub active_artist: Option<ArtistFull>,
    pub active_artist_loading: bool,

    pub familiar_artist_id: String,
    pub familiar_collection_tracks: Vec<Track>,
    pub familiar_wave_tracks: Vec<Track>,
    pub familiar_tab: usize,
    pub familiar_loading: bool,
    pub familiar_error: Option<String>,

    pub history_days: Vec<Day>,
    pub history_loading: bool,

    pub search_results: Option<Search>,
    pub search_loading: bool,
    pub last_searched_query: String,

    pub concerts: Option<LBlock>,
    pub concerts_loading: bool,

    pub lyrics_track_id: Option<String>,
    pub lyrics_data: Option<Lyrics>,
    pub lyrics_loading: bool,
    pub lyrics_error: Option<String>,
    pub lyrics_scroll: ScrollHandle,
    pub lyrics_last_active: std::cell::Cell<Option<usize>>,
    pub lyrics_seek_bounds: std::rc::Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    pub lyrics_seeking: Option<f32>,
    pub lyrics_cover_hovered: bool,
    pub lyrics_seek_hovered: bool,

    // Эквалайзер (10 полос + Preamp, реальный biquad в yamusic-core)
    pub eq_dragging_band: Option<usize>,
    pub eq_dragging_preamp: bool,
    pub eq_band_bounds: [std::rc::Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>; 10],
    pub eq_preamp_bounds: std::rc::Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>,

    // Живая 1-в-1 анимация «Моей волны» 5.84.1 + настройки YandexMusicModClient
    pub mod_settings: ModSettings,
    pub vibe: vibe::Vibe,
    pub discord_rpc: crate::discord_rpc::DiscordRpc,
    pub tray: crate::tray::Tray,
    last_rpc_key: Option<(String, bool, i64, bool)>,
    last_tray_tip: String,
    pub vibe_frame: Option<vibe::VibeFrame>,
    pub vibe_actual_fps: u32,
    vibe_fps_frames: u32,
    vibe_fps_since: Instant,
    vibe_vsync_armed: std::rc::Rc<std::cell::Cell<bool>>,
    pending_drop_vibe: Vec<Arc<RenderImage>>,
    vibe_mounted: bool,
    last_vibe_focused: Option<bool>,
    last_vibe_playing: Option<bool>,
    last_vibe_track_key: Option<(String, Option<[u8; 3]>)>,
    last_vibe_volume: f32,

    // Интерактив (Rc<Cell> чтобы canvas и on_mouse_down делили общие bounds!)
    pub seeking_progress: Option<f32>,
    pub seek_hover_frac: Option<f32>,
    pub timeline_slider_hovered: bool,
    pub last_bar_click_at: Option<Instant>,
    pub dragging_volume: bool,
    pub volume_btn_hovered: bool,
    pub volume_pop_hovered: bool,
    pub volume_popover_open: bool,
    pub player_bar_hovered: bool,
    pub player_controls_zones: u8,
    pub player_cover_hovered: bool,
    pub vol_slider_hovered: bool,
    pub track_menu_open: bool,
    pub track_menu_submenu: Option<ui::track_menu::TrackMenuSubmenu>,
    pub track_info_track: Option<Track>,
    pub track_info_album: Option<(Album, usize)>,
    pub track_info_similar: Vec<Track>,
    pub track_info_loading: bool,
    pub track_info_scroll: ScrollHandle,
    pub user_playlists: Vec<Playlist>,
    pub user_playlists_loading: bool,
    pub queue_fullscreen: bool,
    pub queue_scroll: ScrollHandle,
    pub active_trailer: Option<yamusic_core::player::trailer::Trailer>,

    // 60 FPS UI-анимации (0% CPU в покое, активны только во время переходов и воспроизведения)
    pub anim_vol_pop: f32,
    pub anim_timeline_hover: f32,
    pub anim_lyrics_open: f32,
    pub anim_lyrics_cover_hover: f32,
    pub anim_lyrics_seek_hover: f32,
    pub anim_sidebar_w: f32,
    pub anim_smooth_pos: f32,
    pub anim_lyrics_scroll_y: f32,
    pub anim_lyrics_active_f: f32,
    pub anim_lyrics_initialized: bool,
    pub anim_account_pop: f32,
    pub anim_eq_pop: f32,
    pub anim_eq_enabled: f32,
    pub anim_lyrics_has_text: f32,
    pub anim_track_menu_pop: f32,
    pub anim_track_panel: f32,
    pub anim_queue_fs: f32,
    pub anim_page_fade: f32,
    pub anim_player_bg: [f32; 3],
    pub anim_player_bg_target: [f32; 3],
    pub anim_player_bg_init: bool,
    /// Тултип иконки свёрнутого сайдбара: `(label, y_px)` (рисуется вне `overflow_hidden`).
    pub sidebar_tooltip: Option<(&'static str, f32)>,
    /// Отложенный пропуск трека после дизлайка (иконка + тост на ~1.1с, как в 5.84.1).
    pub pending_dislike: Option<(String, Instant)>,
    pub notification: Option<AppNotification>,
    pub anim_toast: f32,
    /// Плавная прокрутка горизонтальных полок (`id -> (current_x, target_x)`).
    pub shelf_scroll_anims: std::cell::RefCell<HashMap<String, (f32, f32)>>,
    /// Плавное увеличение обложки «Подборки музыки» (`transform: scale(1.05)` при наведении).
    pub anim_mix_scales: HashMap<String, f32>,
    /// Плавный hover-оверлей обычных карточек альбомов/плейлистов/артистов.
    pub anim_card_hovers: HashMap<String, f32>,
    anim_last_frame: Instant,
    ui_anim_armed: std::rc::Rc<std::cell::Cell<bool>>,
    pub like_pop_until: Option<Instant>,
    pub seek_bar_bounds: std::rc::Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    pub volume_bar_bounds: std::rc::Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    pub status_toast: Option<(SharedString, Instant)>,

    // Каналы
    tx: Sender<AppMsg>,
    rx: Receiver<AppMsg>,
    wake: Arc<AtomicBool>,
    loaded_for_uid: String,
    last_metrics_at: Instant,
    last_player_poll: Instant,
}

impl YandexMusicApp {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut config = Config::load();
        if config.token.is_none() {
            if let Some((tok, refr)) = secret::try_import_existing_token() {
                config.token = Some(tok);
                config.refresh_token = refr;
                config.save();
            }
        }

        QUALITY.store(config.quality, Ordering::Relaxed);
        yamusic_core::api::set_lang(&config.lang);

        let (tx, rx) = mpsc::channel();
        let wake = Arc::new(AtomicBool::new(true));

        let wake_player = wake.clone();
        let player = Player::spawn(Arc::new(move || {
            wake_player.store(true, Ordering::Release);
        }));
        crate::media_keys::spawn(player.clone());
        let discord_rpc = crate::discord_rpc::DiscordRpc::spawn();
        let tray = crate::tray::Tray::spawn(player.clone());
        if config.discord_app_id.trim().is_empty() {
            config.discord_app_id = crate::discord_rpc::DEFAULT_APP_ID.to_string();
            config.discord_enabled = true;
            config.save();
        }

        let wake_covers = wake.clone();
        let covers = CoverCache::new(move || {
            wake_covers.store(true, Ordering::Release);
        });

        player.send(Cmd::Volume(config.volume));
        player.send(Cmd::Loudness(if config.log_volume {
            Loudness::Decibels
        } else {
            Loudness::Square
        }));
        player.eq.set(config.eq_on, config.eq_preamp, &config.eq_gains);
        player.send(Cmd::AllowExplicit(config.allow_explicit));
        if config.crossfade_secs > 0 {
            player.send(Cmd::Crossfade(config.crossfade()));
        }

        let mut api = None;
        if let Some(tok) = config.token.clone() {
            api = Some(Arc::new(Api::new(&tok)));
            player.send(Cmd::Login(tok));
        }

        let state = player.state();
        let now = Instant::now();
        let mod_settings = ModSettings::load();
        crate::media_keys::set_enabled(mod_settings.global_shortcuts_enabled);
        crate::tray::Tray::set_prevent_display_sleep(mod_settings.prevent_display_sleep);
        let init_page = match mod_settings.startup_page.as_str() {
            "/search" => Page::Search,
            "/non-music" => Page::NonMusic,
            "/collection" => Page::Collection,
            _ => Page::Home,
        };
        let wake_vibe = wake.clone();
        let vibe_worker = vibe::Vibe::spawn(mod_settings.clone(), move || {
            wake_vibe.store(true, Ordering::Release);
        });
        let init_volume = config.volume;
        let init_log_volume = config.log_volume;
        vibe_worker.send(vibe::Msg::Volume {
            volume: init_volume,
            log_volume: init_log_volume,
        });
        let init_mounted = api.is_some() && !mod_settings.disable_rendering;
        if init_mounted {
            vibe_worker.send(vibe::Msg::Mount(true));
        }

        let init_eq_enabled = if config.eq_on { 1.0 } else { 0.0 };
        let mut app = Self {
            focus_handle: cx.focus_handle(),
            main_scroll: ScrollHandle::new(),
            drawer_scroll: ScrollHandle::new(),
            pins_scroll: ScrollHandle::new(),
            shelf_scrolls: std::cell::RefCell::new(HashMap::new()),
            user_avatar: None,
            account_phone: None,
            account_unconfirmed: false,
            bar_below: None,
            collection_hue: None,
            hovered_card: None,
            hovered_mix_card: None,
            hovered_shelf: None,
            hovered_track_row: None,
            hovered_scrollbar: None,
            hovered_player_btn: None,
            scrollbar_drag: None,
            eq_presets_scroll: ScrollHandle::new(),
            tracks_played_in_session: 0,
            last_scroll_y: 0.0,
            scrollbar_active_until: None,
            anim_scrollbar_alpha: 0.0,
            liked_entities: std::collections::HashSet::new(),
            downloading_track_id: None,
            row_menu_track: None,
            entity_menu: None,
            likes_filter: String::new(),
            likes_sort: 0,
            artist_show_all_popular: false,
            history_day_tab: 0,
            player,
            config,
            api,
            covers,
            state,
            metrics: metrics::sample(),
            page: init_page,
            back_stack: Vec::new(),
            forward_stack: Vec::new(),
            viewport_width: 1280.0,
            // Узкий 72px сайдбар по умолчанию — 1-в-1 как на скриншоте 5.84.1!
            sidebar_collapsed: true,
            search_tab: SearchTab::Popular,
            drawer: RightDrawer::None,
            fullscreen_vibe: false,
            lyrics_fullscreen: false,
            fullscreen_lyrics_shown: false,
            eq_modal_open: false,
            wave_settings_open: false,
            account_menu_open: false,
            settings_subpage: SettingsSubpage::Root,
            settings_open_dropdown: None,
            settings_dragging_slider: None,
            settings_slider_bounds: std::array::from_fn(|_| {
                std::rc::Rc::new(std::cell::Cell::new(None))
            }),
            input_focus: InputFocus::None,
            search_query: String::new(),
            token_input: String::new(),
            auth_flow: AuthFlow::Idle,
            pins: Vec::new(),
            home_skeleton: None,
            home_tab: 0,
            home_loading: false,
            nonmusic_skeleton: None,
            nonmusic_tab: 0,
            nonmusic_loading: false,
            search_skeleton: None,
            search_skeleton_loading: false,
            search_history_items: Vec::new(),
            search_history_loading: false,
            search_history_loaded: false,
            collection_skeleton: None,
            collection_skeleton_loading: false,
            landing_blocks: HashMap::new(),
            home_landing: None,
            wave_groups: Vec::new(),
            selected_wave_seeds: Vec::new(),
            likes_count: 0,
            collection: None,
            collection_loading: false,
            likes_tracks: Vec::new(),
            likes_loading: false,
            active_playlist: None,
            active_playlist_loading: false,
            active_album: None,
            active_album_loading: false,
            active_artist: None,
            active_artist_loading: false,
            familiar_artist_id: String::new(),
            familiar_collection_tracks: Vec::new(),
            familiar_wave_tracks: Vec::new(),
            familiar_tab: 0,
            familiar_loading: false,
            familiar_error: None,
            history_days: Vec::new(),
            history_loading: false,
            search_results: None,
            search_loading: false,
            last_searched_query: String::new(),
            concerts: None,
            concerts_loading: false,
            lyrics_track_id: None,
            lyrics_data: None,
            lyrics_loading: false,
            lyrics_error: None,
            lyrics_scroll: ScrollHandle::new(),
            lyrics_last_active: std::cell::Cell::new(None),
            lyrics_seek_bounds: std::rc::Rc::new(std::cell::Cell::new(None)),
            lyrics_seeking: None,
            lyrics_cover_hovered: false,
            lyrics_seek_hovered: false,
            eq_dragging_band: None,
            eq_dragging_preamp: false,
            eq_band_bounds: std::array::from_fn(|_| std::rc::Rc::new(std::cell::Cell::new(None))),
            eq_preamp_bounds: std::rc::Rc::new(std::cell::Cell::new(None)),
            mod_settings,
            vibe: vibe_worker,
            discord_rpc,
            tray,
            last_rpc_key: None,
            last_tray_tip: String::new(),
            vibe_frame: None,
            vibe_actual_fps: 0,
            vibe_fps_frames: 0,
            vibe_fps_since: now,
            vibe_vsync_armed: std::rc::Rc::new(std::cell::Cell::new(false)),
            pending_drop_vibe: Vec::new(),
            vibe_mounted: init_mounted,
            last_vibe_focused: None,
            last_vibe_playing: None,
            last_vibe_track_key: None,
            last_vibe_volume: init_volume,
            seeking_progress: None,
            seek_hover_frac: None,
            timeline_slider_hovered: false,
            last_bar_click_at: None,
            dragging_volume: false,
            volume_btn_hovered: false,
            volume_pop_hovered: false,
            volume_popover_open: false,
            player_bar_hovered: false,
            player_controls_zones: 0,
            player_cover_hovered: false,
            vol_slider_hovered: false,
            track_menu_open: false,
            track_menu_submenu: None,
            track_info_track: None,
            track_info_album: None,
            track_info_similar: Vec::new(),
            track_info_loading: false,
            track_info_scroll: ScrollHandle::new(),
            user_playlists: Vec::new(),
            user_playlists_loading: false,
            queue_fullscreen: false,
            queue_scroll: ScrollHandle::new(),
            active_trailer: None,
            anim_vol_pop: 0.0,
            anim_timeline_hover: 0.0,
            anim_lyrics_open: 0.0,
            anim_lyrics_cover_hover: 0.0,
            anim_lyrics_seek_hover: 0.0,
            anim_sidebar_w: theme::SIDEBAR_COLLAPSED,
            anim_smooth_pos: 0.0,
            anim_lyrics_scroll_y: 0.0,
            anim_lyrics_active_f: 0.0,
            anim_lyrics_initialized: false,
            anim_account_pop: 0.0,
            anim_eq_pop: 0.0,
            anim_eq_enabled: init_eq_enabled,
            anim_lyrics_has_text: 1.0,
            anim_track_menu_pop: 0.0,
            anim_track_panel: 0.0,
            anim_queue_fs: 0.0,
            anim_page_fade: 1.0,
            anim_player_bg: [26.0, 26.0, 26.0],
            anim_player_bg_target: [26.0, 26.0, 26.0],
            anim_player_bg_init: false,
            sidebar_tooltip: None,
            pending_dislike: None,
            notification: None,
            anim_toast: 0.0,
            shelf_scroll_anims: std::cell::RefCell::new(HashMap::new()),
            anim_mix_scales: HashMap::new(),
            anim_card_hovers: HashMap::new(),
            anim_last_frame: now,
            ui_anim_armed: std::rc::Rc::new(std::cell::Cell::new(false)),
            like_pop_until: None,
            seek_bar_bounds: std::rc::Rc::new(std::cell::Cell::new(None)),
            volume_bar_bounds: std::rc::Rc::new(std::cell::Cell::new(None)),
            status_toast: None,
            tx,
            rx,
            wake,
            loaded_for_uid: String::new(),
            last_metrics_at: now,
            last_player_poll: now,
        };

        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(80))
                    .await;
                let keep_going = this
                    .update(cx, |app, cx| {
                        app.tick(cx);
                    })
                    .is_ok();
                if !keep_going {
                    break;
                }
            }
        })
        .detach();

        if app.api.is_some() {
            app.load_home();
        }
        app
    }

    fn tick(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();

        let wake_fired = self.wake.swap(false, Ordering::AcqRel);
        let mut dirty = wake_fired;

        while let Ok(msg) = self.rx.try_recv() {
            self.handle_msg(msg);
            dirty = true;
        }

        let poll_interval = if self.state.playing {
            Duration::from_millis(140)
        } else {
            Duration::from_millis(350)
        };
        if wake_fired || now.duration_since(self.last_player_poll) >= poll_interval {
            self.last_player_poll = now;
            let prev_pos = self.state.position;
            let prev_playing = self.state.playing;
            let prev_track_id = self.state.track.as_ref().map(|t| t.id.clone());
            let prev_status = self.state.status.clone();
            self.state = self.player.state();

            if self.state.status == Status::Ready
                && !self.state.uid.is_empty()
                && self.loaded_for_uid != self.state.uid
            {
                self.loaded_for_uid = self.state.uid.clone();
                if self.home_skeleton.is_none() && !self.home_loading {
                    self.load_home();
                }
                dirty = true;
            }

            let new_track_id = self.state.track.as_ref().map(|t| t.id.clone());
            if new_track_id != prev_track_id {
                if prev_track_id.is_some() && new_track_id.is_some() {
                    self.tracks_played_in_session = self.tracks_played_in_session.saturating_add(1);
                }
                self.lyrics_last_active.set(None);
                self.anim_lyrics_initialized = false;
                self.anim_smooth_pos = self.state.position;
                if self.drawer == RightDrawer::Lyrics
                    || self.fullscreen_vibe
                    || self.lyrics_fullscreen
                {
                    self.load_current_lyrics();
                }
                dirty = true;
            }

            if (self.state.position - prev_pos).abs() > 0.04
                || self.state.playing != prev_playing
                || self.state.status != prev_status
            {
                dirty = true;
            }
        }

        // Синхронизация фонового воркера «Моей волны» 5.84.1 (0% CPU вне Главной/полноэкранного режима)
        let want_mounted = self.api.is_some()
            && !self.mod_settings.disable_rendering
            && !self.lyrics_fullscreen
            && !self.queue_fullscreen
            && (self.page == Page::Home || self.fullscreen_vibe);
        if want_mounted != self.vibe_mounted {
            self.vibe_mounted = want_mounted;
            self.vibe.send(vibe::Msg::Mount(want_mounted));
            if !want_mounted {
                if let Some(old) = self.vibe_frame.take() {
                    self.pending_drop_vibe.push(old.image);
                }
            }
            dirty = true;
        }

        if (self.state.volume - self.last_vibe_volume).abs() > 0.01 {
            self.last_vibe_volume = self.state.volume;
            self.vibe.send(vibe::Msg::Volume {
                volume: self.state.volume,
                log_volume: self.config.log_volume,
            });
        }

        // Обновляем Discord Rich Presence и подсказку в системном трее Windows
        self.sync_discord_and_tray();

        // Шаг активного трейлера (12.5 с отрывка с первой трети трека)
        if let Some(trailer) = self.active_trailer.as_mut() {
            if let Some(cur_id) = self.state.track.as_ref().map(|t| t.id.clone()) {
                match trailer.tick(&cur_id, &self.state, now) {
                    yamusic_core::player::trailer::Tick::Wait => {}
                    yamusic_core::player::trailer::Tick::Seek(from) => {
                        self.player.seek(from);
                    }
                    yamusic_core::player::trailer::Tick::Next => {
                        self.player.send(Cmd::Next);
                    }
                    yamusic_core::player::trailer::Tick::Done { pause } => {
                        if pause {
                            self.player.send(Cmd::Pause);
                        }
                        self.active_trailer = None;
                    }
                }
            }
        }

        let vibe_should_play = self.state.playing
            && (self.mod_settings.play_on_any_entity
                || matches!(self.state.source, Source::Wave | Source::Seed { .. }));
        let cur_track_key = self.state.track.as_ref().map(|t| (t.id.clone(), t.color));
        if self.last_vibe_playing != Some(vibe_should_play)
            || (vibe_should_play && cur_track_key != self.last_vibe_track_key)
        {
            self.last_vibe_playing = Some(vibe_should_play);
            self.last_vibe_track_key = cur_track_key;
            if vibe_should_play {
                let (hue, energy) = match self.state.track.as_ref() {
                    Some(t) => {
                        let h = t
                            .mood
                            .map(|m| f64::from(m.hue))
                            .or_else(|| t.color.map(vibe::rgb_to_vibe_hue));
                        let e = t.mood.map(|m| f64::from(m.energy));
                        (h, e)
                    }
                    None => (None, None),
                };
                self.vibe.send(vibe::Msg::Play { hue, energy });
            } else {
                self.vibe.send(vibe::Msg::Idle);
            }
        }

        if now.duration_since(self.last_metrics_at) >= Duration::from_millis(1500) {
            self.metrics = metrics::sample();
            self.last_metrics_at = now;
            if self.page == Page::Settings {
                dirty = true;
            }
        }

        if let Some(until) = self.like_pop_until {
            if now >= until {
                self.like_pop_until = None;
                dirty = true;
            }
        }

        if let Some(until) = self.scrollbar_active_until {
            if now >= until {
                self.scrollbar_active_until = None;
                dirty = true;
            }
        }

        if let Some((_, ts)) = &self.status_toast {
            if now.duration_since(*ts) > Duration::from_secs(4) {
                self.status_toast = None;
                dirty = true;
            }
        }

        if let Some((ref tid, skip_at)) = self.pending_dislike {
            if now >= skip_at {
                let same_track = self.state.track.as_ref().is_some_and(|t| &t.id == tid);
                self.pending_dislike = None;
                if same_track {
                    self.player.send(Cmd::Next);
                }
                dirty = true;
            }
        }

        if let Some(ref notif) = self.notification {
            if now.duration_since(notif.created_at) > Duration::from_millis(3500) {
                self.notification = None;
                dirty = true;
            }
        }

        if dirty {
            cx.notify();
        }
    }

    fn handle_msg(&mut self, msg: AppMsg) {
        match msg {
            AppMsg::HomeSkeletonLoaded {
                skeleton,
                landing,
                wave_groups,
                pins,
                likes_count,
                avatar,
                collection_hue,
                account_phone,
                account_unconfirmed,
                bar_below,
            } => {
                self.home_loading = false;
                if let Some(sk) = skeleton {
                    self.home_tab = sk.selected;
                    let tab_blocks = Self::blocks_for_tab(&sk, self.home_tab);
                    self.home_skeleton = Some(sk);
                    self.fetch_missing_blocks(tab_blocks);
                }
                if landing.is_some() {
                    self.home_landing = landing;
                }
                if !wave_groups.is_empty() {
                    self.wave_groups = wave_groups;
                }
                if avatar.is_some() {
                    self.user_avatar = avatar;
                }
                if account_phone.is_some() {
                    self.account_phone = account_phone;
                }
                self.account_unconfirmed = account_unconfirmed;
                self.bar_below = bar_below;
                if let Some(ch) = collection_hue {
                    self.collection_hue = Some(ch);
                    self.vibe.send(vibe::Msg::CollectionHue(ch));
                }
                self.pins = pins;
                self.likes_count = likes_count;
            }
            AppMsg::NonMusicSkeletonLoaded(skeleton) => {
                self.nonmusic_loading = false;
                if let Some(sk) = skeleton {
                    self.nonmusic_tab = sk.selected;
                    let tab_blocks = Self::blocks_for_tab(&sk, self.nonmusic_tab);
                    self.nonmusic_skeleton = Some(sk);
                    self.fetch_missing_blocks(tab_blocks);
                }
            }
            AppMsg::SearchSkeletonLoaded(skeleton) => {
                self.search_skeleton_loading = false;
                if let Some(sk) = skeleton {
                    let tab_blocks = Self::blocks_for_tab(&sk, 0);
                    self.search_skeleton = Some(sk);
                    self.fetch_missing_blocks(tab_blocks);
                }
            }
            AppMsg::CollectionSkeletonLoaded(skeleton) => {
                self.collection_skeleton_loading = false;
                if let Some(sk) = skeleton {
                    let tab_blocks = Self::blocks_for_tab(&sk, 0);
                    self.collection_skeleton = Some(sk);
                    self.fetch_missing_blocks(tab_blocks);
                }
            }
            AppMsg::LandingBlockLoaded { uri, block } => {
                self.landing_blocks.insert(uri, block);
            }
            AppMsg::ConcertsLoaded(block) => {
                self.concerts_loading = false;
                if block.is_some() {
                    self.concerts = block;
                }
            }
            AppMsg::CollectionLoaded(res) => {
                self.collection_loading = false;
                if let Ok(col) = res {
                    self.likes_count = col.likes_count;
                    for (_, pls) in col.playlist_tabs.iter() {
                        for p in pls {
                            self.liked_entities
                                .insert(format!("playlist:{}:{}", p.uid, p.kind));
                        }
                    }
                    for (_, albs) in col.album_tabs.iter() {
                        for a in albs {
                            self.liked_entities.insert(format!("album:{}", a.id));
                        }
                    }
                    self.collection = Some(col);
                }
            }
            AppMsg::LikesLoaded(res) => {
                self.likes_loading = false;
                if let Ok(tracks) = res {
                    self.likes_count = tracks.len() as u64;
                    self.likes_tracks = tracks;
                }
            }
            AppMsg::PlaylistLoaded { uid, kind, res } => {
                if self.page == (Page::Playlist { uid, kind }) {
                    self.active_playlist_loading = false;
                    if let Ok(data) = res {
                        self.active_playlist = Some(data);
                    }
                }
            }
            AppMsg::AlbumLoaded { id, res } => {
                if self.page == (Page::Album { id }) {
                    self.active_album_loading = false;
                    if let Ok(data) = res {
                        self.active_album = Some(data);
                    }
                }
            }
            AppMsg::ArtistLoaded { id, res } => {
                if self.page == (Page::Artist { id }) {
                    self.active_artist_loading = false;
                    if let Ok(data) = *res {
                        self.active_artist = Some(data);
                    }
                }
            }
            AppMsg::FamiliarLoaded { id, res } => {
                if self.familiar_artist_id == id {
                    self.familiar_loading = false;
                    match res {
                        Ok((col, wave)) => {
                            if col.is_empty() && !wave.is_empty() {
                                self.familiar_tab = 1;
                            } else {
                                self.familiar_tab = 0;
                            }
                            self.familiar_collection_tracks = col;
                            self.familiar_wave_tracks = wave;
                            self.familiar_error = None;
                        }
                        Err(e) => {
                            self.familiar_collection_tracks.clear();
                            self.familiar_wave_tracks.clear();
                            self.familiar_error = Some(e);
                        }
                    }
                }
            }
            AppMsg::HistoryLoaded(res) => {
                self.history_loading = false;
                if let Ok(days) = res {
                    self.history_days = days;
                }
            }
            AppMsg::SearchLoaded { query, res } => {
                if query == self.last_searched_query {
                    self.search_loading = false;
                    if let Ok(s) = res {
                        self.search_results = Some(s);
                    }
                }
            }
            AppMsg::SearchHistoryLoaded(res) => {
                self.search_history_loading = false;
                self.search_history_loaded = true;
                if let Ok(items) = res {
                    self.search_history_items = items;
                }
            }
            AppMsg::SearchHistoryCleared(res) => match res {
                Ok(()) => {
                    self.search_history_items.clear();
                    self.toast("История поиска очищена");
                }
                Err(e) => self.toast(format!("Не удалось очистить историю: {e}")),
            },
            AppMsg::LyricsLoaded { track_id, res } => {
                if self.lyrics_track_id.as_deref() == Some(track_id.as_str()) {
                    self.lyrics_loading = false;
                    match res {
                        Ok(l) => {
                            self.lyrics_data = Some(l);
                            self.lyrics_error = None;
                            self.lyrics_last_active.set(None);
                            self.anim_lyrics_initialized = false;
                        }
                        Err(e) => {
                            self.lyrics_data = None;
                            self.lyrics_error = Some(e);
                        }
                    }
                }
            }
            AppMsg::DownloadDone {
                track_id,
                title,
                res,
            } => {
                if self.downloading_track_id.as_deref() == Some(track_id.as_str()) {
                    self.downloading_track_id = None;
                }
                match res {
                    Ok(fname) => self.toast(format!("Сохранено: {fname}")),
                    Err(e) => self.toast(format!("Ошибка скачивания «{title}»: {e}")),
                }
            }
            AppMsg::TrackInfoLoaded {
                track_id,
                album,
                similar,
            } => {
                if self
                    .track_info_track
                    .as_ref()
                    .is_some_and(|t| t.id == track_id)
                {
                    self.track_info_loading = false;
                    if album.is_some() {
                        self.track_info_album = album;
                    }
                    self.track_info_similar = similar;
                }
            }
            AppMsg::UserPlaylistsLoaded(res) => {
                self.user_playlists_loading = false;
                if let Ok(list) = res {
                    self.user_playlists = list;
                }
            }
            AppMsg::AddToPlaylistDone {
                playlist_title,
                res,
            } => match res {
                Ok(()) => self.toast(format!("Добавлено в «{playlist_title}»")),
                Err(e) => self.toast(format!("Не удалось добавить: {e}")),
            },
            AppMsg::TrailerLoaded { title, res } => match res {
                Ok(tracks) if !tracks.is_empty() => {
                    let ids: Vec<String> = tracks.iter().map(|t| t.id.clone()).collect();
                    self.active_trailer = Some(yamusic_core::player::trailer::Trailer::new(ids));
                    self.player.send(Cmd::PlayList {
                        source: Source::List {
                            kind: ListKind::Playlist,
                            id: format!("trailer:{title}"),
                            title: format!("Трейлер: {title}"),
                        },
                        tracks,
                        start: 0,
                        after: After::Loop,
                    });
                }
                Ok(_) => self.toast("Трейлер недоступен"),
                Err(e) => self.toast(format!("Трейлер: {e}")),
            },
            AppMsg::PinsLoaded(pins) => {
                self.pins = pins;
            }
            AppMsg::EntityLiked { target, liked, res } => match res {
                Ok(()) => {
                    if liked {
                        self.liked_entities.insert(target);
                        self.toast("Добавлено в коллекцию");
                    } else {
                        self.liked_entities.remove(&target);
                        self.toast("Удалено из коллекции");
                    }
                }
                Err(e) => {
                    if liked {
                        self.liked_entities.remove(&target);
                    } else {
                        self.liked_entities.insert(target);
                    }
                    self.toast(format!("Не удалось обновить лайк: {e}"));
                }
            },
            AppMsg::TargetTracksLoaded {
                kind,
                id,
                title,
                tracks,
            } => {
                if tracks.is_empty() {
                    self.toast("Нет доступных треков");
                } else {
                    self.active_trailer = None;
                    self.player.send(Cmd::PlayList {
                        source: Source::List { kind, id, title },
                        tracks,
                        start: 0,
                        after: After::Loop,
                    });
                }
            }
            AppMsg::DeviceCodeReady(res) => match res {
                Ok(code) => {
                    let dc = code.device_code.clone();
                    let interval = code.interval;
                    let expires = code.expires_in;
                    self.auth_flow = AuthFlow::WaitingCode { code };
                    let tx = self.tx.clone();
                    let wake = self.wake.clone();
                    std::thread::spawn(move || {
                        let deadline = Instant::now() + Duration::from_secs(expires);
                        while Instant::now() < deadline {
                            std::thread::sleep(Duration::from_secs(interval.max(3)));
                            match auth::poll(&dc) {
                                Poll::Pending => continue,
                                Poll::Done(tok) => {
                                    let _ = tx.send(AppMsg::DevicePollDone(Ok(tok)));
                                    wake.store(true, Ordering::Release);
                                    return;
                                }
                                Poll::Failed(err) => {
                                    let _ = tx.send(AppMsg::DevicePollDone(Err(err)));
                                    wake.store(true, Ordering::Release);
                                    return;
                                }
                            }
                        }
                        let _ = tx.send(AppMsg::DevicePollDone(Err("Время действия кода истекло".into())));
                        wake.store(true, Ordering::Release);
                    });
                }
                Err(e) => self.auth_flow = AuthFlow::Error(e),
            },
            AppMsg::DevicePollDone(res) => match res {
                Ok(tok) => {
                    self.auth_flow = AuthFlow::Idle;
                    self.complete_login(tok.access, tok.refresh, tok.expires_in);
                }
                Err(e) => self.auth_flow = AuthFlow::Error(e),
            },
        }
    }

    fn blocks_for_tab(sk: &Skeleton, tab: usize) -> Vec<(String, String)> {
        let mut out = Vec::new();
        for b in &sk.head {
            if let Some(uri) = &b.uri {
                out.push((b.kind.clone(), uri.clone()));
            }
        }
        if let Some(t) = sk.tabs.get(tab.min(sk.tabs.len().saturating_sub(1))) {
            for b in &t.blocks {
                if let Some(uri) = &b.uri {
                    out.push((b.kind.clone(), uri.clone()));
                }
            }
        }
        out
    }

    fn fetch_missing_blocks(&self, blocks: Vec<(String, String)>) {
        let Some(api) = self.api.clone() else { return };
        let missing: Vec<(String, String)> = blocks
            .into_iter()
            .filter(|(_, uri)| !self.landing_blocks.contains_key(uri))
            .take(18)
            .collect();
        if missing.is_empty() {
            return;
        }
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        std::thread::spawn(move || {
            for (kind, uri) in missing {
                if let Ok(v) = api.get_raw(&uri) {
                    let block = parse_block(&kind, &v);
                    let _ = tx.send(AppMsg::LandingBlockLoaded { uri, block });
                    wake.store(true, Ordering::Release);
                }
            }
        });
    }

    pub fn select_home_tab(&mut self, idx: usize) {
        self.home_tab = idx;
        if let Some(sk) = self.home_skeleton.as_ref() {
            let blocks = Self::blocks_for_tab(sk, idx);
            self.fetch_missing_blocks(blocks);
        }
    }

    pub fn select_nonmusic_tab(&mut self, idx: usize) {
        self.nonmusic_tab = idx;
        if let Some(sk) = self.nonmusic_skeleton.as_ref() {
            let blocks = Self::blocks_for_tab(sk, idx);
            self.fetch_missing_blocks(blocks);
        }
    }

    pub fn toast(&mut self, msg: impl Into<SharedString>) {
        let text: SharedString = msg.into();
        let text_str = text.to_string();
        let icon_name = if text_str.contains("Закрепл") || text_str.contains("Открепл") {
            "pin_xxs"
        } else if text_str.contains("Сохранено") || text_str.contains("Скачив") {
            "download_xxs"
        } else if text_str.contains("Ссылка") || text_str.contains("Скопиров") {
            "link_xxs"
        } else {
            "check_xxs"
        };
        self.notification = Some(AppNotification {
            icon: ToastIcon::Icon {
                name: icon_name,
                dimmed: false,
            },
            prefix: text_str,
            highlight: None,
            suffix: String::new(),
            link_label: None,
            link_page: None,
            created_at: Instant::now(),
        });
        self.anim_toast = 0.0;
        self.status_toast = None;
    }

    pub fn notify_track_like(&mut self, trk: &Track, added: bool) {
        self.notification = Some(AppNotification {
            icon: ToastIcon::Cover(trk.cover_url(100)),
            prefix: "Трек ".into(),
            highlight: Some(trk.title.clone()),
            suffix: if added {
                " добавлен в плейлист ".into()
            } else {
                " удален из плейлиста ".into()
            },
            link_label: Some("«Мне нравится»".into()),
            link_page: Some(Page::Likes),
            created_at: Instant::now(),
        });
        self.anim_toast = 0.0;
    }

    pub fn notify_track_dislike(&mut self, trk: &Track, disliked: bool) {
        self.notification = Some(AppNotification {
            icon: ToastIcon::Cover(trk.cover_url(100)),
            prefix: if disliked {
                "Трек больше не будет появляться в ваших рекомендациях".into()
            } else {
                "Теперь трек сможет появляться в ваших рекомендациях".into()
            },
            highlight: None,
            suffix: String::new(),
            link_label: None,
            link_page: None,
            created_at: Instant::now(),
        });
        self.anim_toast = 0.0;
    }

    pub fn complete_login(
        &mut self,
        access: String,
        refresh: Option<String>,
        expires_in: Option<u64>,
    ) {
        self.config.token = Some(access.clone());
        self.config.refresh_token = refresh;
        self.config.token_expires =
            expires_in.map(|s| yamusic_core::config::now_secs().saturating_add(s));
        self.config.save();

        self.api = Some(Arc::new(Api::new(&access)));
        self.player.send(Cmd::Login(access));
        self.input_focus = InputFocus::None;
        self.token_input.clear();
        self.page = Page::Home;
        self.load_home();
        self.toast("Вход выполнен");
    }

    pub fn logout(&mut self) {
        self.player.send(Cmd::Logout);
        self.config.forget_token();
        self.config.forget_refresh();
        self.config.save();
        self.api = None;
        self.loaded_for_uid.clear();
        self.home_skeleton = None;
        self.home_landing = None;
        self.search_skeleton = None;
        self.search_history_items.clear();
        self.search_history_loaded = false;
        self.collection_skeleton = None;
        self.user_avatar = None;
        self.account_phone = None;
        self.account_unconfirmed = false;
        self.bar_below = None;
        self.landing_blocks.clear();
        self.collection = None;
        self.pins.clear();
        self.liked_entities.clear();
        self.likes_tracks.clear();
        self.auth_flow = AuthFlow::Idle;
        self.fullscreen_vibe = false;
        self.drawer = RightDrawer::None;
        self.toast("Вы вышли из аккаунта");
    }

    pub fn start_device_auth(&mut self) {
        self.auth_flow = AuthFlow::RequestingCode;
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        let host = std::env::var("COMPUTERNAME").ok();
        std::thread::spawn(move || {
            let res = auth::device_code("Яндекс Музыка GPUI", host.as_deref());
            let _ = tx.send(AppMsg::DeviceCodeReady(res));
            wake.store(true, Ordering::Release);
        });
    }

    pub fn navigate(&mut self, target: Page) {
        if target == Page::Settings {
            self.settings_subpage = SettingsSubpage::Root;
        }
        if self.page == target {
            return;
        }
        self.back_stack.push(self.page.clone());
        if self.back_stack.len() > 24 {
            self.back_stack.remove(0);
        }
        self.forward_stack.clear();
        self.page = target.clone();
        self.lyrics_fullscreen = false;
        self.queue_fullscreen = false;
        self.anim_page_fade = 0.0;
        self.covers.cancel_page();
        self.main_scroll.set_offset(gpui::point(px(0.0), px(0.0)));
        self.last_scroll_y = 0.0;
        self.scrollbar_active_until = None;
        self.anim_scrollbar_alpha = 0.0;
        self.entity_menu = None;
        self.likes_filter.clear();
        self.artist_show_all_popular = false;
        self.history_day_tab = 0;
        if target != Page::Search {
            self.input_focus = InputFocus::None;
        }
        self.ensure_page_data(&target);
    }

    pub fn entity_share_url(target: &str) -> Option<String> {
        if target == "likes" {
            return Some("https://music.yandex.ru/collection/likes".to_string());
        }
        let parts: Vec<&str> = target.split(':').collect();
        match parts.as_slice() {
            ["album", id] => Some(format!("https://music.yandex.ru/album/{id}")),
            ["artist", id] => Some(format!("https://music.yandex.ru/artist/{id}")),
            ["playlist", uid, kind] => {
                Some(format!("https://music.yandex.ru/users/{uid}/playlists/{kind}"))
            }
            _ => None,
        }
    }

    pub fn copy_entity_link(&mut self, target: &str, cx: &mut Context<Self>) {
        if let Some(url) = Self::entity_share_url(target) {
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(url));
            self.toast("Ссылка скопирована");
        }
    }

    pub fn start_wave_for_target(&mut self, target: &str, title: &str) {
        let parts: Vec<&str> = target.split(':').collect();
        match parts.as_slice() {
            ["artist", id] => {
                self.start_wave_station(
                    format!("artist:{id}"),
                    "Волна по исполнителю".into(),
                    title.to_string(),
                );
            }
            ["album", id] => {
                self.start_wave_station(
                    format!("album:{id}"),
                    "Волна по альбому".into(),
                    title.to_string(),
                );
            }
            ["playlist", uid, kind] => {
                self.start_wave_station(
                    format!("playlist:{uid}_{kind}"),
                    "Волна по плейлисту".into(),
                    title.to_string(),
                );
            }
            _ => {
                self.start_wave_station(
                    "user:onyourwave".into(),
                    "Моя волна".into(),
                    title.to_string(),
                );
            }
        }
    }

    pub fn play_tracks_shuffled(
        &mut self,
        kind: ListKind,
        id: String,
        title: String,
        mut tracks: Vec<Track>,
    ) {
        if tracks.is_empty() {
            return;
        }
        let mut seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0x9e37_79b9_7f4a_7c15u64, |d| d.as_nanos() as u64)
            | 1;
        for i in (1..tracks.len()).rev() {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let j = (seed as usize) % (i + 1);
            tracks.swap(i, j);
        }
        self.play_tracks(kind, id, title, tracks, 0);
    }

    /// Открыть внешнюю ссылку в системном браузере без мелькания окна консоли.
    pub fn open_external_url(&self, url: &str) {
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            let _ = std::process::Command::new("cmd")
                .args(["/C", "start", "", url])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = std::process::Command::new("xdg-open").arg(url).spawn();
        }
    }

    pub fn go_back(&mut self) {
        if let Some(prev) = self.back_stack.pop() {
            self.forward_stack.push(self.page.clone());
            if self.forward_stack.len() > 24 {
                self.forward_stack.remove(0);
            }
            self.page = prev.clone();
            self.anim_page_fade = 0.0;
            self.covers.cancel_page();
            self.main_scroll.set_offset(gpui::point(px(0.0), px(0.0)));
            self.ensure_page_data(&prev);
        }
    }

    pub fn go_forward(&mut self) {
        if let Some(next) = self.forward_stack.pop() {
            self.back_stack.push(self.page.clone());
            if self.back_stack.len() > 24 {
                self.back_stack.remove(0);
            }
            self.page = next.clone();
            self.anim_page_fade = 0.0;
            self.covers.cancel_page();
            self.main_scroll.set_offset(gpui::point(px(0.0), px(0.0)));
            self.ensure_page_data(&next);
        }
    }

    pub fn open_target(&mut self, target: &str) {
        if target == "likes" {
            self.navigate(Page::Likes);
            return;
        }
        if target == "history" {
            self.navigate(Page::History);
            return;
        }
        if let Some(station) = target.strip_prefix("station:") {
            self.player.send(Cmd::Wave(Source::Seed {
                station: station.to_string(),
                header: "Моя волна".into(),
                title: station.to_string(),
            }));
            return;
        }
        let parts: Vec<&str> = target.split(':').collect();
        match parts.as_slice() {
            ["album", id] => self.navigate(Page::Album {
                id: (*id).to_string(),
            }),
            ["artist", id] => self.navigate(Page::Artist {
                id: (*id).to_string(),
            }),
            ["playlist", uid, kind]
                if *kind == "3" && (*uid == self.state.uid || self.state.uid.is_empty()) =>
            {
                self.navigate(Page::Likes);
            }
            ["playlist", uid, kind] => self.navigate(Page::Playlist {
                uid: (*uid).to_string(),
                kind: (*kind).to_string(),
            }),
            ["concert", id] => {
                let url = format!("https://music.yandex.ru/concert/{id}");
                let _ = std::process::Command::new("cmd")
                    .args(["/C", "start", "", &url])
                    .spawn();
            }
            ["tag", id] => {
                self.search_query = (*id).replace('-', " ");
                self.navigate(Page::Search);
                self.run_search();
            }
            _ if target == "shelf" || target == "new-episodes" => {
                self.navigate(Page::NonMusic);
            }
            _ => {}
        }
    }

    fn ensure_page_data(&mut self, page: &Page) {
        match page {
            Page::Home => {
                if self.home_skeleton.is_none() && !self.home_loading {
                    self.load_home();
                }
            }
            Page::Search => {
                if self.search_skeleton.is_none() && !self.search_skeleton_loading {
                    self.load_search_skeleton();
                }
                if self.home_landing.is_none() && !self.home_loading {
                    self.load_home();
                }
                if self.search_tab == SearchTab::History
                    && !self.search_history_loaded
                    && !self.search_history_loading
                {
                    self.load_search_history();
                }
            }
            Page::Concerts => {
                if self.concerts.is_none() && !self.concerts_loading {
                    self.load_concerts();
                }
            }
            Page::NonMusic => {
                if self.nonmusic_skeleton.is_none() && !self.nonmusic_loading {
                    self.load_nonmusic();
                }
            }
            Page::Collection => {
                if self.collection.is_none() && !self.collection_loading {
                    self.load_collection();
                }
                if self.collection_skeleton.is_none() && !self.collection_skeleton_loading {
                    self.load_collection_skeleton();
                }
            }
            Page::Likes => {
                if self.likes_tracks.is_empty() && !self.likes_loading {
                    self.load_likes();
                }
                if self.collection.is_none() && !self.collection_loading {
                    self.load_collection();
                }
            }
            Page::Playlist { uid, kind } => self.load_playlist(uid.clone(), kind.clone()),
            Page::Album { id } => self.load_album(id.clone()),
            Page::Artist { id } => self.load_artist(id.clone()),
            Page::ArtistFamiliar { id, .. } => self.load_artist_familiar(id.clone()),
            Page::History => {
                if self.history_days.is_empty() && !self.history_loading {
                    self.load_history();
                }
            }
            Page::Settings => {}
        }
    }

    fn fetch_skeleton(api: &Api, name: &str) -> Option<Skeleton> {
        let v = api
            .get_raw(&format!("/landing/skeleton/{name}?showWizard=false"))
            .ok()?;
        let tabs = v
            .pointer("/blocks")
            .and_then(|b| b.as_array())
            .and_then(|a| {
                a.iter().find_map(|b| {
                    b.pointer("/data/source/uri")
                        .and_then(|u| u.as_str())
                        .filter(|u| u.ends_with("/tabs"))
                })
            })
            .and_then(|u| api.get_raw(u).ok());
        Some(parse_skeleton(&v, tabs.as_ref()))
    }

    pub fn load_home(&mut self) {
        let Some(api) = self.api.clone() else { return };
        self.home_loading = true;
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        std::thread::spawn(move || {
            let skeleton = Self::fetch_skeleton(&api, "main");
            let pins = api.pins().unwrap_or_default();
            let wave_groups = api.wave_setting_groups().unwrap_or_default();
            let landing = api.search_landing().ok();
            let (likes_count, _) = api.collection_likes().unwrap_or((0, Vec::new()));
            let avatar = api.about().ok().and_then(|(_, av)| av);
            let status_json = api.get_raw("/account/status").ok();
            let account_phone = status_json.as_ref().and_then(|v| {
                v.pointer("/account/phone")
                    .or_else(|| v.pointer("/result/account/phone"))
                    .and_then(|x| x.as_str())
                    .filter(|s| !s.is_empty())
                    .map(String::from)
            });
            let account_unconfirmed = status_json
                .as_ref()
                .and_then(|v| {
                    v.pointer("/account/serviceAvailable")
                        .or_else(|| v.pointer("/result/account/serviceAvailable"))
                        .and_then(|x| x.as_bool())
                })
                .is_some_and(|ok| !ok);
            let bar_below = status_json.as_ref().and_then(|v| {
                let root = v.get("result").unwrap_or(v);
                let payment_failed = root
                    .pointer("/plus/paymentFailed")
                    .and_then(|x| x.as_bool())
                    .unwrap_or(false)
                    || root
                        .pointer("/barBelow/text")
                        .and_then(|x| x.as_str())
                        .is_some();
                if !payment_failed {
                    return None;
                }
                let text = root
                    .pointer("/barBelow/text")
                    .and_then(|x| x.as_str())
                    .unwrap_or(
                        "Не прошла оплата за Плюс. Проверьте карту или привяжите новую",
                    )
                    .to_string();
                let button_label = root
                    .pointer("/barBelow/button/text")
                    .and_then(|x| x.as_str())
                    .unwrap_or("К картам")
                    .to_string();
                let url = root
                    .pointer("/barBelow/button/url")
                    .and_then(|x| x.as_str())
                    .unwrap_or("https://plus.yandex.ru/my")
                    .to_string();
                Some(BarBelowBanner {
                    text,
                    button_label,
                    url,
                    bg_color: 0xb5564d,
                })
            });
            let collection_hue = api
                .account_settings()
                .ok()
                .and_then(|v| v.get("userCollectionHue").and_then(|x| x.as_f64()));
            let _ = tx.send(AppMsg::HomeSkeletonLoaded {
                skeleton,
                landing,
                wave_groups,
                pins,
                likes_count,
                avatar,
                collection_hue,
                account_phone,
                account_unconfirmed,
                bar_below,
            });
            wake.store(true, Ordering::Release);
        });
    }

    pub fn load_search_skeleton(&mut self) {
        let Some(api) = self.api.clone() else { return };
        self.search_skeleton_loading = true;
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        std::thread::spawn(move || {
            let sk = Self::fetch_skeleton(&api, "Search");
            let _ = tx.send(AppMsg::SearchSkeletonLoaded(sk));
            wake.store(true, Ordering::Release);
        });
    }

    pub fn load_search_history(&mut self) {
        let Some(api) = self.api.clone() else { return };
        let uid = self.state.uid.clone();
        if uid.is_empty() || self.search_history_loading {
            return;
        }
        self.search_history_loading = true;
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        std::thread::spawn(move || {
            let path = format!(
                "/users/{uid}/search-history?supportedTypes=artist,album,track,playlist"
            );
            let res = api.get_raw(&path).map(|v| {
                let arr = v
                    .as_array()
                    .or_else(|| v.get("result").and_then(|r| r.as_array()))
                    .cloned()
                    .unwrap_or_default();
                let mut out = Vec::new();
                for item in &arr {
                    let kind = item.get("type").and_then(|x| x.as_str()).unwrap_or("");
                    match kind {
                        "track" | "ugc_track" => {
                            if let Some(t) = item
                                .get("track")
                                .and_then(yamusic_core::api::parse_track)
                            {
                                out.push(SearchHistoryEntry::Track(Box::new(t)));
                            }
                        }
                        "artist" => {
                            if let Some(a) = item.get("artist") {
                                let id = a
                                    .get("id")
                                    .map(|x| {
                                        x.as_str()
                                            .map(str::to_string)
                                            .unwrap_or_else(|| x.to_string())
                                    })
                                    .unwrap_or_default();
                                let title = a
                                    .get("name")
                                    .and_then(|x| x.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                let cover = a
                                    .pointer("/cover/uri")
                                    .or_else(|| a.get("ogImage"))
                                    .and_then(|x| x.as_str())
                                    .map(|u| format!("https://{}", u.replace("%%", "100x100")));
                                if !id.is_empty() && !title.is_empty() {
                                    out.push(SearchHistoryEntry::Entity {
                                        title,
                                        subtitle: "Исполнитель".into(),
                                        cover,
                                        target: format!("artist:{id}"),
                                        round: true,
                                        explicit: false,
                                        is_album: false,
                                    });
                                }
                            }
                        }
                        "album" => {
                            if let Some(a) = item.get("album") {
                                let id = a
                                    .get("id")
                                    .map(|x| {
                                        x.as_str()
                                            .map(str::to_string)
                                            .unwrap_or_else(|| x.to_string())
                                    })
                                    .unwrap_or_default();
                                let title = a
                                    .get("title")
                                    .and_then(|x| x.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                let artist = a
                                    .get("artists")
                                    .and_then(|x| x.as_array())
                                    .and_then(|x| x.first())
                                    .and_then(|x| x.get("name"))
                                    .and_then(|x| x.as_str())
                                    .unwrap_or("Альбом")
                                    .to_string();
                                let cover = a
                                    .get("coverUri")
                                    .or_else(|| a.get("ogImage"))
                                    .and_then(|x| x.as_str())
                                    .map(|u| format!("https://{}", u.replace("%%", "100x100")));
                                let explicit = a
                                    .get("contentWarning")
                                    .and_then(|x| x.as_str())
                                    == Some("explicit");
                                if !id.is_empty() && !title.is_empty() {
                                    out.push(SearchHistoryEntry::Entity {
                                        title,
                                        subtitle: artist,
                                        cover,
                                        target: format!("album:{id}"),
                                        round: false,
                                        explicit,
                                        is_album: true,
                                    });
                                }
                            }
                        }
                        "playlist" => {
                            if let Some(p) = item.get("playlist") {
                                let puid = p
                                    .get("uid")
                                    .map(|x| {
                                        x.as_str()
                                            .map(str::to_string)
                                            .unwrap_or_else(|| x.to_string())
                                    })
                                    .unwrap_or_default();
                                let kind_s = p
                                    .get("kind")
                                    .map(|x| {
                                        x.as_str()
                                            .map(str::to_string)
                                            .unwrap_or_else(|| x.to_string())
                                    })
                                    .unwrap_or_default();
                                let title = p
                                    .get("title")
                                    .and_then(|x| x.as_str())
                                    .unwrap_or("")
                                    .to_string();
                                let cover = p
                                    .pointer("/cover/uri")
                                    .or_else(|| p.get("ogImage"))
                                    .and_then(|x| x.as_str())
                                    .map(|u| format!("https://{}", u.replace("%%", "100x100")));
                                if !puid.is_empty() && !kind_s.is_empty() && !title.is_empty() {
                                    out.push(SearchHistoryEntry::Entity {
                                        title,
                                        subtitle: "Плейлист".into(),
                                        cover,
                                        target: format!("playlist:{puid}:{kind_s}"),
                                        round: false,
                                        explicit: false,
                                        is_album: false,
                                    });
                                }
                            }
                        }
                        _ => {}
                    }
                }
                out
            });
            let _ = tx.send(AppMsg::SearchHistoryLoaded(res));
            wake.store(true, Ordering::Release);
        });
    }

    pub fn clear_search_history(&mut self) {
        let Some(api) = self.api.clone() else { return };
        let uid = self.state.uid.clone();
        if uid.is_empty() {
            return;
        }
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        std::thread::spawn(move || {
            let res = api
                .get_raw(&format!("/users/{uid}/search-history/clear"))
                .map(|_| ());
            let _ = tx.send(AppMsg::SearchHistoryCleared(res));
            wake.store(true, Ordering::Release);
        });
    }

    pub fn load_collection_skeleton(&mut self) {
        let Some(api) = self.api.clone() else { return };
        self.collection_skeleton_loading = true;
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        std::thread::spawn(move || {
            let sk = Self::fetch_skeleton(&api, "web_collection");
            let _ = tx.send(AppMsg::CollectionSkeletonLoaded(sk));
            wake.store(true, Ordering::Release);
        });
    }

    pub fn shelf_scroll_handle(&self, key: &str) -> ScrollHandle {
        self.shelf_scrolls
            .borrow_mut()
            .entry(key.to_string())
            .or_default()
            .clone()
    }

    pub fn scroll_shelf(&self, key: &str, delta_x: f32) {
        let handle = self.shelf_scroll_handle(key);
        let cur_pos = (-f32::from(handle.offset().x)).max(0.0);
        let max_pos = f32::from(handle.max_offset().x).max(0.0);
        let mut anims = self.shelf_scroll_anims.borrow_mut();
        let base = anims.get(key).map(|&(_, target)| target).unwrap_or(cur_pos);
        // `delta_x` в `scroll_shelf` приходит с GPUI-знаком: отрицательный = скролл вправо (к концу полки).
        let next_target = (base - delta_x).clamp(0.0, max_pos);
        anims.insert(key.to_string(), (cur_pos, next_target));
    }

    pub fn load_nonmusic(&mut self) {
        let Some(api) = self.api.clone() else { return };
        self.nonmusic_loading = true;
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        std::thread::spawn(move || {
            let sk = Self::fetch_skeleton(&api, "non_music");
            let _ = tx.send(AppMsg::NonMusicSkeletonLoaded(sk));
            wake.store(true, Ordering::Release);
        });
    }

    pub fn load_concerts(&mut self) {
        let Some(api) = self.api.clone() else { return };
        self.concerts_loading = true;
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        std::thread::spawn(move || {
            let block = api
                .get_raw("/concerts/feed")
                .ok()
                .map(|v| parse_block("CONCERTS_TOP", &v));
            let _ = tx.send(AppMsg::ConcertsLoaded(block));
            wake.store(true, Ordering::Release);
        });
    }

    pub fn likes_cover(&self) -> Option<String> {
        self.collection
            .as_ref()
            .and_then(|c| c.likes_cover.clone())
            .or_else(|| {
                self.pins
                    .iter()
                    .find(|p| {
                        p.target == "likes"
                            || p.target.ends_with(":3")
                            || p.title == "Мне нравится"
                    })
                    .and_then(|p| p.cover.clone())
            })
            .or_else(|| {
                self.landing_blocks
                    .values()
                    .flat_map(|b| b.cards.iter())
                    .find(|c| c.target == "likes")
                    .and_then(|c| c.covers.first().cloned())
            })
    }

    pub fn load_collection(&mut self) {
        let Some(api) = self.api.clone() else { return };
        let uid = self.state.uid.clone();
        if uid.is_empty() {
            return;
        }
        self.collection_loading = true;
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        std::thread::spawn(move || {
            let res = api.collection(&uid, 40);
            let _ = tx.send(AppMsg::CollectionLoaded(res));
            wake.store(true, Ordering::Release);
        });
    }

    pub fn load_likes(&mut self) {
        let Some(api) = self.api.clone() else { return };
        let uid = self.state.uid.clone();
        if uid.is_empty() {
            return;
        }
        self.likes_loading = true;
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        std::thread::spawn(move || {
            let res = api.liked_tracks(&uid);
            let _ = tx.send(AppMsg::LikesLoaded(res));
            wake.store(true, Ordering::Release);
        });
    }

    pub fn load_playlist(&mut self, uid: String, kind: String) {
        let Some(api) = self.api.clone() else { return };
        self.active_playlist = None;
        self.active_playlist_loading = true;
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        std::thread::spawn(move || {
            let res = api.playlist(&uid, &kind);
            let _ = tx.send(AppMsg::PlaylistLoaded { uid, kind, res });
            wake.store(true, Ordering::Release);
        });
    }

    pub fn load_album(&mut self, id: String) {
        let Some(api) = self.api.clone() else { return };
        self.active_album = None;
        self.active_album_loading = true;
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        std::thread::spawn(move || {
            let res = api.album(&id);
            let _ = tx.send(AppMsg::AlbumLoaded { id, res });
            wake.store(true, Ordering::Release);
        });
    }

    pub fn load_artist(&mut self, id: String) {
        let Some(api) = self.api.clone() else { return };
        self.active_artist = None;
        self.active_artist_loading = true;
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        std::thread::spawn(move || {
            let res = Box::new(api.artist_full(&id));
            let _ = tx.send(AppMsg::ArtistLoaded { id, res });
            wake.store(true, Ordering::Release);
        });
    }

    pub fn load_artist_familiar(&mut self, id: String) {
        let Some(api) = self.api.clone() else { return };
        if self.familiar_artist_id == id
            && (!self.familiar_collection_tracks.is_empty()
                || !self.familiar_wave_tracks.is_empty())
            && !self.familiar_loading
        {
            return;
        }
        self.familiar_artist_id = id.clone();
        self.familiar_collection_tracks.clear();
        self.familiar_wave_tracks.clear();
        self.familiar_tab = 0;
        self.familiar_error = None;
        self.familiar_loading = true;
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        std::thread::spawn(move || {
            let res = api
                .get_raw(&format!(
                    "/artists/{id}/familiar-you?waveTracksLimit=100&collectionTracksLimit=100&collectionAlbumsLimit=20"
                ))
                .map(|v| {
                    let parse_list = |ptr: &str| -> Vec<Track> {
                        let mut seen = std::collections::HashSet::new();
                        v.pointer(ptr)
                            .and_then(|t| t.as_array())
                            .into_iter()
                            .flatten()
                            .filter_map(|x| {
                                yamusic_core::api::types::parse_track(x.get("track").unwrap_or(x))
                            })
                            .filter(|t| seen.insert(t.id.clone()))
                            .collect()
                    };
                    (
                        parse_list("/collection/tracks"),
                        parse_list("/wave/tracks"),
                    )
                });
            let _ = tx.send(AppMsg::FamiliarLoaded { id, res });
            wake.store(true, Ordering::Release);
        });
    }

    pub fn load_history(&mut self) {
        let Some(api) = self.api.clone() else { return };
        self.history_loading = true;
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        std::thread::spawn(move || {
            let res = history::load(&api);
            let _ = tx.send(AppMsg::HistoryLoaded(res));
            wake.store(true, Ordering::Release);
        });
    }

    pub fn run_search(&mut self) {
        let query = self.search_query.trim().to_string();
        if query.is_empty() {
            self.search_results = None;
            self.last_searched_query.clear();
            return;
        }
        let Some(api) = self.api.clone() else { return };
        self.last_searched_query = query.clone();
        self.search_loading = true;
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        std::thread::spawn(move || {
            let res = api.search(&query, "all");
            let _ = tx.send(AppMsg::SearchLoaded { query, res });
            wake.store(true, Ordering::Release);
        });
    }

    pub fn load_current_lyrics(&mut self) {
        let Some(track) = self.state.track.as_ref() else {
            self.lyrics_track_id = None;
            self.lyrics_data = None;
            self.lyrics_error = None;
            return;
        };
        let track_id = track.id.clone();
        if self.lyrics_track_id.as_deref() == Some(track_id.as_str())
            && (self.lyrics_data.is_some() || self.lyrics_loading)
        {
            return;
        }
        let Some(api) = self.api.clone() else { return };
        self.lyrics_track_id = Some(track_id.clone());
        self.lyrics_data = None;
        self.lyrics_error = None;
        self.lyrics_loading = true;
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        std::thread::spawn(move || {
            let res = api.lyrics(&track_id);
            let _ = tx.send(AppMsg::LyricsLoaded { track_id, res });
            wake.store(true, Ordering::Release);
        });
    }

    pub fn play_tracks(
        &mut self,
        kind: ListKind,
        id: String,
        title: String,
        tracks: Vec<Track>,
        start: usize,
    ) {
        if tracks.is_empty() {
            return;
        }
        let source = Source::List { kind, id, title };
        self.player.send(Cmd::PlayList {
            source,
            tracks,
            start,
            after: After::Wave(Source::Wave),
        });
    }

    pub fn toggle_wave(&mut self) {
        if self.state.source == Source::Wave && self.state.track.is_some() {
            self.player.send(Cmd::PlayPause);
        } else {
            self.player.send(Cmd::Wave(Source::Wave));
        }
    }

    pub fn start_wave_station(&mut self, station: String, header: String, title: String) {
        self.player.send(Cmd::Wave(Source::Seed {
            station,
            header,
            title,
        }));
    }

    pub fn update_mod_settings(&mut self, f: impl FnOnce(&mut ModSettings)) {
        f(&mut self.mod_settings);
        self.mod_settings.clamp();
        self.mod_settings.save();
        self.vibe_fps_frames = 0;
        self.vibe_fps_since = Instant::now();
        self.vibe
            .send(vibe::Msg::Settings(self.mod_settings.clone()));
    }

    /// Плавное применение ползунка настроек без записи на диск (сохранение только на mouse-up).
    pub fn apply_settings_slider_live(&mut self, slider: SettingsSlider, t: f32) {
        let t = t.clamp(0.0, 1.0);
        match slider {
            SettingsSlider::DiscordAfk => {
                self.mod_settings.discord_afk_timeout_mins = (t * 60.0).round() as u32;
                self.force_refresh_discord_rpc();
            }
            SettingsSlider::DiscordReconnect => {
                let raw = (t * 120.0 / 5.0).round() as u32 * 5;
                self.mod_settings.discord_reconnect_interval_secs = raw.min(120);
                self.force_refresh_discord_rpc();
            }
            SettingsSlider::VibeMaxFps => {
                let raw = 15 + ((t * (144.0 - 15.0)) / 5.0).round() as u32 * 5;
                self.mod_settings.max_fps = raw.clamp(15, 144);
                self.vibe
                    .send(vibe::Msg::Settings(self.mod_settings.clone()));
            }
            SettingsSlider::VibeIntensity => {
                let val = ((0.5 + t * 4.5) * 10.0).round() / 10.0;
                self.mod_settings.intensity_coefficient = val.clamp(0.5, 5.0);
                self.vibe
                    .send(vibe::Msg::Settings(self.mod_settings.clone()));
            }
            SettingsSlider::VibeSmoothEnergy => {
                let val = ((0.05 + t * 0.95) * 20.0).round() / 20.0;
                self.mod_settings.smooth_dynamic_energy_coefficient = val.clamp(0.05, 1.0);
                self.vibe
                    .send(vibe::Msg::Settings(self.mod_settings.clone()));
            }
            SettingsSlider::VibeScale => {
                let raw = 60 + ((t * (180.0 - 60.0)) / 5.0).round() as u32 * 5;
                self.mod_settings.scale_percent = raw.clamp(60, 180);
                self.vibe
                    .send(vibe::Msg::Settings(self.mod_settings.clone()));
            }
        }
    }

    pub fn force_refresh_discord_rpc(&mut self) {
        self.last_rpc_key = None;
        self.sync_discord_and_tray();
    }

    #[allow(dead_code)]
    pub fn set_vibe_fps(&mut self, fps: u32) {
        self.update_mod_settings(|s| s.max_fps = fps);
    }

    /// Плавное обновление громкости без записи на диск (используется во время перетаскивания).
    pub fn set_volume_live(&mut self, vol: f32) {
        let v = vol.clamp(0.0, 1.0);
        self.config.volume = v;
        self.state.volume = v;
        self.player.send(Cmd::Volume(v));
    }

    pub fn set_volume(&mut self, vol: f32) {
        self.set_volume_live(vol);
    }

    pub fn cycle_repeat(&mut self) {
        let is_wave = matches!(self.state.source, Source::Wave | Source::Seed { .. });
        let next = if is_wave {
            // В Моей волне только 2 режима: повтор одного трека и выключен (1-в-1 с 5.84.1!)
            match self.state.repeat {
                Repeat::Off => Repeat::One,
                Repeat::One | Repeat::All => Repeat::Off,
            }
        } else {
            match self.state.repeat {
                Repeat::Off => Repeat::All,
                Repeat::All => Repeat::One,
                Repeat::One => Repeat::Off,
            }
        };
        self.state.repeat = next;
        self.player.send(Cmd::Repeat(next));
        let (icon_name, dimmed, text) = match next {
            Repeat::All => ("repeat_xs", false, "Повтор списка воспроизведения включен"),
            Repeat::One => ("repeat_one_xs", false, "Повтор трека включен"),
            Repeat::Off => ("repeat_xs", true, "Повтор выключен"),
        };
        self.notification = Some(AppNotification {
            icon: ToastIcon::Icon {
                name: icon_name,
                dimmed,
            },
            prefix: text.into(),
            highlight: None,
            suffix: String::new(),
            link_label: None,
            link_page: None,
            created_at: Instant::now(),
        });
        self.anim_toast = 0.0;
    }

    pub fn toggle_shuffle(&mut self) {
        let next = !self.state.shuffle;
        self.state.shuffle = next;
        self.player.send(Cmd::Shuffle(next));
        self.notification = Some(AppNotification {
            icon: ToastIcon::Icon {
                name: "shuffle_xs",
                dimmed: !next,
            },
            prefix: if next {
                "Случайный порядок".into()
            } else {
                "Воспроизведение подряд".into()
            },
            highlight: None,
            suffix: String::new(),
            link_label: None,
            link_page: None,
            created_at: Instant::now(),
        });
        self.anim_toast = 0.0;
    }

    pub fn toggle_drawer(&mut self, target: RightDrawer) {
        if self.drawer == target {
            self.drawer = RightDrawer::None;
        } else {
            self.drawer = target;
            if target == RightDrawer::Lyrics {
                self.load_current_lyrics();
            }
        }
    }

    pub fn on_key_down(&mut self, ev: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let key = ev.keystroke.key.as_str();
        let ctrl = ev.keystroke.modifiers.control;

        if ctrl && (key == "v" || key == "м") {
            if let Some(item) = cx.read_from_clipboard() {
                if let Some(text) = item.text() {
                    let clean = text.replace(['\r', '\n'], "");
                    match self.input_focus {
                        InputFocus::Search => {
                            self.search_query.push_str(&clean);
                            cx.notify();
                            return;
                        }
                        InputFocus::Token => {
                            self.token_input.push_str(clean.trim());
                            cx.notify();
                            return;
                        }
                        InputFocus::LikesFilter => {
                            self.likes_filter.push_str(&clean);
                            cx.notify();
                            return;
                        }
                        InputFocus::None => {}
                    }
                }
            }
        }

        if ctrl && (key == "f" || key == "k") && self.api.is_some() {
            self.navigate(Page::Search);
            self.input_focus = InputFocus::Search;
            cx.notify();
            return;
        }

        if self.input_focus != InputFocus::None {
            match key {
                "escape" => {
                    self.input_focus = InputFocus::None;
                    cx.notify();
                    return;
                }
                "backspace" => {
                    let buf = match self.input_focus {
                        InputFocus::Search => &mut self.search_query,
                        InputFocus::Token => &mut self.token_input,
                        InputFocus::LikesFilter => &mut self.likes_filter,
                        InputFocus::None => return,
                    };
                    if ctrl {
                        buf.clear();
                    } else {
                        buf.pop();
                    }
                    cx.notify();
                    return;
                }
                "enter" => {
                    match self.input_focus {
                        InputFocus::Search => self.run_search(),
                        InputFocus::Token => {
                            let tok = self.token_input.trim().to_string();
                            if !tok.is_empty() {
                                self.complete_login(tok, None, None);
                            }
                        }
                        InputFocus::LikesFilter => {
                            self.input_focus = InputFocus::None;
                        }
                        InputFocus::None => {}
                    }
                    cx.notify();
                    return;
                }
                _ => {
                    if !ctrl && !ev.keystroke.modifiers.alt {
                        if let Some(ch) = ev.keystroke.key_char.as_deref() {
                            if !ch.chars().all(|c| c.is_control()) {
                                match self.input_focus {
                                    InputFocus::Search => self.search_query.push_str(ch),
                                    InputFocus::Token => self.token_input.push_str(ch),
                                    InputFocus::LikesFilter => self.likes_filter.push_str(ch),
                                    InputFocus::None => {}
                                }
                                cx.notify();
                                return;
                            }
                        }
                    }
                }
            }
            return;
        }

        match key {
            "space" if self.api.is_some() => {
                self.player.send(Cmd::PlayPause);
                cx.notify();
            }
            "right" if ctrl => {
                self.player.send(Cmd::Next);
                cx.notify();
            }
            "left" if ctrl => {
                self.player.send(Cmd::Prev);
                cx.notify();
            }
            "right" if self.state.track.is_some() => {
                let target = (self.state.position + 5.0).min(self.state.duration);
                self.player.seek(target);
                cx.notify();
            }
            "left" if self.state.track.is_some() => {
                let target = (self.state.position - 5.0).max(0.0);
                self.player.seek(target);
                cx.notify();
            }
            "escape" => {
                if self.account_menu_open {
                    self.account_menu_open = false;
                    cx.notify();
                } else if self.track_menu_open
                    || self.volume_popover_open
                    || self.row_menu_track.is_some()
                {
                    self.track_menu_open = false;
                    self.track_menu_submenu = None;
                    self.volume_popover_open = false;
                    self.row_menu_track = None;
                    cx.notify();
                } else if self.eq_modal_open {
                    self.eq_modal_open = false;
                    cx.notify();
                } else if self.queue_fullscreen {
                    self.queue_fullscreen = false;
                    cx.notify();
                } else if self.lyrics_fullscreen {
                    self.lyrics_fullscreen = false;
                    cx.notify();
                } else if self.fullscreen_vibe {
                    self.fullscreen_vibe = false;
                    cx.notify();
                } else if self.wave_settings_open {
                    self.wave_settings_open = false;
                    cx.notify();
                } else if self.drawer != RightDrawer::None {
                    self.drawer = RightDrawer::None;
                    cx.notify();
                }
            }
            _ => {}
        }
    }

    pub fn copy_to_clipboard(&mut self, text: String, label: &str, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.toast(label.to_string());
    }

    pub fn sync_discord_and_tray(&mut self) {
        let tip = match self.state.track.as_ref() {
            Some(t) => format!("Яндекс Музыка — {} — {}", t.artists, t.title),
            None => "Яндекс Музыка 5.84.1".to_string(),
        };
        if tip != self.last_tray_tip {
            self.last_tray_tip = tip.clone();
            self.tray.set_tooltip(tip);
        }

        let enabled = self.config.discord_enabled;
        let Some(t) = self.state.track.as_ref() else {
            if self.last_rpc_key.is_some() {
                self.last_rpc_key = None;
                self.discord_rpc.update(None);
            }
            return;
        };

        // Ключ обновляется при смене трека, Play/Pause, вкл/выкл RPC или перемотке > 2 сек
        let pos_bucket = if self.state.playing {
            (self.state.position / 3.0).floor() as i64
        } else {
            -1
        };
        let key = (t.id.clone(), self.state.playing, pos_bucket, enabled);
        if self.last_rpc_key.as_ref() != Some(&key) {
            self.last_rpc_key = Some(key);
            if !enabled {
                self.discord_rpc.update(None);
            } else {
                let ms = &self.mod_settings;
                self.discord_rpc.update(Some(crate::discord_rpc::Presence {
                    enabled: true,
                    app_id: self.config.discord_app_id.clone(),
                    track_id: t.id.clone(),
                    title: t.title.clone(),
                    version: t.version.clone(),
                    artists: t.artists.clone(),
                    album: t.album_title.clone(),
                    cover_url: t.cover_url(400),
                    playing: self.state.playing,
                    position_secs: self.state.position,
                    duration_secs: self.state.duration,
                    status_display_type: ms.discord_status_display_type,
                    platform_ru: ms.discord_platform_ru,
                    show_album: ms.discord_show_album,
                    show_version: ms.discord_show_version,
                    show_small_icon: ms.discord_show_small_icon,
                    show_buttons: ms.discord_show_buttons,
                    override_deep_links: ms.discord_override_deep_links,
                    show_github_button: ms.discord_show_github_button,
                    afk_timeout_mins: ms.discord_afk_timeout_mins,
                    reconnect_interval_secs: ms.discord_reconnect_interval_secs,
                }));
            }
        }
    }

    pub fn download_dir(&self) -> std::path::PathBuf {
        if !self.config.download_dir.trim().is_empty() {
            return std::path::PathBuf::from(self.config.download_dir.trim());
        }
        let home = std::env::var_os("USERPROFILE")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        home.join("Music").join("Яндекс Музыка")
    }

    pub fn download_track(&mut self, track: Track) {
        let Some(api) = self.api.clone() else {
            self.toast("Войдите в аккаунт для скачивания");
            return;
        };
        let dir = self.download_dir();
        if yamusic_core::data::save::saved_already(
            &dir,
            &track,
            yamusic_core::data::save::Naming::Plain,
        ) {
            self.toast(format!("Уже скачано: {}", track.title));
            return;
        }
        if self.downloading_track_id.as_deref() == Some(track.id.as_str()) {
            return;
        }
        self.downloading_track_id = Some(track.id.clone());
        let title = track.title.clone();
        self.toast(format!("Скачивание: {title}..."));
        let flac = self.config.download_flac;
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        std::thread::spawn(move || {
            let stop = AtomicBool::new(false);
            let res = yamusic_core::data::save::save_track(
                &api,
                &dir,
                &track,
                yamusic_core::data::save::Naming::Plain,
                flac,
                "ym-gpui",
                &stop,
            )
            .map(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("трек")
                    .to_string()
            });
            let _ = tx.send(AppMsg::DownloadDone {
                track_id: track.id,
                title,
                res,
            });
            wake.store(true, Ordering::Release);
        });
    }

    pub fn close_track_menus(&mut self) {
        self.track_menu_open = false;
        self.row_menu_track = None;
        self.track_menu_submenu = None;
    }

    pub fn open_lyrics_for_track(&mut self, track: &Track) {
        self.close_track_menus();
        self.queue_fullscreen = false;
        self.fullscreen_vibe = false;
        self.lyrics_fullscreen = true;
        self.fullscreen_lyrics_shown = true;
        self.lyrics_last_active.set(None);
        self.anim_lyrics_initialized = false;
        if self
            .state
            .track
            .as_ref()
            .is_some_and(|cur| cur.id == track.id)
        {
            self.load_current_lyrics();
            return;
        }
        let Some(api) = self.api.clone() else { return };
        let track_id = track.id.clone();
        self.lyrics_track_id = Some(track_id.clone());
        self.lyrics_data = None;
        self.lyrics_error = None;
        self.lyrics_loading = true;
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        std::thread::spawn(move || {
            let res = api.lyrics(&track_id);
            let _ = tx.send(AppMsg::LyricsLoaded { track_id, res });
            wake.store(true, Ordering::Release);
        });
    }

    pub fn open_track_info(&mut self, track: Track) {
        self.close_track_menus();
        self.lyrics_fullscreen = false;
        self.queue_fullscreen = false;
        let tid = track.id.clone();
        let album_id = track.album_id.clone();
        let same = self
            .track_info_track
            .as_ref()
            .is_some_and(|t| t.id == tid);
        self.drawer = RightDrawer::TrackInfo;
        self.track_info_track = Some(track);
        if same && (!self.track_info_similar.is_empty() || self.track_info_loading) {
            return;
        }
        self.track_info_album = None;
        self.track_info_similar.clear();
        let Some(api) = self.api.clone() else {
            return;
        };
        self.track_info_loading = true;
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        std::thread::spawn(move || {
            let album = album_id
                .as_deref()
                .and_then(|aid| api.album(aid).ok())
                .map(|(a, tracks)| (a, tracks.len()));
            let similar = api.similar_tracks(&tid).unwrap_or_default();
            let _ = tx.send(AppMsg::TrackInfoLoaded {
                track_id: tid,
                album,
                similar,
            });
            wake.store(true, Ordering::Release);
        });
    }

    pub fn ensure_user_playlists(&mut self) {
        if !self.user_playlists.is_empty() || self.user_playlists_loading {
            return;
        }
        let Some(api) = self.api.clone() else {
            return;
        };
        let uid = self.state.uid.clone();
        if uid.is_empty() {
            return;
        }
        self.user_playlists_loading = true;
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        std::thread::spawn(move || {
            let res = api.playlists(&uid);
            let _ = tx.send(AppMsg::UserPlaylistsLoaded(res));
            wake.store(true, Ordering::Release);
        });
    }

    pub fn add_track_to_playlist(
        &mut self,
        kind: String,
        playlist_title: String,
        track: Track,
    ) {
        let Some(api) = self.api.clone() else {
            self.toast("Войдите в аккаунт");
            return;
        };
        let uid = self.state.uid.clone();
        if uid.is_empty() {
            return;
        }
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        std::thread::spawn(move || {
            let res = api.add_to_playlist(&uid, &kind, &[track]);
            let _ = tx.send(AppMsg::AddToPlaylistDone {
                playlist_title,
                res,
            });
            wake.store(true, Ordering::Release);
        });
    }

    pub fn start_track_trailer(&mut self, track: Track) {
        let Some(api) = self.api.clone() else {
            self.toast("Войдите в аккаунт");
            return;
        };
        let tid = track.id.clone();
        let title = track.title.clone();
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        std::thread::spawn(move || {
            let res = api
                .trailer(&format!("tracks/{tid}"))
                .map(|(_, tracks)| tracks);
            let _ = tx.send(AppMsg::TrailerLoaded { title, res });
            wake.store(true, Ordering::Release);
        });
    }

    pub fn notify_scroll_activity(&mut self) {
        self.scrollbar_active_until = Some(Instant::now() + Duration::from_millis(1100));
    }

    pub fn is_target_pinned(&self, target: &str) -> bool {
        self.pins.iter().any(|p| p.target == target)
    }

    pub fn toggle_pin_target(&mut self, target: &str) {
        let Some(api) = self.api.clone() else {
            self.toast("Войдите в аккаунт");
            return;
        };
        let pin = !self.is_target_pinned(target);
        let tgt = target.to_string();
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        self.toast(if pin {
            "Закреплено в меню"
        } else {
            "Откреплено из меню"
        });
        std::thread::spawn(move || {
            if api.pin(&tgt, pin).is_ok() {
                if let Ok(pins) = api.pins() {
                    let _ = tx.send(AppMsg::PinsLoaded(pins));
                    wake.store(true, Ordering::Release);
                }
            }
        });
    }

    pub fn start_entity_trailer(&mut self, target: &str, title: &str) {
        let Some(api) = self.api.clone() else {
            self.toast("Войдите в аккаунт");
            return;
        };
        let parts: Vec<&str> = target.split(':').collect();
        let path = match parts.as_slice() {
            ["playlist", uid, kind] => format!("users/{uid}/playlists/{kind}"),
            ["album", id] => format!("albums/{id}"),
            ["artist", id] => format!("artists/{id}"),
            _ => {
                self.toast("Трейлер недоступен");
                return;
            }
        };
        let title = title.to_string();
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        std::thread::spawn(move || {
            let res = api.trailer(&path).map(|(_, tracks)| tracks);
            let _ = tx.send(AppMsg::TrailerLoaded { title, res });
            wake.store(true, Ordering::Release);
        });
    }

    pub fn toggle_like_entity(&mut self, target: &str) {
        let Some(api) = self.api.clone() else {
            self.toast("Войдите в аккаунт");
            return;
        };
        let uid = self.state.uid.clone();
        if uid.is_empty() {
            return;
        }
        let parts: Vec<&str> = target.split(':').collect();
        let (kind, id) = match parts.as_slice() {
            ["playlist", owner_uid, pl_kind] => ("playlists", format!("{owner_uid}:{pl_kind}")),
            ["album", album_id] => ("albums", (*album_id).to_string()),
            ["artist", artist_id] => ("artists", (*artist_id).to_string()),
            _ => return,
        };
        let was_liked = self.liked_entities.contains(target);
        let next_liked = !was_liked;
        let tgt = target.to_string();
        if next_liked {
            self.liked_entities.insert(tgt.clone());
        } else {
            self.liked_entities.remove(&tgt);
        }
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        std::thread::spawn(move || {
            let res = api.like_entity(&uid, kind, &id, was_liked);
            let _ = tx.send(AppMsg::EntityLiked {
                target: tgt,
                liked: next_liked,
                res,
            });
            wake.store(true, Ordering::Release);
        });
    }

    pub fn play_target(&mut self, target: &str, title: &str) {
        if let Some(station) = target.strip_prefix("station:") {
            self.active_trailer = None;
            self.player.send(Cmd::Wave(Source::Seed {
                station: station.to_string(),
                header: "Моя волна".into(),
                title: title.to_string(),
            }));
            return;
        }
        let Some(api) = self.api.clone() else {
            self.open_target(target);
            return;
        };
        let parts: Vec<&str> = target.split(':').collect();
        let title_str = title.to_string();
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        match parts.as_slice() {
            ["playlist", uid, kind] => {
                let uid = (*uid).to_string();
                let kind = (*kind).to_string();
                let id = format!("{uid}:{kind}");
                std::thread::spawn(move || {
                    if let Ok((pl, tracks)) = api.playlist(&uid, &kind) {
                        let _ = tx.send(AppMsg::TargetTracksLoaded {
                            kind: ListKind::Playlist,
                            id,
                            title: if pl.title.is_empty() {
                                title_str
                            } else {
                                pl.title
                            },
                            tracks,
                        });
                        wake.store(true, Ordering::Release);
                    }
                });
            }
            ["album", id] => {
                let id = (*id).to_string();
                std::thread::spawn(move || {
                    if let Ok((alb, tracks)) = api.album(&id) {
                        let _ = tx.send(AppMsg::TargetTracksLoaded {
                            kind: ListKind::Album,
                            id,
                            title: if alb.title.is_empty() {
                                title_str
                            } else {
                                alb.title
                            },
                            tracks,
                        });
                        wake.store(true, Ordering::Release);
                    }
                });
            }
            ["artist", id] => {
                let id = (*id).to_string();
                std::thread::spawn(move || {
                    if let Ok(full) = api.artist_full(&id) {
                        let _ = tx.send(AppMsg::TargetTracksLoaded {
                            kind: ListKind::Artist,
                            id,
                            title: if full.name.is_empty() {
                                title_str
                            } else {
                                full.name
                            },
                            tracks: full.popular,
                        });
                        wake.store(true, Ordering::Release);
                    }
                });
            }
            _ => self.open_target(target),
        }
    }

    /// Открытие полноэкранного плеера по клику на обложку в плеер-баре:
    /// по умолчанию (`fullscreen_vibe_glow == false`) — классический вид 5.84.1 с обложкой по центру;
    /// при включённой настройке (`true`) — фирменный экран с живым свечением Моей волны позади обложки.
    pub fn open_fullscreen_cover(&mut self) {
        self.volume_popover_open = false;
        self.volume_btn_hovered = false;
        self.volume_pop_hovered = false;
        self.close_track_menus();
        self.eq_modal_open = false;
        self.lyrics_cover_hovered = false;
        self.lyrics_seek_hovered = false;
        if self.mod_settings.fullscreen_vibe_glow {
            self.lyrics_fullscreen = false;
            self.queue_fullscreen = false;
            self.fullscreen_vibe = !self.fullscreen_vibe;
        } else {
            self.fullscreen_vibe = false;
            self.queue_fullscreen = false;
            self.lyrics_fullscreen = true;
            self.fullscreen_lyrics_shown = false;
            self.anim_lyrics_has_text = 0.0;
            self.load_current_lyrics();
        }
    }

    /// Переключение панели текста ВНУТРИ полноэкранного плеера (обложка плавно едет в центр / влево, не закрывая экран!).
    pub fn toggle_fullscreen_lyrics_panel(&mut self) {
        self.lyrics_cover_hovered = false;
        self.lyrics_seek_hovered = false;
        if self.queue_fullscreen {
            self.queue_fullscreen = false;
            self.lyrics_fullscreen = true;
            self.fullscreen_lyrics_shown = true;
            self.lyrics_last_active.set(None);
            self.anim_lyrics_initialized = false;
            self.load_current_lyrics();
        } else {
            self.fullscreen_lyrics_shown = !self.fullscreen_lyrics_shown;
            if self.fullscreen_lyrics_shown {
                self.lyrics_last_active.set(None);
                self.anim_lyrics_initialized = false;
                self.load_current_lyrics();
            }
        }
    }

    /// Переключение панели очереди ВНУТРИ полноэкранного плеера (повторный клик возвращает обложку в центр!).
    pub fn toggle_fullscreen_queue_panel(&mut self) {
        self.lyrics_cover_hovered = false;
        self.lyrics_seek_hovered = false;
        if self.queue_fullscreen {
            self.queue_fullscreen = false;
            if self.mod_settings.fullscreen_vibe_glow {
                self.fullscreen_vibe = true;
            } else {
                self.lyrics_fullscreen = true;
                self.fullscreen_lyrics_shown = false;
                self.anim_lyrics_has_text = 0.0;
            }
        } else {
            self.fullscreen_vibe = false;
            self.lyrics_fullscreen = false;
            self.queue_fullscreen = true;
        }
    }

    pub fn toggle_queue_fullscreen(&mut self) {
        self.queue_fullscreen = !self.queue_fullscreen;
        self.lyrics_cover_hovered = false;
        self.lyrics_seek_hovered = false;
        if self.queue_fullscreen {
            self.fullscreen_vibe = false;
            self.lyrics_fullscreen = false;
            self.volume_popover_open = false;
            self.volume_btn_hovered = false;
            self.volume_pop_hovered = false;
            self.close_track_menus();
            self.eq_modal_open = false;
        }
    }

    pub fn toggle_lyrics_fullscreen(&mut self) {
        if self.lyrics_fullscreen && self.fullscreen_lyrics_shown {
            self.lyrics_fullscreen = false;
            self.fullscreen_lyrics_shown = false;
        } else {
            self.fullscreen_vibe = false;
            self.queue_fullscreen = false;
            self.lyrics_fullscreen = true;
            self.fullscreen_lyrics_shown = true;
            self.volume_popover_open = false;
            self.volume_btn_hovered = false;
            self.volume_pop_hovered = false;
            self.close_track_menus();
            self.eq_modal_open = false;
            self.lyrics_last_active.set(None);
            self.anim_lyrics_initialized = false;
            self.load_current_lyrics();
        }
        self.lyrics_cover_hovered = false;
        self.lyrics_seek_hovered = false;
    }

    /// Шаг всех 60 FPS UI-анимаций. Возвращает `true`, если нужен следующий кадр.
    fn step_ui_animations(&mut self) -> bool {
        let now = Instant::now();
        let dt = now
            .duration_since(self.anim_last_frame)
            .as_secs_f32()
            .clamp(0.001, 0.05);
        self.anim_last_frame = now;

        let mut active = false;
        let approach = |cur: &mut f32, target: f32, speed: f32, eps: f32| -> bool {
            let diff = target - *cur;
            if diff.abs() <= eps {
                *cur = target;
                false
            } else {
                let k = 1.0 - (-dt * speed).exp();
                *cur += diff * k;
                true
            }
        };

        // 1. Плавное появление/исчезновение капсулы громкости
        let vol_target = if self.volume_popover_open
            || self.volume_btn_hovered
            || self.volume_pop_hovered
            || self.dragging_volume
        {
            1.0
        } else {
            0.0
        };
        active |= approach(&mut self.anim_vol_pop, vol_target, 18.0, 0.008);

        // 2. Плавное появление жёлтого слайдера таймлайна и капсул времени (только при наведении на верхнюю полоску или перетаскивании!)
        let tl_target = if (self.seeking_progress.is_some()
            || (self.timeline_slider_hovered && vol_target < 0.5))
            && self.state.duration > 0.0
        {
            1.0
        } else {
            0.0
        };
        active |= approach(&mut self.anim_timeline_hover, tl_target, 18.0, 0.008);

        // 3. Плавное открытие/закрытие (въезд снизу вверх / съезд вниз) SyncLyricsModal
        let lyr_target = if self.lyrics_fullscreen { 1.0 } else { 0.0 };
        active |= approach(&mut self.anim_lyrics_open, lyr_target, 11.0, 0.005);

        // 3b. Плавная ширина сайдбара (76px <-> 212px)
        let sb_target = if self.sidebar_collapsed {
            theme::SIDEBAR_COLLAPSED
        } else {
            theme::SIDEBAR_FULL
        };
        active |= approach(&mut self.anim_sidebar_w, sb_target, 14.0, 0.4);

        // 3b2. Плавный переход цвета фона плеер-бара при смене трека (0.25-0.35s)
        let target_bar_bg = if self.mod_settings.disable_per_track_colors {
            theme::player_bar_tint(None).0
        } else {
            let rgb = self.state.track.as_ref().and_then(|t| {
                t.color.or_else(|| {
                    let cov = t.cover_url(200)?;
                    let hex = ui::sample_cover_tint(self, Some(cov.as_str()), 200);
                    if hex == 0x3a3a3a {
                        None
                    } else {
                        Some([
                            ((hex >> 16) & 0xff) as u8,
                            ((hex >> 8) & 0xff) as u8,
                            (hex & 0xff) as u8,
                        ])
                    }
                })
            });
            theme::player_bar_tint(rgb).0
        };
        self.anim_player_bg_target = [
            target_bar_bg.r * 255.0,
            target_bar_bg.g * 255.0,
            target_bar_bg.b * 255.0,
        ];
        if !self.anim_player_bg_init {
            self.anim_player_bg = self.anim_player_bg_target;
            self.anim_player_bg_init = true;
        }
        for i in 0..3 {
            active |= approach(
                &mut self.anim_player_bg[i],
                self.anim_player_bg_target[i],
                8.5,
                0.6,
            );
        }

        // 3c. Плавное появление/скрытие поповеров, панелей, полноэкранной очереди и страниц
        let acc_target = if self.account_menu_open { 1.0 } else { 0.0 };
        active |= approach(&mut self.anim_account_pop, acc_target, 18.0, 0.008);

        let eq_target = if self.eq_modal_open { 1.0 } else { 0.0 };
        active |= approach(&mut self.anim_eq_pop, eq_target, 18.0, 0.008);

        let eq_on_target = if self.config.eq_on { 1.0 } else { 0.0 };
        active |= approach(&mut self.anim_eq_enabled, eq_on_target, 11.0, 0.008);

        let has_lyrics_target = if self.fullscreen_lyrics_shown
            && (self.lyrics_loading
                || self.lyrics_data.as_ref().is_some_and(|l| {
                    l.synced.iter().any(|x| !x.text.is_empty()) || !l.text.is_empty()
                }))
        {
            1.0
        } else {
            0.0
        };
        active |= approach(&mut self.anim_lyrics_has_text, has_lyrics_target, 9.0, 0.006);

        let lyr_cov_target = if self.lyrics_cover_hovered
            || ((self.lyrics_fullscreen || self.queue_fullscreen || self.fullscreen_vibe)
                && self.row_menu_track.is_some())
            || (self.lyrics_fullscreen && self.track_menu_open)
        {
            1.0
        } else {
            0.0
        };
        active |= approach(&mut self.anim_lyrics_cover_hover, lyr_cov_target, 16.0, 0.008);

        let lyr_seek_target = if self.lyrics_seek_hovered || self.lyrics_seeking.is_some() {
            1.0
        } else {
            0.0
        };
        active |= approach(&mut self.anim_lyrics_seek_hover, lyr_seek_target, 16.0, 0.008);

        let tm_target = if self.track_menu_open || self.row_menu_track.is_some() {
            1.0
        } else {
            0.0
        };
        active |= approach(&mut self.anim_track_menu_pop, tm_target, 20.0, 0.008);

        let tp_target = if self.drawer == RightDrawer::TrackInfo {
            1.0
        } else {
            0.0
        };
        active |= approach(&mut self.anim_track_panel, tp_target, 12.0, 0.006);

        let qf_target = if self.queue_fullscreen { 1.0 } else { 0.0 };
        active |= approach(&mut self.anim_queue_fs, qf_target, 11.0, 0.006);

        active |= approach(&mut self.anim_page_fade, 1.0, 14.0, 0.008);

        let toast_target = if self.notification.is_some() { 1.0 } else { 0.0 };
        active |= approach(&mut self.anim_toast, toast_target, 16.0, 0.008);

        // 3c-sb. Автоскрытие вертикального скроллбара (появляется при скролле/ховере, затухает через 1.1с покоя)
        let cur_scroll_y = f32::from(self.main_scroll.offset().y);
        if (cur_scroll_y - self.last_scroll_y).abs() > 0.5 {
            self.last_scroll_y = cur_scroll_y;
            self.scrollbar_active_until = Some(now + Duration::from_millis(1100));
        }
        let sb_active = self.hovered_scrollbar.is_some()
            || self.scrollbar_drag.is_some()
            || self.scrollbar_active_until.is_some_and(|t| now < t);
        let sb_target = if sb_active { 1.0 } else { 0.0 };
        active |= approach(&mut self.anim_scrollbar_alpha, sb_target, 11.0, 0.008);

        // 3d. Плавная горизонтальная прокрутка полок (`<` / `>`)
        {
            let mut anims = self.shelf_scroll_anims.borrow_mut();
            let scrolls = self.shelf_scrolls.borrow();
            let mut done_keys = Vec::new();
            for (key, (cur, target)) in anims.iter_mut() {
                let moving = approach(cur, *target, 11.0, 0.8);
                if let Some(handle) = scrolls.get(key) {
                    handle.set_offset(gpui::point(px(-*cur), px(0.0)));
                }
                if moving {
                    active = true;
                } else {
                    done_keys.push(key.clone());
                }
            }
            for k in done_keys {
                anims.remove(&k);
            }
        }

        // 3e. Плавный 60 FPS zoom карточек «Подборки музыки» (`scale(1.05)`) и hover-оверлей обычных карточек
        if !self.anim_mix_scales.is_empty() {
            let hovered = self.hovered_mix_card.as_deref();
            let mut drop_keys = Vec::new();
            for (k, val) in self.anim_mix_scales.iter_mut() {
                let target = if hovered == Some(k.as_str()) { 1.0 } else { 0.0 };
                let moving = approach(val, target, 14.0, 0.005);
                active |= moving;
                if !moving && target == 0.0 {
                    drop_keys.push(k.clone());
                }
            }
            for k in drop_keys {
                self.anim_mix_scales.remove(&k);
            }
        }
        if !self.anim_card_hovers.is_empty() {
            let hovered = self.hovered_card.as_deref();
            let mut drop_keys = Vec::new();
            for (k, val) in self.anim_card_hovers.iter_mut() {
                let target = if hovered == Some(k.as_str()) { 1.0 } else { 0.0 };
                let moving = approach(val, target, 16.0, 0.008);
                active |= moving;
                if !moving && target == 0.0 {
                    drop_keys.push(k.clone());
                }
            }
            for k in drop_keys {
                self.anim_card_hovers.remove(&k);
            }
        }

        // 4. Плавный 60 FPS ход позиции прогресс-бара (без скачков раз в 140ms)
        let dur = self.state.duration.max(0.0);
        if let Some(seek_f) = self.seeking_progress.or(self.lyrics_seeking) {
            self.anim_smooth_pos = seek_f * dur;
        } else if self.state.playing && !self.state.loading && dur > 0.0 {
            self.anim_smooth_pos = (self.anim_smooth_pos + dt).min(dur);
            let drift = self.state.position - self.anim_smooth_pos;
            if drift.abs() > 0.45 {
                self.anim_smooth_pos = self.state.position;
            } else {
                self.anim_smooth_pos += drift * (1.0 - (-dt * 10.0).exp());
            }
            active = true;
        } else {
            self.anim_smooth_pos = self.state.position;
        }

        // 5. Плавная прокрутка и плавный фокус строк в SyncLyricsModal
        if self.lyrics_fullscreen || self.anim_lyrics_open > 0.01 {
            if let Some(lyr) = self.lyrics_data.as_ref() {
                let pos = self.anim_smooth_pos;
                let lines: Vec<_> = lyr.synced.iter().filter(|l| !l.text.is_empty()).collect();
                if !lines.is_empty() {
                    let mut target_idx: Option<usize> = None;
                    for (i, line) in lines.iter().enumerate() {
                        if pos >= line.from && line.to.is_none_or(|to| pos < to) {
                            target_idx = Some(i);
                            break;
                        }
                    }
                    let nearest = target_idx.or_else(|| {
                        lines
                            .iter()
                            .enumerate()
                            .rev()
                            .find(|(_, l)| l.from <= pos)
                            .map(|(i, _)| i)
                    });
                    let idx_f = nearest.unwrap_or(0) as f32;
                    let target_y = (idx_f * 84.0).max(0.0);
                    if !self.anim_lyrics_initialized {
                        self.anim_lyrics_initialized = true;
                        self.anim_lyrics_active_f = idx_f;
                        self.anim_lyrics_scroll_y = target_y;
                        self.lyrics_scroll
                            .set_offset(gpui::point(px(0.0), px(-target_y)));
                    } else {
                        let moved_f = approach(&mut self.anim_lyrics_active_f, idx_f, 8.5, 0.005);
                        let moved_y = approach(&mut self.anim_lyrics_scroll_y, target_y, 7.0, 0.4);
                        if moved_y {
                            self.lyrics_scroll
                                .set_offset(gpui::point(px(0.0), px(-self.anim_lyrics_scroll_y)));
                        }
                        active |= moved_f || moved_y;
                    }
                }
            }
        }

        active
    }

    /// Плавное применение параметров эквалайзера без записи на диск (для 60/120 FPS drag).
    pub fn apply_eq_live(&mut self) {
        self.config.eq_preamp = self.config.eq_preamp.clamp(0.5, 1.5);
        for g in &mut self.config.eq_gains {
            *g = g.clamp(-12.0, 12.0);
        }
        self.player.eq.set(
            self.config.eq_on,
            self.config.eq_preamp,
            &self.config.eq_gains,
        );
    }

    pub fn apply_eq(&mut self) {
        self.apply_eq_live();
        self.config.save();
    }

    pub fn set_eq_preset(&mut self, idx: usize) {
        let presets = yamusic_core::audio::eq::PRESETS;
        if let Some((_, gains)) = presets.get(idx) {
            self.config.eq_preset = idx;
            if idx > 0 {
                self.config.eq_gains = *gains;
            }
            self.apply_eq();
        }
    }

    pub fn set_log_volume(&mut self, log_vol: bool) {
        self.config.log_volume = log_vol;
        self.player.send(Cmd::Loudness(if log_vol {
            Loudness::Decibels
        } else {
            Loudness::Square
        }));
        self.vibe.send(vibe::Msg::Volume {
            volume: self.state.volume,
            log_volume: log_vol,
        });
        self.config.save();
    }
}

impl Focusable for YandexMusicApp {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

fn schedule_vibe_vsync(
    window: &mut Window,
    entity: Entity<YandexMusicApp>,
    vibe: vibe::Vibe,
    armed: std::rc::Rc<std::cell::Cell<bool>>,
) {
    armed.set(true);
    window.on_next_frame(move |window, cx| {
        if !vibe.is_mounted() || !vibe.is_high_fps() {
            armed.set(false);
            return;
        }
        if vibe.has_frame() {
            armed.set(false);
            cx.notify(entity.entity_id());
        } else {
            schedule_vibe_vsync(window, entity, vibe, armed);
        }
    });
}

impl Render for YandexMusicApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let anim_active = self.step_ui_animations();
        if anim_active && !self.ui_anim_armed.get() {
            self.ui_anim_armed.set(true);
            let ent = cx.entity();
            let armed = self.ui_anim_armed.clone();
            window.on_next_frame(move |_, cx| {
                armed.set(false);
                cx.notify(ent.entity_id());
            });
        }

        let win_focused = window.is_window_active();
        self.viewport_width = f32::from(window.viewport_size().width);
        if self.last_vibe_focused != Some(win_focused) {
            self.last_vibe_focused = Some(win_focused);
            self.vibe.send(vibe::Msg::Focus(win_focused));
        }

        if self.vibe_mounted {
            if let Some(frame) = self.vibe.take_latest() {
                if let Some(old) = self.vibe_frame.replace(frame) {
                    self.pending_drop_vibe.push(old.image);
                }
                self.vibe.frame_shown();
                self.vibe_fps_frames += 1;
                let elapsed = self.vibe_fps_since.elapsed();
                if elapsed >= Duration::from_secs(1) {
                    self.vibe_actual_fps = ((self.vibe_fps_frames as f64) / elapsed.as_secs_f64())
                        .round() as u32;
                    self.vibe_fps_frames = 0;
                    self.vibe_fps_since = Instant::now();
                }
            }
            // VSync-спин только при активном окне и воспроизведении; при троттлинге кадров UI будится по tick/wake
            if win_focused && self.state.playing && !self.vibe_vsync_armed.get() {
                schedule_vibe_vsync(
                    window,
                    cx.entity(),
                    self.vibe.clone(),
                    self.vibe_vsync_armed.clone(),
                );
            }
        }
        for old in self.pending_drop_vibe.drain(..) {
            let _ = window.drop_image(old);
        }
        for old in self.covers.take_dropped() {
            let _ = window.drop_image(old);
        }
        for old in ui::take_dropped_wave_banners() {
            let _ = window.drop_image(old);
        }
        let is_logged_in = self.api.is_some();

        div()
            .id("ym-root")
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(c(theme::BG_BASIC))
            .text_color(c(theme::TEXT_PRIMARY))
            .font_family(theme::FONT_TEXT)
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::on_key_down))
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
                if this.dragging_volume {
                    if let Some(b) = this.volume_bar_bounds.get() {
                        let h = f32::from(b.size.height).max(1.0);
                        let y =
                            1.0 - (f32::from(ev.position.y - b.origin.y) / h).clamp(0.0, 1.0);
                        this.set_volume_live(y);
                        cx.notify();
                    }
                } else if this.eq_dragging_preamp {
                    if let Some(b) = this.eq_preamp_bounds.get() {
                        let thumb_d = ui::drawers::EQ_THUMB_D;
                        let thumb_r = thumb_d * 0.5;
                        let usable = (f32::from(b.size.height) - thumb_d).max(1.0);
                        let y = 1.0
                            - ((f32::from(ev.position.y - b.origin.y) - thumb_r) / usable)
                                .clamp(0.0, 1.0);
                        let val = ((0.5 + y) * 100.0).round() / 100.0;
                        this.config.eq_preamp = val.clamp(0.5, 1.5);
                        this.config.eq_on = true;
                        this.apply_eq_live();
                        cx.notify();
                    }
                } else if let Some(i) = this.eq_dragging_band {
                    if let Some(b) = this.eq_band_bounds[i].get() {
                        let thumb_d = ui::drawers::EQ_THUMB_D;
                        let thumb_r = thumb_d * 0.5;
                        let usable = (f32::from(b.size.height) - thumb_d).max(1.0);
                        let y = 1.0
                            - ((f32::from(ev.position.y - b.origin.y) - thumb_r) / usable)
                                .clamp(0.0, 1.0);
                        let db = ((y * 24.0 - 12.0) * 10.0).round() * 0.1;
                        this.config.eq_gains[i] = db.clamp(-12.0, 12.0);
                        this.config.eq_preset = 0;
                        this.config.eq_on = true;
                        this.apply_eq_live();
                        cx.notify();
                    }
                } else if let Some(slider) = this.settings_dragging_slider {
                    if let Some(b) = this.settings_slider_bounds[slider as usize].get() {
                        let w = f32::from(b.size.width).max(1.0);
                        let t = (f32::from(ev.position.x - b.origin.x) / w).clamp(0.0, 1.0);
                        this.apply_settings_slider_live(slider, t);
                        cx.notify();
                    }
                } else if let Some(drag) = this.scrollbar_drag.as_ref() {
                    drag.apply_y(f32::from(ev.position.y));
                    this.notify_scroll_activity();
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    let mut changed = false;
                    if this.dragging_volume {
                        this.dragging_volume = false;
                        this.config.save();
                        changed = true;
                    }
                    if this.eq_dragging_band.is_some() || this.eq_dragging_preamp {
                        this.eq_dragging_band = None;
                        this.eq_dragging_preamp = false;
                        this.config.save();
                        changed = true;
                    }
                    if this.settings_dragging_slider.take().is_some() {
                        this.mod_settings.clamp();
                        this.mod_settings.save();
                        changed = true;
                    }
                    if this.scrollbar_drag.take().is_some() {
                        changed = true;
                    }
                    if changed {
                        cx.notify();
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    let mut changed = false;
                    if this.dragging_volume {
                        this.dragging_volume = false;
                        this.config.save();
                        changed = true;
                    }
                    if this.eq_dragging_band.is_some() || this.eq_dragging_preamp {
                        this.eq_dragging_band = None;
                        this.eq_dragging_preamp = false;
                        this.config.save();
                        changed = true;
                    }
                    if this.settings_dragging_slider.take().is_some() {
                        this.mod_settings.clamp();
                        this.mod_settings.save();
                        changed = true;
                    }
                    if this.scrollbar_drag.take().is_some() {
                        changed = true;
                    }
                    if changed {
                        cx.notify();
                    }
                }),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.track_menu_open {
                        this.track_menu_open = false;
                        this.track_menu_submenu = None;
                        cx.notify();
                    }
                }),
            )
            .child(ui::render_titlebar(self, window, cx))
            .child(if !is_logged_in {
                ui::pages::render_login(self, cx).into_any_element()
            } else if self.fullscreen_vibe {
                ui::drawers::render_fullscreen_vibe(self, cx).into_any_element()
            } else {
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .px(px(8.0))
                    .pb(px(8.0))
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .flex()
                            .flex_row()
                            .gap(px(8.0))
                            .child(ui::sidebar::render_sidebar(self, cx))
                            .child(
                                div()
                                    .relative()
                                    .flex_1()
                                    .min_w_0()
                                    .min_h_0()
                                    .flex()
                                    .flex_col()
                                    .bg(c(theme::BG_CONTENT))
                                    .rounded(theme::radius_xl())
                                    .border_1()
                                    .border_color(theme::border_subtle())
                                    .overflow_hidden()
                                    .child(ui::render_page_content(self, cx))
                                    // Вертикальный скроллбар 5.84.1 справа для всех страниц без sticky-шапки
                                    // (у Search и Collection свой скроллбар строго под sticky-шапкой!)
                                    .when(
                                        !matches!(self.page, Page::Search | Page::Collection),
                                        |el| {
                                            el.child(ui::scrollbar::render_vertical_scrollbar(
                                                self,
                                                "main-sb",
                                                &self.main_scroll,
                                                cx,
                                            ))
                                        },
                                    )
                                    .when(self.wave_settings_open, |el| {
                                        el.child(ui::drawers::render_wave_settings_modal(self, cx))
                                    })
                                    .when(self.eq_modal_open || self.anim_eq_pop > 0.01, |el| {
                                        el.child(ui::drawers::render_audio_eq_modal(self, cx))
                                    }),
                            )
                            .when(
                                matches!(self.drawer, RightDrawer::Queue | RightDrawer::Lyrics),
                                |el| el.child(ui::drawers::render_right_drawer(self, cx)),
                            ),
                    )
                    .child(ui::player_bar::render_player_bar(self, cx))
                    .when_some(self.bar_below.as_ref(), |el, banner| {
                        el.child(ui::account_menu::render_bar_below(banner, cx))
                    })
                    .into_any_element()
            })
            // Плавающая правая карточка «О треке» (`TrackAboutModalDesktop`, 430px)
            .when(
                is_logged_in
                    && (self.drawer == RightDrawer::TrackInfo || self.anim_track_panel > 0.01),
                |el| el.child(ui::track_panel::render_track_panel(self, cx)),
            )
            // Поповер аккаунта (Яндекс ID), заякорен снизу слева над аватаром
            .when(
                is_logged_in && (self.account_menu_open || self.anim_account_pop > 0.01),
                |el| el.child(ui::account_menu::render_account_menu(self, cx)),
            )
            // Полноэкранный плеер с очередью (`FullscreenPlayerDesktop` + `PlayQueue_root__ponhw`)
            .when(
                is_logged_in && (self.queue_fullscreen || self.anim_queue_fs > 0.01),
                |el| el.child(ui::queue::render_fullscreen_queue(self, cx)),
            )
            // Плавный полноэкранный оверлей текста песни (выезжает снизу вверх / съезжает вниз!)
            .when(
                is_logged_in && (self.lyrics_fullscreen || self.anim_lyrics_open > 0.005),
                |el| el.child(ui::drawers::render_fullscreen_lyrics(self, cx)),
            )
            // Контекстное меню трека (`...`) всегда ПОВЕРХ полноэкранного плеера и очереди (не закрывает их!)
            .when(
                is_logged_in
                    && (self.row_menu_track.is_some() || self.anim_track_menu_pop > 0.01),
                |el| el.child(ui::drawers::render_row_track_menu(self, cx)),
            )
            // Контекстное меню карточки/страницы сущности (`...` на альбомах, плейлистах и артистах)
            .when(is_logged_in && self.entity_menu.is_some(), |el| {
                el.child(ui::render_entity_menu(self, cx))
            })
            // Тултип иконки свёрнутого сайдбара (вне `overflow_hidden` сайдбара!)
            .when(
                is_logged_in && self.sidebar_collapsed && !self.fullscreen_vibe,
                |el| {
                    el.when_some(self.sidebar_tooltip, |d, (label, y_px)| {
                        d.child(
                            div()
                                .id("sidebar-tooltip-pill")
                                .absolute()
                                .left(px(self.anim_sidebar_w + 10.0))
                                .top(px(y_px))
                                .px(px(12.0))
                                .py(px(6.0))
                                .rounded(theme::radius_m())
                                .bg(c(0x262626))
                                .border_1()
                                .border_color(theme::border_popover())
                                .shadow(vec![gpui::BoxShadow {
                                    color: ca(0x000000, 0x88).into(),
                                    offset: gpui::point(px(0.0), px(4.0)),
                                    blur_radius: px(14.0),
                                    spread_radius: px(0.0),
                                    inset: false,
                                }])
                                .text_size(px(13.0))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(c(theme::TEXT_WHITE))
                                .child(label),
                        )
                    })
                },
            )
            // Единая система уведомлений 5.84.1 (`BaseNotification_root__FwcCd`: 40×40 обложка/иконка + текст + ссылка + крестик)
            .when_some(self.notification.clone(), |el, notif| {
                let toast_t = self.anim_toast.clamp(0.0, 1.0);
                let slide_y = (1.0 - toast_t) * 10.0;
                let link_page = notif.link_page.clone();
                el.child(
                    div()
                        .id("app-notification-wrap")
                        .absolute()
                        .bottom(px(96.0 - slide_y))
                        .left_0()
                        .right_0()
                        .flex()
                        .justify_center()
                        .opacity(toast_t)
                        .child(
                            div()
                                .id("app-notification-card")
                                .occlude()
                                .min_w(px(360.0))
                                .max_w(px(540.0))
                                .p(px(8.0))
                                .pr(px(12.0))
                                .rounded(px(12.0))
                                .bg(c(0x222222))
                                .border_1()
                                .border_color(ca(0xffffff, 0x14))
                                .shadow(vec![gpui::BoxShadow {
                                    color: ca(0x000000, 0x66).into(),
                                    offset: gpui::point(px(0.0), px(4.0)),
                                    blur_radius: px(16.0),
                                    spread_radius: px(0.0),
                                    inset: false,
                                }])
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(12.0))
                                .child(match notif.icon {
                                    ToastIcon::Cover(ref url) => ui::cover_box(
                                        self,
                                        url.as_deref(),
                                        40.0,
                                        px(6.0),
                                        yamusic_core::data::images::Ask::Never,
                                    ),
                                    ToastIcon::Icon { name, dimmed } => div()
                                        .size(px(40.0))
                                        .rounded(px(6.0))
                                        .bg(ca(0xffffff, 0x0a))
                                        .flex_none()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(ui::icon(
                                            name,
                                            22.0,
                                            if dimmed {
                                                ca(0xffffff, 0x70)
                                            } else {
                                                c(0xe6e6e6)
                                            },
                                        ))
                                        .into_any_element(),
                                })
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .flex()
                                        .flex_row()
                                        .flex_wrap()
                                        .items_center()
                                        .text_size(px(theme::TEXT_LABEL_M))
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .text_color(if notif.highlight.is_some() {
                                            ca(0xffffff, 0x90)
                                        } else {
                                            c(0xe6e6e6)
                                        })
                                        .child(notif.prefix)
                                        .when_some(notif.highlight, |row, hl| {
                                            row.child(
                                                div()
                                                    .max_w(px(180.0))
                                                    .truncate()
                                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                                    .text_color(c(0xe6e6e6))
                                                    .child(hl),
                                            )
                                        })
                                        .when(!notif.suffix.is_empty(), |row| {
                                            row.child(notif.suffix)
                                        })
                                        .when_some(notif.link_label, |row, lbl| {
                                            row.child(
                                                div()
                                                    .id("notif-link")
                                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                                    .text_color(c(0xe6e6e6))
                                                    .hover(|s| s.text_color(c(theme::YELLOW)))
                                                    .cursor_pointer()
                                                    .when_some(link_page, |btn, pg| {
                                                        btn.on_click(cx.listener(
                                                            move |this, _, _, cx| {
                                                                this.notification = None;
                                                                this.navigate(pg.clone());
                                                                cx.notify();
                                                            },
                                                        ))
                                                    })
                                                    .child(lbl),
                                            )
                                        }),
                                )
                                .child(
                                    div()
                                        .id("app-notification-close")
                                        .size(px(28.0))
                                        .flex_none()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.notification = None;
                                            cx.notify();
                                        }))
                                        .child(ui::icon("close_xxs", 14.0, ca(0xffffff, 0x80))),
                                ),
                        ),
                )
            })
            .when_some(self.status_toast.as_ref(), |el, (msg, _)| {
                el.child(
                    div()
                        .absolute()
                        .bottom(px(88.0))
                        .right(px(24.0))
                        .px(px(16.0))
                        .py(px(10.0))
                        .rounded(theme::radius_l())
                        .bg(c(theme::BG_POPOVER))
                        .border_1()
                        .border_color(theme::border_medium())
                        .text_size(px(13.0))
                        .text_color(c(theme::TEXT_WHITE))
                        .child(msg.clone()),
                )
            })
    }
}
