//! Нативный Discord Rich Presence поверх локального IPC (`\\.\pipe\discord-ipc-0..9`).
//! 0 внешних крейтов, 0% CPU в покое (фоновый поток спит на `mpsc::Receiver::recv` / `recv_timeout`).
//! Совместим с `YandexMusicModClient` (`applicationIDForRPC = "1124055337234858005"`,
//! `activity.type = 2` Listening, `status_display_type`, обложка, таймстемпы, кнопки, AFK-таймер и reconnect).

use serde_json::json;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const DEFAULT_APP_ID: &str = "1124055337234858005";

#[derive(Clone, Debug, PartialEq)]
pub struct Presence {
    pub enabled: bool,
    pub app_id: String,
    pub track_id: String,
    pub title: String,
    pub version: String,
    pub artists: String,
    pub album: String,
    pub cover_url: Option<String>,
    pub playing: bool,
    pub position_secs: f32,
    pub duration_secs: f32,
    // Опции мода `discordRPC`
    pub status_display_type: u8,
    pub platform_ru: bool,
    pub show_album: bool,
    pub show_version: bool,
    pub show_small_icon: bool,
    pub show_buttons: bool,
    pub override_deep_links: bool,
    pub show_github_button: bool,
    pub afk_timeout_mins: u32,
    pub reconnect_interval_secs: u32,
}

#[derive(Clone)]
pub struct DiscordRpc {
    tx: Sender<Option<Presence>>,
}

impl DiscordRpc {
    pub fn spawn() -> Self {
        let (tx, rx) = mpsc::channel::<Option<Presence>>();
        let _ = std::thread::Builder::new()
            .name("ym-discord-rpc".into())
            .spawn(move || run_worker(rx));
        Self { tx }
    }

    pub fn update(&self, presence: Option<Presence>) {
        let _ = self.tx.send(presence);
    }
}

fn open_pipe() -> Option<File> {
    for i in 0..10 {
        let path = format!(r"\\.\pipe\discord-ipc-{i}");
        if let Ok(f) = OpenOptions::new().read(true).write(true).open(&path) {
            return Some(f);
        }
    }
    None
}

fn send_frame(pipe: &mut File, opcode: u32, payload: &serde_json::Value) -> std::io::Result<()> {
    let body = serde_json::to_vec(payload)?;
    let mut header = [0u8; 8];
    header[0..4].copy_from_slice(&opcode.to_le_bytes());
    header[4..8].copy_from_slice(&(body.len() as u32).to_le_bytes());
    pipe.write_all(&header)?;
    pipe.write_all(&body)?;
    pipe.flush()
}

fn read_frame(pipe: &mut File) -> std::io::Result<Vec<u8>> {
    let mut header = [0u8; 8];
    pipe.read_exact(&mut header)?;
    let len = u32::from_le_bytes([header[4], header[5], header[6], header[7]]) as usize;
    if len > 256 * 1024 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "ipc frame too large",
        ));
    }
    let mut buf = vec![0u8; len];
    pipe.read_exact(&mut buf)?;
    Ok(buf)
}

fn connect_and_handshake(app_id: &str) -> Option<File> {
    let mut pipe = open_pipe()?;
    let hs = json!({ "v": 1, "client_id": app_id });
    if send_frame(&mut pipe, 0, &hs).is_err() {
        return None;
    }
    let _ = read_frame(&mut pipe);
    Some(pipe)
}

fn clear_activity(pipe: &mut Option<File>, nonce: &mut u64) {
    if let Some(ref mut f) = pipe {
        let clear = json!({
            "cmd": "SET_ACTIVITY",
            "args": { "pid": std::process::id(), "activity": null },
            "nonce": nonce.to_string(),
        });
        *nonce = nonce.wrapping_add(1);
        if send_frame(f, 1, &clear).is_err() {
            *pipe = None;
        }
    }
}

fn run_worker(rx: mpsc::Receiver<Option<Presence>>) {
    let mut pipe: Option<File> = None;
    let mut connected_app_id = String::new();
    let mut last_try = Instant::now() - Duration::from_secs(300);
    let mut tried_once = false;
    let mut nonce: u64 = 1;
    let mut paused_deadline: Option<Instant> = None;

    loop {
        let msg = if let Some(deadline) = paused_deadline {
            let rem = deadline.saturating_duration_since(Instant::now());
            if rem.is_zero() {
                clear_activity(&mut pipe, &mut nonce);
                paused_deadline = None;
                continue;
            }
            match rx.recv_timeout(rem) {
                Ok(v) => v,
                Err(RecvTimeoutError::Timeout) => {
                    clear_activity(&mut pipe, &mut nonce);
                    paused_deadline = None;
                    continue;
                }
                Err(RecvTimeoutError::Disconnected) => break,
            }
        } else {
            match rx.recv() {
                Ok(v) => v,
                Err(_) => break,
            }
        };

        // Схлопываем очередь, если пришло несколько обновлений подряд
        let mut latest = msg;
        while let Ok(newer) = rx.try_recv() {
            latest = newer;
        }

        let Some(p) = latest.filter(|p| p.enabled) else {
            paused_deadline = None;
            clear_activity(&mut pipe, &mut nonce);
            continue;
        };

        // AFK-таймер при паузе
        if p.playing || p.afk_timeout_mins == 0 {
            paused_deadline = None;
        } else if paused_deadline.is_none() {
            paused_deadline = Some(Instant::now() + Duration::from_secs(u64::from(p.afk_timeout_mins) * 60));
        }

        let app_id = if p.app_id.trim().is_empty() {
            DEFAULT_APP_ID
        } else {
            p.app_id.trim()
        };

        if pipe.is_none() || connected_app_id != app_id {
            let same_app = connected_app_id == app_id;
            if same_app && tried_once {
                if p.reconnect_interval_secs == 0 {
                    continue;
                }
                if last_try.elapsed() < Duration::from_secs(u64::from(p.reconnect_interval_secs)) {
                    continue;
                }
            }
            last_try = Instant::now();
            tried_once = true;
            pipe = connect_and_handshake(app_id);
            connected_app_id = app_id.to_string();
        }

        let Some(ref mut f) = pipe else {
            continue;
        };

        let display_title = if p.show_version && !p.version.is_empty() {
            format!("{} ({})", p.title, p.version)
        } else {
            p.title.clone()
        };

        let mut activity = serde_json::Map::new();
        // Type 2 = Listening («Слушает Яндекс Музыку»)
        activity.insert("type".into(), json!(2));
        activity.insert(
            "status_display_type".into(),
            json!(p.status_display_type.min(2)),
        );
        activity.insert("details".into(), json!(truncate_rpc(&display_title, 128)));
        if !p.artists.is_empty() {
            activity.insert("state".into(), json!(truncate_rpc(&p.artists, 128)));
        }

        let mut assets = serde_json::Map::new();
        if let Some(ref cov) = p.cover_url {
            assets.insert("large_image".into(), json!(cov));
        }
        let platform_name = if p.platform_ru {
            "Яндекс Музыка 5.84.1"
        } else {
            "Yandex Music 5.84.1"
        };
        if p.show_album && !p.album.is_empty() {
            assets.insert("large_text".into(), json!(truncate_rpc(&p.album, 128)));
        } else {
            assets.insert("large_text".into(), json!(platform_name));
        }
        if p.show_small_icon {
            assets.insert(
                "small_image".into(),
                json!(if p.playing { "playing" } else { "paused" }),
            );
            assets.insert(
                "small_text".into(),
                json!(if p.playing {
                    if p.platform_ru { "Играет" } else { "Playing" }
                } else if p.platform_ru {
                    "На паузе"
                } else {
                    "Paused"
                }),
            );
        }
        activity.insert("assets".into(), serde_json::Value::Object(assets));

        if p.playing && p.duration_secs > 1.0 {
            let now_ms = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0);
            let start_ms = now_ms - (p.position_secs.max(0.0) * 1000.0) as i64;
            let end_ms = start_ms + (p.duration_secs * 1000.0) as i64;
            activity.insert(
                "timestamps".into(),
                json!({ "start": start_ms, "end": end_ms }),
            );
        }

        if p.show_buttons {
            let mut buttons = Vec::new();
            if !p.track_id.is_empty() {
                let url = if p.override_deep_links {
                    format!("https://music.yandex.ru/track/{}", p.track_id)
                } else {
                    format!("https://music.yandex.ru/track/{}?utm_source=discord", p.track_id)
                };
                buttons.push(json!({
                    "label": if p.platform_ru { "Открыть в Яндекс Музыке" } else { "Open in Yandex Music" },
                    "url": url,
                }));
            }
            if p.show_github_button {
                buttons.push(json!({
                    "label": if p.platform_ru { "Установить мод" } else { "Install Mod" },
                    "url": "https://github.com/TheKing-OfTime/YandexMusicModClient",
                }));
            }
            if !buttons.is_empty() {
                activity.insert("buttons".into(), serde_json::Value::Array(buttons));
            }
        }

        let msg = json!({
            "cmd": "SET_ACTIVITY",
            "args": {
                "pid": std::process::id(),
                "activity": serde_json::Value::Object(activity),
            },
            "nonce": nonce.to_string(),
        });
        nonce = nonce.wrapping_add(1);

        if send_frame(f, 1, &msg).is_err() {
            pipe = None;
        }
    }
}

fn truncate_rpc(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}
