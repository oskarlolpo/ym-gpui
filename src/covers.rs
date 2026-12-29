//! Ограниченный кэш обложек (до 240 штук в RAM) поверх `yamusic_core::data::images::Loader`.
//! Пины (`Ask::Never`) никогда не вытесняются из кэша, чтобы сайдбар не мигал серыми нотами.

use gpui::RenderImage;
use image::{Frame, RgbaImage};
use smallvec::smallvec;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use yamusic_core::data::images::{Ask, Loader, RgbaImage as CoreRgba};

const MAX_CACHED_COVERS: usize = 420;

#[derive(Clone)]
pub enum CoverState {
    Loading,
    Ready(Arc<RenderImage>),
    Failed,
}

#[derive(Default)]
struct CacheInner {
    map: HashMap<String, CoverState>,
    pinned: HashSet<String>,
    last_used: HashMap<String, u64>,
    insert_gen: u64,
    pending_drop: Vec<Arc<RenderImage>>,
}

impl CacheInner {
    fn queue_drop(&mut self, state: Option<CoverState>) {
        if let Some(CoverState::Ready(ri)) = state {
            self.pending_drop.push(ri);
        }
    }

    fn touch(&mut self, key: &str) {
        let g = self.insert_gen;
        if let Some(slot) = self.last_used.get_mut(key) {
            *slot = g;
        } else {
            self.last_used.insert(key.to_string(), g);
        }
    }

    fn evict_if_needed(&mut self) {
        // Вытесняем только по-настоящему старые обложки с прошлых экранов (старше хотя бы 32 новых загрузок),
        // чтобы 60 FPS hover-анимации и прокрутка никогда не выбивали видимые обложки.
        while self.last_used.len() > MAX_CACHED_COVERS {
            let candidate = self
                .last_used
                .iter()
                .filter(|(k, _)| {
                    !self.pinned.contains(*k)
                        && !matches!(self.map.get(*k), Some(CoverState::Loading))
                })
                .min_by_key(|(_, ts)| *ts)
                .map(|(k, ts)| (k.clone(), *ts));
            let Some((old, ts)) = candidate else {
                break;
            };
            if self.insert_gen.saturating_sub(ts) < 32 {
                break;
            }
            self.last_used.remove(&old);
            let removed = self.map.remove(&old);
            self.queue_drop(removed);
        }
    }

    fn insert(&mut self, key: String, state: CoverState) {
        self.insert_gen = self.insert_gen.wrapping_add(1);
        if !self.pinned.contains(&key) {
            self.touch(&key);
        }
        let prev = self.map.insert(key, state);
        self.queue_drop(prev);
        self.evict_if_needed();
    }
}

#[derive(Clone)]
pub struct CoverCache {
    loader: Loader,
    inner: Arc<Mutex<CacheInner>>,
}

impl CoverCache {
    pub fn new(on_update: impl Fn() + Send + Sync + 'static) -> Self {
        let inner = Arc::new(Mutex::new(CacheInner::default()));
        let inner_cb = inner.clone();
        let loader = Loader::new(move |key: String, img: Option<CoreRgba>| {
            let state = match img.and_then(core_to_render_image) {
                Some(ri) => CoverState::Ready(ri),
                None => CoverState::Failed,
            };
            inner_cb.lock().unwrap().insert(key, state);
            on_update();
        });
        Self { loader, inner }
    }

    /// Проверить кэш без постановки в сетевую очередь (для строк вне видимого окна прокрутки —
    /// полностью исключает вытеснение видимых обложек и мигание в больших списках вроде «Мне нравится»).
    pub fn peek(&self, url: &str, px: u32) -> Option<Arc<RenderImage>> {
        if url.is_empty() {
            return None;
        }
        let key = format!("{url}#{px}");
        let guard = self.inner.lock().unwrap();
        match guard.map.get(&key) {
            Some(CoverState::Ready(img)) => Some(img.clone()),
            _ => None,
        }
    }

    pub fn get(&self, url: &str, px: u32, ask: Ask) -> Option<Arc<RenderImage>> {
        if url.is_empty() {
            return None;
        }
        let key = format!("{url}#{px}");
        let mut guard = self.inner.lock().unwrap();
        if ask == Ask::Never {
            guard.pinned.insert(key.clone());
            guard.last_used.remove(&key);
        }
        if let Some(entry) = guard.map.get(&key).cloned() {
            if !guard.pinned.contains(&key) {
                guard.touch(&key);
            }
            return match entry {
                CoverState::Ready(img) => Some(img),
                CoverState::Loading | CoverState::Failed => None,
            };
        }
        guard.insert(key.clone(), CoverState::Loading);
        drop(guard);
        if let Some(dropped) = self.loader.enqueue(key, px, ask) {
            let mut g = self.inner.lock().unwrap();
            if !g.pinned.contains(&dropped) {
                g.last_used.remove(&dropped);
                let removed = g.map.remove(&dropped);
                g.queue_drop(removed);
            }
        }
        None
    }

    pub fn take_dropped(&self) -> Vec<Arc<RenderImage>> {
        let mut guard = self.inner.lock().unwrap();
        std::mem::take(&mut guard.pending_drop)
    }

    pub fn cancel_page(&self) {
        let dropped = self.loader.cancel_pending();
        if !dropped.is_empty() {
            let mut guard = self.inner.lock().unwrap();
            for k in dropped {
                if !guard.pinned.contains(&k) {
                    guard.last_used.remove(&k);
                    let removed = guard.map.remove(&k);
                    guard.queue_drop(removed);
                }
            }
        }
    }
}

fn core_to_render_image(core: CoreRgba) -> Option<Arc<RenderImage>> {
    let mut rgba = RgbaImage::from_raw(core.width, core.height, core.pixels)?;
    for pixel in rgba.pixels_mut() {
        pixel.0.swap(0, 2); // RGBA -> BGRA для GPUI RenderImage
    }
    Some(Arc::new(RenderImage::new(smallvec![Frame::new(rgba)])))
}
