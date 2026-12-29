//! Шифрование токена через Windows DPAPI и безопасный импорт из MixMode2 (только чтение).

use std::path::PathBuf;

#[cfg(windows)]
use base64::Engine as _;

/// Та же соль DPAPI, что в MixMode2 — позволяет бесшовно подхватить существующий токен.
#[cfg(windows)]
const ENTROPY: &[u8] = b"yamusic-lite token v1";

#[cfg(windows)]
mod dpapi {
    use super::ENTROPY;
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
    };

    fn blob(b: &[u8]) -> CRYPT_INTEGER_BLOB {
        CRYPT_INTEGER_BLOB {
            cbData: b.len() as u32,
            pbData: b.as_ptr() as *mut u8,
        }
    }

    fn take(out: CRYPT_INTEGER_BLOB) -> Vec<u8> {
        let v = unsafe { std::slice::from_raw_parts(out.pbData, out.cbData as usize) }.to_vec();
        unsafe { LocalFree(out.pbData as _) };
        v
    }

    pub fn protect(data: &[u8]) -> Option<Vec<u8>> {
        let (input, entropy) = (blob(data), blob(ENTROPY));
        let mut out = CRYPT_INTEGER_BLOB {
            cbData: 0,
            pbData: std::ptr::null_mut(),
        };
        let ok = unsafe {
            CryptProtectData(
                &input,
                std::ptr::null(),
                &entropy,
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        };
        (ok != 0).then(|| take(out))
    }

    pub fn unprotect(data: &[u8]) -> Option<Vec<u8>> {
        let (input, entropy) = (blob(data), blob(ENTROPY));
        let mut out = CRYPT_INTEGER_BLOB {
            cbData: 0,
            pbData: std::ptr::null_mut(),
        };
        let ok = unsafe {
            CryptUnprotectData(
                &input,
                std::ptr::null_mut(),
                &entropy,
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        };
        (ok != 0).then(|| take(out))
    }
}

pub fn seal(_name: &str, plain: &str) -> Option<String> {
    #[cfg(windows)]
    {
        dpapi::protect(plain.as_bytes())
            .map(|b| base64::engine::general_purpose::STANDARD.encode(b))
    }
    #[cfg(not(windows))]
    {
        let _ = plain;
        None
    }
}

pub fn open(sealed: &str) -> Option<String> {
    #[cfg(windows)]
    {
        let raw = base64::engine::general_purpose::STANDARD
            .decode(sealed.trim())
            .ok()?;
        String::from_utf8(dpapi::unprotect(&raw)?).ok()
    }
    #[cfg(not(windows))]
    {
        let _ = sealed;
        None
    }
}

pub fn forget(_name: &str) {}

pub fn app_data_dir() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("ym-gpui")
}

pub fn init_core_config() {
    let dir = app_data_dir();
    let cache_dir = dir.join("cache");
    yamusic_core::config::init(
        dir,
        cache_dir,
        yamusic_core::config::Secrets {
            open,
            seal,
            forget,
        },
    );
}

/// Если в собственном конфиге ym-gpui ещё нет токена, пробуем прочитать (read-only)
/// сохранённый DPAPI-токен из %APPDATA%\MixMode2\config.json, чтобы пользователь сразу вошёл.
pub fn try_import_existing_token() -> Option<(String, Option<String>)> {
    let base = std::env::var_os("APPDATA").map(PathBuf::from)?;
    for folder in ["MixMode2", "yamusic-rs"] {
        let path = base.join(folder).join("config.json");
        let Ok(raw) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) else {
            continue;
        };
        let access = v
            .get("token_sealed")
            .and_then(|s| s.as_str())
            .and_then(open)
            .or_else(|| {
                v.get("token")
                    .and_then(|s| s.as_str())
                    .filter(|s| !s.trim().is_empty())
                    .map(String::from)
            });
        if let Some(token) = access {
            let refresh = v
                .get("refresh_sealed")
                .and_then(|s| s.as_str())
                .and_then(open);
            return Some((token, refresh));
        }
    }
    None
}
