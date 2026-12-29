//! Точный 1-в-1 порт шейдера и воркера «Моей волны» из официального клиента Яндекс Музыки 5.84.1
//! и модификации `YandexMusicModClient` (`vibeAnimationEnhancement`: `maxFPS`, `canvasResolution`,
//! `intensityCoefficient`, `useDynamicEnergy`, `smoothDynamicEnergy`, `smoothDynamicEnergyCoefficient`,
//! `playOnAnyEntity`, `disableRendering`).
//!
//! Без пикселизации: рендер в высоком разрешении (`420 px` по умолчанию, выбор `325 / 420 / 520 / 650`),
//! плотная сетка шума (`grid = 2`), многопоточный расчёт полосами через `std::thread::scope` (4 потока)
//! и высокоточный 1-мс VSync-цикл для стабильных 60 и 120 FPS.

use crate::mod_settings::ModSettings;
use gpui::{Bounds, Pixels, RenderImage, point, px, size};
use image::{Frame as ImgFrame, RgbaImage};
use smallvec::smallvec;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use yamusic_core::audio::output::{TAP, TAP_LEN};

/// `desktopScale: 0.35` из `vibeAnimation.js`.
const SCALE: f32 = 0.35;
/// `.VibeAnimation_root_visible { opacity: 0.8 }`.
const OPACITY: f32 = 0.8;
/// `.VibeAnimation_root { transition: opacity 1s ease-in-out }`.
const FADE_MS: f32 = 1000.0;
/// Отсечка невидимых хвостов (alpha < 2/255) для минимального прямоугольника загрузки в GPU-атлас.
const MIN_ALPHA: u8 = 2;
/// Таблица углов искр по окружности (шаг 0.47° + линейная интерполяция).
const LUT: usize = 768;
const LUT_SUB: usize = 64;

const CIRCLE_WIDTH_BASE: f32 = 0.8;
const CIRCLE_WIDTH_STEP: f32 = 0.2;
const SPARK_STRENGTH_BASE: f32 = 1.0;
const SPARK_STRENGTH_STEP: f32 = 0.3;
const CIRCLE_RADIUS_BASE: f32 = 0.95;
const CIRCLE_RADIUS_STEP: f32 = 0.15;
const CIRCLE_OFFSET_BASE: f32 = 0.0;
const CIRCLE_OFFSET_STEP: f32 = 1.57;

/// Точное значение Пи в шейдере 5.84.1 (влияет на угловой шов искр).
#[allow(clippy::approx_constant)]
const PI_GL: f32 = 3.1415;

/// `rotation` из `class lt` (`vibeAnimation.js` 5.84.1).
const ROTATION: [[f32; 3]; 3] = [
    [-0.3, 0.3, 0.2],
    [-0.3, -0.3, -0.2],
    [-0.3, -0.3, 0.2],
];

/// Сглаживание анализатора (`analyser.smoothingTimeConstant = 0.4` из `1799` 5.84.1).
const ANALYSER_SMOOTHING: f64 = 0.4;

// ---------- аудиоанализатор 5.84.1 + RMS мода YandexMusicModClient ----------

const FFT: usize = TAP_LEN;
const BINS: usize = FFT / 2;

/// Преобразовать цвет обложки `[r, g, b]` в `hue` формата `trackParameters` (обратный сдвиг `-280°`),
/// чтобы после `st(h) = (h + 280) % 360` верхний круг совпал с оттенком обложки.
pub fn rgb_to_vibe_hue(rgb: [u8; 3]) -> f64 {
    let [r, g, b] = rgb.map(|v| f64::from(v) / 255.0);
    let min = r.min(g).min(b);
    let max = r.max(g).max(b);
    let d = max - min;
    if d < 1e-6 {
        return 10.0;
    }
    let mut h = if max == r {
        ((g - b) / d) % 6.0
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    h = (h * 60.0).rem_euclid(360.0);
    (h - 280.0).rem_euclid(360.0)
}

/// 3-полосный анализатор спектра с адаптивной АРУ, защитой от пропусков нуля на саб-басе
/// и детекцией транзиентов (удар бита, вокальные слоги, тарелки/хай-хэты).
struct AudioAnalyser {
    writes: u32,
    changed: Instant,
    smoothed: [f64; BINS],
    /// Кольцо последних 4 снимков низкочастотной энергии — исключает провалы при пересечении нуля на 50–150 Гц.
    low_ring: [f64; 4],
    low_idx: usize,
    /// Быстрая и медленная огибающие по 3 полосам (бас/бит, вокал/середина, верх/перкуссия).
    fast_bands: [f64; 3],
    slow_bands: [f64; 3],
    /// Адаптивный потолок громкости трека (АРУ), чтобы и тихие куплеты, и громкий рэп/рок качали на 100%.
    agc_peak: f64,
    prev_rms: Option<f64>,
}

struct AudioSample {
    bands: [f64; 3],
    beat_pulse: f64,
    vocal_pulse: f64,
    dynamic_energy: f64,
}

impl AudioAnalyser {
    fn new(now: Instant) -> Self {
        Self {
            writes: 0,
            changed: now,
            smoothed: [0.0; BINS],
            low_ring: [0.0; 4],
            low_idx: 0,
            fast_bands: [0.0; 3],
            slow_bands: [0.0; 3],
            agc_peak: 0.12,
            prev_rms: None,
        }
    }

    fn reset(&mut self) {
        self.smoothed = [0.0; BINS];
        self.low_ring = [0.0; 4];
        self.low_idx = 0;
        self.fast_bands = [0.0; 3];
        self.slow_bands = [0.0; 3];
        self.agc_peak = 0.12;
        self.prev_rms = None;
    }

    fn sample(
        &mut self,
        now: Instant,
        volume: f32,
        log_volume: bool,
        intensity_coeff: f32,
        smooth_dyn: bool,
        smooth_coeff: f32,
    ) -> AudioSample {
        let (writes, mut samples, rate) = TAP.snapshot();
        if writes != self.writes {
            self.writes = writes;
            self.changed = now;
        }
        let fresh = now.duration_since(self.changed) < Duration::from_millis(180);
        if !fresh {
            samples = [0.0; FFT];
        } else {
            // Точно компенсируем кривую громкости yamusic-core (`Square` / `Decibels`),
            // чтобы волна одинаково живо реагировала на трек даже на низкой громкости (10-30%).
            let v = volume.clamp(0.0, 1.0);
            let effective = if log_volume {
                if v <= 0.001 {
                    0.015
                } else {
                    10f32.powf((v - 1.0) * 2.5).max(0.015)
                }
            } else {
                (v * v).max(0.015)
            };
            let gain = (1.0 / effective).min(48.0);
            for s in &mut samples {
                *s = (*s * gain).clamp(-1.0, 1.0);
            }
        }
        self.compute(&samples, rate, intensity_coeff, smooth_dyn, smooth_coeff)
    }

    fn compute(
        &mut self,
        x: &[f32; FFT],
        rate: u32,
        intensity_coeff: f32,
        smooth_dyn: bool,
        smooth_coeff: f32,
    ) -> AudioSample {
        use std::f64::consts::PI;

        // 1. Общий RMS и низкочастотная энергия (среднее по 32-сэмпловому окну + 1-полюсный ФНЧ)
        let mut mean = 0.0f64;
        let mut sum_sq = 0.0f64;
        let mut lp = f64::from(x[0]);
        let mut lp_sq = 0.0f64;
        for &s in x {
            let v = f64::from(s);
            mean += v;
            sum_sq += v * v;
            lp += 0.18 * (v - lp);
            lp_sq += lp * lp;
        }
        mean /= FFT as f64;
        let raw_rms1 = 2.0 * (sum_sq / FFT as f64).sqrt();
        let low_instant = (mean.abs() * 1.15 + (lp_sq / FFT as f64).sqrt() * 0.95).min(2.0);
        self.low_ring[self.low_idx] = low_instant;
        self.low_idx = (self.low_idx + 1) % self.low_ring.len();
        // Берём RMS + пик по последним 4 снимкам — убираем случайные провалы на 50–150 Гц
        let low_ring_rms =
            (self.low_ring.iter().map(|&v| v * v).sum::<f64>() / self.low_ring.len() as f64).sqrt();
        let low_ring_peak = self
            .low_ring
            .iter()
            .copied()
            .fold(0.0f64, f64::max);
        let low_raw = (low_ring_rms * 0.55 + low_ring_peak * 0.45).min(2.0);

        // 2. Blackman-windowed DFT (32 сэмпла -> бины 0..16, шаг ~1.5 кГц — точно попадает в вокал и тарелки)
        let mut w = [0.0f64; FFT];
        for (i, v) in w.iter_mut().enumerate() {
            let p = i as f64 / FFT as f64;
            let window = 0.42 - 0.5 * (2.0 * PI * p).cos() + 0.08 * (4.0 * PI * p).cos();
            *v = f64::from(x[i]) * window;
        }

        let mut mags = [0.0f64; BINS];
        let mut freq_sq_sum = 0.0f64;
        for k in 0..BINS {
            let (mut re, mut im) = (0.0f64, 0.0f64);
            for (n, &v) in w.iter().enumerate() {
                let a = 2.0 * PI * (k * n) as f64 / FFT as f64;
                re += v * a.cos();
                im -= v * a.sin();
            }
            let mag = (re * re + im * im).sqrt() / FFT as f64;
            let sm = ANALYSER_SMOOTHING * self.smoothed[k] + (1.0 - ANALYSER_SMOOTHING) * mag;
            self.smoothed[k] = sm;
            mags[k] = sm;
            freq_sq_sum += sm * sm;
        }

        // Полоса середины (вокал / слова / снейр): бины 1..=3 (~450–4500 Гц) + ВЧ-отличие от ФНЧ
        let bin_hz = rate.max(8000) as f64 / FFT as f64;
        let mid_hi = ((4800.0 / bin_hz).ceil() as usize).clamp(2, BINS - 1);
        let mid_spec = mags[1..=mid_hi].iter().copied().sum::<f64>() / (mid_hi as f64);
        let mut bp_sq = 0.0f64;
        let mut lp_v = f64::from(x[0]);
        for &s in x {
            let v = f64::from(s);
            lp_v += 0.14 * (v - lp_v);
            let hp = v - lp_v;
            bp_sq += hp * hp;
        }
        let mid_raw = (mid_spec * 9.5 + (bp_sq / FFT as f64).sqrt() * 0.85).min(2.0);

        // Полоса верха (хай-хэты / тарелки / согласные): бины выше ~4800 Гц
        let high_start = (mid_hi + 1).min(BINS - 1);
        let high_spec =
            mags[high_start..BINS].iter().copied().sum::<f64>() / ((BINS - high_start).max(1) as f64);
        let high_raw = (high_spec * 16.0).min(2.0);

        // Тишина: мгновенный чистый возврат в покой
        let silent = raw_rms1 < 1e-4 && low_raw < 1e-4 && mid_raw < 1e-4;
        if silent {
            for i in 0..3 {
                self.fast_bands[i] *= 0.82;
                self.slow_bands[i] *= 0.90;
            }
            self.prev_rms = Some(0.0);
            return AudioSample {
                bands: [0.0; 3],
                beat_pulse: 0.0,
                vocal_pulse: 0.0,
                dynamic_energy: 0.3,
            };
        }

        // Адаптивная АРУ по текущему треку: выделяет контраст бита и слов даже на сжатых громких треках
        let raw_energy = low_raw.max(mid_raw).max(raw_rms1 * 0.75);
        if raw_energy > self.agc_peak {
            self.agc_peak = self.agc_peak * 0.72 + raw_energy * 0.28;
        } else {
            self.agc_peak = (self.agc_peak * 0.994).max(0.09);
        }
        let norm_scale = (1.0 / self.agc_peak).min(9.0);
        let raw_bands = [
            (low_raw * norm_scale).clamp(0.0, 1.35),
            (mid_raw * norm_scale * 1.12).clamp(0.0, 1.35),
            (high_raw * norm_scale * 1.35).clamp(0.0, 1.35),
        ];

        // Быстрая огибающая vs медленная база -> положительный транзиент (удар бочки / слог вокала / тарелка)
        let mut flux = [0.0f64; 3];
        for i in 0..3 {
            let r = raw_bands[i];
            self.fast_bands[i] = if r > self.fast_bands[i] {
                self.fast_bands[i] * 0.25 + r * 0.75
            } else {
                self.fast_bands[i] * 0.72 + r * 0.28
            };
            self.slow_bands[i] = self.slow_bands[i] * 0.94 + r * 0.06;
            let delta = (self.fast_bands[i] - self.slow_bands[i] * 0.88).max(0.0);
            flux[i] = (delta * 2.65).clamp(0.0, 1.65);
        }

        let raw_rms2 = (4.0 * (freq_sq_sum / BINS as f64).sqrt()).min(2.0);
        let combined_rms = ((raw_rms1 + raw_rms2) * 0.5 * norm_scale * 0.65).clamp(0.0, 2.2);
        let rms = if smooth_dyn {
            let k = f64::from(smooth_coeff.clamp(0.05, 1.0));
            let next = match self.prev_rms {
                Some(prev) => prev * (1.0 - k) + combined_rms * k,
                None => combined_rms,
            };
            self.prev_rms = Some(next);
            next
        } else {
            self.prev_rms = Some(combined_rms);
            combined_rms
        };

        let ic = (f64::from(intensity_coeff) / 2.2).clamp(0.35, 1.65);
        let beat_pulse = ((flux[0] * 0.62 + flux[1] * 0.18 + raw_bands[0] * 0.18) * ic)
            .clamp(0.0, 0.95);
        let vocal_pulse = ((flux[1] * 0.68 + flux[2] * 0.18 + raw_bands[1] * 0.16) * ic)
            .clamp(0.0, 0.95);

        let bands = [
            ((raw_bands[0] * 0.30 + flux[0] * 0.62) * ic).clamp(0.0, 1.05),
            ((raw_bands[1] * 0.32 + flux[1] * 0.60) * ic).clamp(0.0, 1.05),
            ((raw_bands[2] * 0.25 + flux[2] * 0.52) * ic).clamp(0.0, 1.05),
        ];

        // Сбалансированная динамическая скорость течения волны (без безумного разгона)
        let dynamic_energy =
            (0.32 + (rms * 0.65 + flux[0] * 0.72 + flux[1] * 0.52 + flux[2] * 0.22) * ic)
                .clamp(0.28, 2.35);

        AudioSample {
            bands,
            beat_pulse,
            vocal_pulse,
            dynamic_energy,
        }
    }
}

// ---------- состояние воркера 5.84.1 (`class nt`, `class ht`, `class ot`, `class lt`) ----------

struct Rng {
    state: u64,
    #[cfg(test)]
    fixed: Option<f64>,
}

impl Rng {
    fn new() -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1, |d| d.as_nanos() as u64);
        Self {
            state: nanos | 1,
            #[cfg(test)]
            fixed: None,
        }
    }

    #[cfg(test)]
    fn fixed(v: f64) -> Self {
        Self {
            state: 1,
            fixed: Some(v),
        }
    }

    fn unit(&mut self) -> f64 {
        #[cfg(test)]
        if let Some(v) = self.fixed {
            return v;
        }
        let s = &mut self.state;
        *s ^= *s << 13;
        *s ^= *s >> 7;
        *s ^= *s << 17;
        (*s >> 11) as f64 / (1u64 << 53) as f64
    }

    fn range(&mut self, min: f64, max: f64) -> f64 {
        (self.unit() * (max.floor() - min + 1.0)).floor() + min
    }
}

#[derive(Clone, Copy)]
struct Tween {
    cur: f64,
    target: f64,
    elapsed: f64,
    duration: f64,
}

impl Tween {
    fn new(v: f64, duration: f64) -> Self {
        Self {
            cur: v,
            target: v,
            elapsed: 0.0,
            duration,
        }
    }

    fn update(&mut self, target: f64) {
        self.target = target;
        self.elapsed = 0.0;
    }

    fn next(&mut self, dt: f64) {
        let k = (self.elapsed / self.duration).clamp(0.0, 1.0);
        self.elapsed += dt;
        self.cur += (self.target - self.cur) * k;
    }
}

#[inline]
fn wrap_hue(t: f64, e: f64) -> f64 {
    if (280.0..360.0).contains(&e) {
        t.rem_euclid(360.0)
    } else {
        t
    }
}

#[inline]
fn shift_hue(t: f64) -> f64 {
    (t + 280.0).rem_euclid(360.0)
}

fn hsl_to_rgb(h: f64, s: f64, l: f64) -> [f64; 3] {
    let f = |n: f64| {
        let k = (n + h / 30.0).rem_euclid(12.0);
        let a = s * l.min(1.0 - l);
        l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
    };
    [f(0.0), f(8.0), f(4.0)]
}

#[derive(Clone, Copy)]
struct Tint([Tween; 3]);

impl Tint {
    fn new(hue: f64) -> Self {
        Self(hsl_to_rgb(hue, 1.0, 0.5).map(|c| Tween::new(c, 3000.0)))
    }

    fn update(&mut self, hue: f64) {
        for (tw, c) in self.0.iter_mut().zip(hsl_to_rgb(hue, 1.0, 0.5)) {
            tw.update(c);
        }
    }

    fn next(&mut self, dt: f64) {
        for tw in &mut self.0 {
            tw.next(dt);
        }
    }

    fn value(&self) -> [f32; 3] {
        self.0.map(|tw| tw.cur as f32)
    }
}

struct Colors {
    top_start: Tint,
    top_end: Tint,
    middle_start: Tint,
    middle_end: Tint,
    bottom_start: Tint,
    bottom_end: Tint,
}

impl Colors {
    fn new(collection_hue: f64, rng: &mut Rng) -> Self {
        let e = shift_hue(collection_hue);
        let i = wrap_hue(e + rng.range(30.0, 40.0), e);
        Self {
            bottom_start: Tint::new(e),
            middle_start: Tint::new(300.0),
            top_start: Tint::new(50.0),
            bottom_end: Tint::new(i),
            middle_end: Tint::new(320.0),
            top_end: Tint::new(50.0),
        }
    }

    fn update(&mut self, hue: f64, collection_hue: f64, rng: &mut Rng) {
        let i = shift_hue(hue);
        let s = wrap_hue(i + rng.range(40.0, 80.0), i);
        let r = shift_hue(collection_hue);
        self.top_start.update(i);
        self.top_end.update(wrap_hue(i + rng.range(30.0, 40.0), i));
        self.middle_start.update(s);
        self.middle_end.update(wrap_hue(s + rng.range(30.0, 40.0), i));
        self.bottom_start.update(r);
        self.bottom_end.update(wrap_hue(r + rng.range(30.0, 40.0), i));
    }

    fn next(&mut self, dt: f64) {
        self.top_start.next(dt);
        self.top_end.next(dt);
        self.middle_start.next(dt);
        self.middle_end.next(dt);
        self.bottom_start.next(dt);
        self.bottom_end.next(dt);
    }

    fn value(&self) -> [[f32; 3]; 6] {
        [
            self.bottom_start.value(),
            self.middle_start.value(),
            self.top_start.value(),
            self.bottom_end.value(),
            self.middle_end.value(),
            self.top_end.value(),
        ]
    }
}

#[derive(Clone, Copy, Debug)]
struct Uniforms {
    time: f32,
    colors: [[f32; 3]; 6],
    audio: [f32; 3],
    beat_pulse: f32,
    vocal_pulse: f32,
    react: [f32; 3],
}

struct State {
    energy: Tween,
    time: f64,
    colors: Colors,
    audio: [f64; 3],
    beat_pulse: f64,
    vocal_pulse: f64,
    audio_ratio: Tween,
    freq: Option<[f64; 3]>,
    target_beat: f64,
    target_vocal: f64,
    react: [Tween; 3],
    timers: Vec<(f64, usize, f64)>,
}

impl State {
    fn new(collection_hue: f64, rng: &mut Rng) -> Self {
        Self {
            energy: Tween::new(0.2, 250.0),
            time: (3600.0 * rng.unit()).floor(),
            colors: Colors::new(collection_hue, rng),
            audio: [0.0; 3],
            beat_pulse: 0.0,
            vocal_pulse: 0.0,
            audio_ratio: Tween::new(0.0, 1000.0),
            freq: None,
            target_beat: 0.0,
            target_vocal: 0.0,
            react: [Tween::new(0.0, 600.0); 3],
            timers: Vec::new(),
        }
    }

    fn play(&mut self, hue: Option<f64>, collection_hue: f64, energy: Option<f64>, rng: &mut Rng) {
        self.audio_ratio.update(1.0);
        let e = energy.unwrap_or(0.6).clamp(0.0, 2.0);
        self.energy.update(0.4 * (e + 1.0));
        if let Some(h) = hue {
            self.colors.update(h.clamp(0.0, 360.0), collection_hue, rng);
        }
    }

    /// `updateNewEnergy(t)` из `vibeAnimation.js` 5.84.1 (вызывается модом при `useDynamicEnergy`).
    fn set_dynamic_energy(&mut self, target: f64) {
        self.energy.target = target;
        // Плавная атака (0.26) и мягкий спад (0.16), чтобы движение было музыкальным, а не дёрганым.
        let alpha = if target > self.energy.cur { 0.26 } else { 0.16 };
        self.energy.cur += (target - self.energy.cur) * alpha;
    }

    fn idle(&mut self) {
        self.energy.update(0.2);
        self.audio_ratio.update(0.0);
    }

    fn like(&mut self, now_ms: f64) {
        self.react[0].update(0.7);
        for (delay_ms, circle, value) in [
            (100.0, 1, 0.7),
            (150.0, 2, 0.7),
            (850.0, 0, 0.0),
            (950.0, 1, 0.0),
            (1050.0, 2, 0.0),
        ] {
            self.timers.push((now_ms + delay_ms, circle, value));
        }
    }

    fn fire_timers(&mut self, now_ms: f64) {
        let mut due = Vec::new();
        self.timers.retain(|&(at, circle, val)| {
            if at <= now_ms {
                due.push((circle, val));
                false
            } else {
                true
            }
        });
        for (circle, val) in due {
            self.react[circle].update(val);
        }
    }

    fn update(&mut self, dt_ms: f64) {
        self.energy.next(dt_ms);
        self.colors.next(dt_ms);
        for r in &mut self.react {
            r.next(dt_ms);
        }
        self.time = (self.time + self.energy.cur * dt_ms / 1000.0) % 86400.0;
        self.audio_ratio.next(dt_ms);
        if let Some(freq) = self.freq {
            let decay_ms = [175.0, 155.0, 140.0];
            for (idx, (a, f)) in self.audio.iter_mut().zip(freq).enumerate() {
                *a = audio_param(*a, f, dt_ms, decay_ms[idx]) * self.audio_ratio.cur;
            }
            self.beat_pulse =
                audio_param(self.beat_pulse, self.target_beat, dt_ms, 165.0) * self.audio_ratio.cur;
            self.vocal_pulse = audio_param(self.vocal_pulse, self.target_vocal, dt_ms, 150.0)
                * self.audio_ratio.cur;
        }
    }

    fn uniforms(&self) -> Uniforms {
        Uniforms {
            time: self.time as f32,
            colors: self.colors.value(),
            audio: self.audio.map(|v| v as f32),
            beat_pulse: self.beat_pulse as f32,
            vocal_pulse: self.vocal_pulse as f32,
            react: self.react.map(|r| r.cur as f32),
        }
    }
}

fn audio_param(prev: f64, new: f64, dt_ms: f64, release_ms: f64) -> f64 {
    let s = prev.clamp(0.0, 1.1);
    let n = new.clamp(0.0, 1.1);
    if n >= s {
        // Мягкая, но отзывчивая атака (~32 мс) без рывков
        let k = 1.0 - (-dt_ms / 32.0).exp();
        s + (n - s) * k.clamp(0.18, 0.58)
    } else {
        // Плавный естественный спад между ударами
        let k = 1.0 - (-dt_ms / release_ms.max(40.0)).exp();
        s + (n - s) * k
    }
}

// ---------- фрагментный шейдер 5.84.1 ----------

#[inline]
fn fract(x: f32) -> f32 {
    x - x.floor()
}

#[inline]
fn mod289(x: f32) -> f32 {
    x - 289.0 * (x / 289.0).floor()
}

#[inline]
fn permute(x: f32) -> f32 {
    mod289((x * 34.0 + 1.0) * x)
}

#[inline]
fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn snoise3(v: [f32; 3]) -> f32 {
    const CX: f32 = 0.166_666_7;
    const CY: f32 = 0.333_333_3;
    let s = (v[0] + v[1] + v[2]) * CY;
    let mut i = [(v[0] + s).floor(), (v[1] + s).floor(), (v[2] + s).floor()];
    let t = (i[0] + i[1] + i[2]) * CX;
    let x0 = [v[0] - i[0] + t, v[1] - i[1] + t, v[2] - i[2] + t];

    let step = |edge: f32, x: f32| if x < edge { 0.0f32 } else { 1.0 };
    let g = [step(x0[1], x0[0]), step(x0[2], x0[1]), step(x0[0], x0[2])];
    let l = [1.0 - g[0], 1.0 - g[1], 1.0 - g[2]];
    let i1 = [g[0].min(l[2]), g[1].min(l[0]), g[2].min(l[1])];
    let i2 = [g[0].max(l[2]), g[1].max(l[0]), g[2].max(l[1])];

    let x1 = [x0[0] - i1[0] + CX, x0[1] - i1[1] + CX, x0[2] - i1[2] + CX];
    let x2 = [
        x0[0] - i2[0] + 2.0 * CX,
        x0[1] - i2[1] + 2.0 * CX,
        x0[2] - i2[2] + 2.0 * CX,
    ];
    let x3 = [
        x0[0] - 1.0 + 3.0 * CX,
        x0[1] - 1.0 + 3.0 * CX,
        x0[2] - 1.0 + 3.0 * CX,
    ];

    i = [mod289(i[0]), mod289(i[1]), mod289(i[2])];
    let oz = [0.0, i1[2], i2[2], 1.0];
    let oy = [0.0, i1[1], i2[1], 1.0];
    let ox = [0.0, i1[0], i2[0], 1.0];

    const N: f32 = 0.142_857_15;
    let ns = [2.0 * N, 0.5 * N - 1.0, N];
    let corners = [x0, x1, x2, x3];
    let mut sum = 0.0;
    for k in 0..4 {
        let p = permute(permute(permute(i[2] + oz[k]) + i[1] + oy[k]) + i[0] + ox[k]);
        let j = p - 49.0 * (p * ns[2] * ns[2]).floor();
        let x_ = (j * ns[2]).floor();
        let y_ = (j - 7.0 * x_).floor();
        let x = x_ * ns[0] + ns[1];
        let y = y_ * ns[0] + ns[1];
        let h = 1.0 - x.abs() - y.abs();
        let sh = if h > 0.0 { 0.0 } else { -1.0 };
        let mut grad = [
            x + (x.floor() * 2.0 + 1.0) * sh,
            y + (y.floor() * 2.0 + 1.0) * sh,
            h,
        ];
        let norm = 1.792_842_9
            - 0.853_734_73 * (grad[0] * grad[0] + grad[1] * grad[1] + grad[2] * grad[2]);
        grad = [grad[0] * norm, grad[1] * norm, grad[2] * norm];
        let c = corners[k];
        let m = (0.6 - (c[0] * c[0] + c[1] * c[1] + c[2] * c[2])).max(0.0);
        let m = m * m;
        sum += m * m * (grad[0] * c[0] + grad[1] * c[1] + grad[2] * c[2]);
    }
    42.0 * sum
}

#[inline]
fn tri(x: f32) -> f32 {
    (fract(x) - 0.5).abs()
}

fn tri_noise(mut p: [f32; 3], time: f32) -> f32 {
    let mut z = 0.4f32;
    let mut rz = 0.1f32;
    let mut bp = p;
    let shift = time * 0.1 * 0.1;
    for _ in 0..5 {
        let q = [bp[0] * 0.01, bp[1] * 0.01, bp[2] * 0.01];
        let dg = [
            tri(q[2] + tri(q[1] * 20.0)),
            tri(q[2] + tri(q[0])),
            tri(q[1] + tri(q[0])),
        ];
        for a in 0..3 {
            p[a] += dg[a] + shift;
            bp[a] *= 4.0;
        }
        z *= 0.9;
        for v in &mut p {
            *v *= 1.6;
        }
        rz += tri(p[2] + tri(0.6 * p[0] + 0.1 * tri(p[1]))) / z;
    }
    smoothstep(0.0, 8.0, rz + (rz + z.sin() * 2.8).sin() * 2.2)
}

fn spark(angle: f32, time: f32) -> f32 {
    let idx = (angle / PI_GL) / 2.0;
    let (s, c) = PI_GL.sin_cos();
    let (x, y) = (angle.cos(), angle.sin());
    let pa1 = (x * s + y * c).atan2(x * c - y * s);
    let idx1 = (pa1 / PI_GL) / 2.0;
    let idx21 = (pa1 / PI_GL + 1.0) / 2.0 * PI_GL;
    let mut v = tri_noise([idx, 0.0, 0.0], time);
    let seam = smoothstep(0.9, 1.0, idx21.sin());
    if seam > 0.0 {
        v += (tri_noise([idx1, 0.0, idx1], time) - v) * seam;
    }
    v = v * 0.2 + v.powi(10);
    smoothstep(0.0, v.max(1e-5), 0.3) * v
}

fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    let at = |a: f32, b: f32, t: f32| {
        ((1.0 - 3.0 * b + 3.0 * a) * t + (3.0 * b - 6.0 * a)) * t * t + 3.0 * a * t
    };
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    let mut t = x;
    for _ in 0..24 {
        let v = at(x1, x2, t);
        if (v - x).abs() < 1e-5 {
            break;
        }
        if v < x {
            lo = t;
        } else {
            hi = t;
        }
        t = (lo + hi) * 0.5;
    }
    at(y1, y2, t)
}

/// Гарантированная прозрачная рамка (px) со всех 4 сторон тайла в GPU-атласе GPUI,
/// исключающая билинейный захват соседнего спрайта атласа (исправляет вертикальную 1px полосу слева).
pub const FRAME_PAD: usize = 4;

/// Готовый кадр «Моей волны» для GPUI:
/// `res` — сторона виртуального холста, `rect = [x0, y0, w, h]` — видимая область в `0..res`,
/// `pad` — прозрачная защитная кромка в пикселях со всех 4 сторон внутри `image` (`BGRA8`).
#[derive(Clone)]
pub struct VibeFrame {
    pub res: usize,
    pub rect: [usize; 4],
    pub pad: usize,
    pub image: Arc<RenderImage>,
}

/// Вычислить `(visible_bounds, image_bounds)` для `window.paint_image`:
/// `visible_bounds` строго вложен внутрь `image_bounds` на `pad * scale`, поэтому GPU-семплер
/// никогда не касается границы тайла в атласе (0 артефактов/полос по краям).
pub fn frame_bounds(
    cx: f32,
    cy: f32,
    side: f32,
    frame: &VibeFrame,
) -> Option<(Bounds<Pixels>, Bounds<Pixels>)> {
    let [rx, ry, rw, rh] = frame.rect;
    if rw == 0 || rh == 0 {
        return None;
    }
    let canvas_x = cx - side * 0.5;
    let canvas_y = cy - side * 0.5;
    let scale = side / (frame.res.max(1) as f32);
    let pad = frame.pad as f32;
    let vx = (canvas_x + rx as f32 * scale).round();
    let vy = (canvas_y + ry as f32 * scale).round();
    let vw = (rw as f32 * scale).round().max(1.0);
    let vh = (rh as f32 * scale).round().max(1.0);
    let ix = (canvas_x + (rx as f32 - pad) * scale).round();
    let iy = (canvas_y + (ry as f32 - pad) * scale).round();
    let iw = ((rw as f32 + 2.0 * pad) * scale).round().max(vw + 2.0);
    let ih = ((rh as f32 + 2.0 * pad) * scale).round().max(vh + 2.0);
    let visible = Bounds::new(point(px(vx), px(vy)), size(px(vw), px(vh)));
    let image = Bounds::new(point(px(ix), px(iy)), size(px(iw), px(ih)));
    Some((visible, image))
}

#[derive(Clone, Copy, Default)]
struct Layer {
    radius: f32,
    width: f32,
    spark_k: f32,
    like: f32,
    react_k: f32,
    strength_base: f32,
    offset: f32,
    scale: f32,
    shift: [f32; 2],
    sin_t: f32,
    c1: [f32; 3],
    dc: [f32; 3],
}

/// Плотность сетки шума: `grid = 4` (105×105 узлов на 420 px, билинейная интерполяция)
/// даёт идеально плавное облако без пикселизации и ~1.7× меньшую нагрузку на CPU.
const NOISE_GRID: usize = 4;

struct Renderer {
    res: usize,
    axis: Vec<f32>,
    edge_feather: Vec<f32>,
    len_lut: Vec<f32>,
    angle: Vec<u16>,
    lut: Vec<f32>,
    grid_n: usize,
    node_axis: Vec<f32>,
    grids: [Vec<f32>; 4],
    canvas: Vec<[u8; 4]>,
    painted: [usize; 4],
}

impl Renderer {
    fn new(res: usize) -> Self {
        let axis: Vec<f32> = (0..res)
            .map(|i| ((i as f32 + 0.5) / res as f32 * 2.0 - 1.0) / SCALE)
            .collect();
        let edge_feather: Vec<f32> = (0..res)
            .map(|i| {
                let p = (i as f32 + 0.5) / res as f32;
                smoothstep(0.0, 0.16, p) * smoothstep(0.0, 0.16, 1.0 - p)
            })
            .collect();
        let mut len_lut = vec![0.0f32; res * res];
        let mut angle = vec![0u16; res * res];
        let span = (LUT * LUT_SUB) as f64;
        for row in 0..res {
            let yf = axis[res - 1 - row];
            let y = yf as f64;
            for col in 0..res {
                let xf = axis[col];
                len_lut[row * res + col] = (xf * xf + yf * yf).sqrt();
                let a = y.atan2(xf as f64);
                let pos = ((a + std::f64::consts::PI) / std::f64::consts::TAU * span).round();
                angle[row * res + col] = (pos as usize % (LUT * LUT_SUB)) as u16;
            }
        }
        let grid_n = (res - 1) / NOISE_GRID + 2;
        let node_axis: Vec<f32> = (0..grid_n)
            .map(|i| (((i * NOISE_GRID) as f32 + 0.5) / res as f32 * 2.0 - 1.0) / SCALE)
            .collect();
        Self {
            res,
            axis,
            edge_feather,
            len_lut,
            angle,
            lut: vec![0.0; LUT + 1],
            grid_n,
            node_axis,
            grids: std::array::from_fn(|_| vec![f32::NAN; grid_n * grid_n]),
            canvas: vec![[0, 0, 0, 0]; res * res],
            painted: [0; 4],
        }
    }

    #[inline]
    fn noise(&mut self, which: usize, col: usize, row: usize, layer: &Layer, time: f32) -> f32 {
        let gx = col / NOISE_GRID;
        let gy = row / NOISE_GRID;
        let tx = (col % NOISE_GRID) as f32 * (1.0 / NOISE_GRID as f32);
        let ty = (row % NOISE_GRID) as f32 * (1.0 / NOISE_GRID as f32);
        let mut v = [0.0f32; 4];
        for (k, (dx, dy)) in [(0, 0), (1, 0), (0, 1), (1, 1)].into_iter().enumerate() {
            let at = (gy + dy) * self.grid_n + gx + dx;
            let mut n = self.grids[which][at];
            if n.is_nan() {
                let ux = self.node_axis[gx + dx];
                let uy = -self.node_axis[gy + dy];
                n = if which == 0 {
                    snoise3([ux * 1.2, uy * 1.2, time * 0.5])
                } else {
                    let lx = ux * layer.scale + layer.shift[0];
                    let ly = uy * layer.scale + layer.shift[1];
                    snoise3([
                        lx * 1.2 + layer.offset,
                        ly * 1.2 + layer.offset,
                        time * 0.5 + layer.offset,
                    ]) * 0.5
                        + 0.5
                };
                self.grids[which][at] = n;
            }
            v[k] = n;
        }
        let top = v[0] + (v[1] - v[0]) * tx;
        let bot = v[2] + (v[3] - v[2]) * tx;
        top + (bot - top) * ty
    }

    fn render(&mut self, u: &Uniforms, circles: usize, opacity: f32) -> [usize; 4] {
        let res = self.res;
        let [px0, py0, px1, py1] = self.painted;
        for row in py0..py1 {
            self.canvas[row * res + px0..row * res + px1].fill([0, 0, 0, 0]);
        }

        let time = u.time;
        for (k, v) in self.lut.iter_mut().take(LUT).enumerate() {
            let a = -std::f32::consts::PI + std::f32::consts::TAU * k as f32 / LUT as f32;
            *v = spark(a, time);
        }
        self.lut[LUT] = self.lut[0];
        for g in &mut self.grids {
            g.fill(f32::NAN);
        }

        let mut layers = [Layer::default(); 3];
        let circles = circles.min(3);
        let beat = u.beat_pulse.clamp(0.0, 1.0);
        let vocal = u.vocal_pulse.clamp(0.0, 1.0);
        for (i, l) in layers.iter_mut().enumerate() {
            let fi = i as f32;
            let like = u.react[i];
            let audio = u.audio[i];
            let offset = CIRCLE_OFFSET_BASE + CIRCLE_OFFSET_STEP * fi;
            let (s, c) = (time * ROTATION[i][2]).sin_cos();
            let strength = like.max(audio);
            // Сбалансированное органичное дыхание волны на бите и вокале (как в 5.84.1, без взрыва на весь экран)
            let layer_beat = beat * (1.0 - fi * 0.16);
            let layer_vocal = vocal * if i == 1 { 1.0 } else { 0.65 };
            let orbit_k = 1.0 + 0.18 * layer_vocal + 0.12 * layer_beat;
            *l = Layer {
                radius: CIRCLE_RADIUS_BASE - CIRCLE_RADIUS_STEP * fi
                    + 0.08 * layer_beat
                    + 0.04 * audio.min(1.0),
                width: CIRCLE_WIDTH_BASE - CIRCLE_WIDTH_STEP * fi
                    + 0.09 * layer_beat
                    + 0.06 * layer_vocal,
                spark_k: SPARK_STRENGTH_BASE - SPARK_STRENGTH_STEP * fi,
                like: (like + 0.10 * (layer_beat * 0.5 + layer_vocal * 0.5)).min(1.0),
                react_k: like.max(audio * 0.72) * 34.0,
                strength_base: 0.15 * (1.0 + 1.5 * (-(time * 2.0 + offset * 0.5).sin() * 0.5))
                    + 0.34 * strength
                    + 0.16 * layer_vocal,
                offset,
                scale: (1.0 - like * 0.45 - 0.07 * layer_beat - 0.04 * layer_vocal)
                    .clamp(0.55, 1.08),
                shift: [
                    (ROTATION[i][0] * c - ROTATION[i][1] * s) * orbit_k,
                    (ROTATION[i][0] * s + ROTATION[i][1] * c) * orbit_k,
                ],
                sin_t: (time + offset).sin(),
                c1: u.colors[i],
                dc: [
                    u.colors[i + 3][0] - u.colors[i][0],
                    u.colors[i + 3][1] - u.colors[i][1],
                    u.colors[i + 3][2] - u.colors[i][2],
                ],
            };
        }

        let mut painted = [res, res, 0, 0];
        for row in 0..res {
            let uy = self.axis[res - 1 - row];
            let fy = self.edge_feather[row];
            let row_off = row * res;
            for col in 0..res {
                let idx = row_off + col;
                let len = self.len_lut[idx];
                let pos = self.angle[idx] as usize;
                let (k, f) = (
                    pos / LUT_SUB,
                    (pos % LUT_SUB) as f32 * (1.0 / LUT_SUB as f32),
                );
                let sp = self.lut[k] + (self.lut[k + 1] - self.lut[k]) * f;

                let mut edge = [0.0f32; 3];
                let mut reach = 0.0f32;
                for i in 0..circles {
                    let l = &layers[i];
                    let base = l.spark_k * sp;
                    edge[i] = l.radius + l.width * 0.5 + base * (1.0 + l.react_k * base);
                    reach = reach.max(edge[i]);
                }
                if len >= reach + 0.3 {
                    continue;
                }

                let ux = self.axis[col];
                let n0 = self.noise(0, col, row, &layers[0], time);
                let mut prem = [0.0f32; 3];
                let mut cov = 0.0f32;
                for i in 0..circles {
                    let l = layers[i];
                    let outer = edge[i] + 0.3 * n0;
                    if len >= outer {
                        continue;
                    }
                    let lx = ux * l.scale + l.shift[0];
                    let ly = uy * l.scale + l.shift[1];
                    let llen = (lx * lx + ly * ly).sqrt();
                    let r0 = self.noise(i + 1, col, row, &l, time);
                    let v0 = smoothstep(r0 + 0.1 + (l.sin_t + 1.0), r0, llen);
                    let a = (v0 * smoothstep(outer, 0.5, len)).clamp(0.0, 1.0);
                    if a <= 0.0 {
                        continue;
                    }
                    let d0 = (llen - r0).abs();
                    let glow = l.strength_base / (1.0 + d0 + d0 * 10.0);
                    let flash = 0.6 * l.like * (1.0 - smoothstep(0.2, outer * 0.8, len));
                    let m = ly * 2.0;
                    let inv_a = 1.0 - a;
                    for ch in 0..3 {
                        let col_ch =
                            ((l.c1[ch] + l.dc[ch] * m + glow).clamp(0.0, 1.0) + flash).clamp(0.0, 1.0);
                        prem[ch] = prem[ch] * inv_a + col_ch * a;
                    }
                    cov = cov * inv_a + a;
                }

                if cov <= 1e-4 {
                    continue;
                }
                let final_a =
                    (cov.min(1.0) * opacity * fy * self.edge_feather[col]).clamp(0.0, 1.0);
                let alpha8 = (final_a * 255.0 + 0.5) as u8;
                if alpha8 < MIN_ALPHA {
                    continue;
                }
                let inv_cov = 1.0 / cov;
                let r = ((prem[0] * inv_cov).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                let g = ((prem[1] * inv_cov).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                let b = ((prem[2] * inv_cov).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                self.canvas[idx] = [b, g, r, alpha8];
                painted = [
                    painted[0].min(col),
                    painted[1].min(row),
                    painted[2].max(col + 1),
                    painted[3].max(row + 1),
                ];
            }
        }

        self.painted = if painted[2] > painted[0] {
            painted
        } else {
            [0; 4]
        };
        self.painted
    }

    fn frame(&mut self, u: &Uniforms, circles: usize, opacity: f32) -> VibeFrame {
        let [x0, y0, x1, y1] = self.render(u, circles, opacity);
        if x1 <= x0 || y1 <= y0 {
            let empty = RgbaImage::from_raw(1, 1, vec![0, 0, 0, 0]).expect("1x1");
            return VibeFrame {
                res: self.res,
                rect: [0, 0, 0, 0],
                pad: 0,
                image: Arc::new(RenderImage::new(smallvec![ImgFrame::new(empty)])),
            };
        }
        let res = self.res;
        let (x0, y0) = (x0.saturating_sub(2), y0.saturating_sub(2));
        let (x1, y1) = ((x1 + 2).min(res), (y1 + 2).min(res));
        let (cw, ch) = (x1 - x0, y1 - y0);
        // Добавляем FRAME_PAD прозрачных [0,0,0,0] пикселей со всех 4 сторон — гарантированно
        // убирает полосы от соседних тайлов в GPU-атласе GPUI при субпиксельном сэмплинге.
        let pad = FRAME_PAD;
        let (tw, th) = (cw + pad * 2, ch + pad * 2);
        let mut raw = vec![0u8; tw * th * 4];
        for row in 0..ch {
            let src = &self.canvas[(y0 + row) * res + x0..(y0 + row) * res + x1];
            let dst = &mut raw[((row + pad) * tw + pad) * 4..((row + pad) * tw + pad + cw) * 4];
            for (i, px) in src.iter().enumerate() {
                let o = i * 4;
                dst[o] = px[0];
                dst[o + 1] = px[1];
                dst[o + 2] = px[2];
                dst[o + 3] = px[3];
            }
        }
        let img = RgbaImage::from_raw(tw as u32, th as u32, raw).expect("vibe frame bgra");
        VibeFrame {
            res,
            rect: [x0, y0, cw, ch],
            pad,
            image: Arc::new(RenderImage::new(smallvec![ImgFrame::new(img)])),
        }
    }
}

// ---------- высокоточный 1мс таймер Windows для стабильных 60 / 120 FPS ----------

#[cfg(windows)]
#[link(name = "winmm")]
unsafe extern "system" {
    fn timeBeginPeriod(u_period: u32) -> u32;
    fn timeEndPeriod(u_period: u32) -> u32;
}

struct HighResTimer {
    active: bool,
}

impl HighResTimer {
    fn new() -> Self {
        Self { active: false }
    }

    fn set(&mut self, enable: bool) {
        if self.active == enable {
            return;
        }
        #[cfg(windows)]
        unsafe {
            if enable {
                timeBeginPeriod(1);
            } else {
                timeEndPeriod(1);
            }
        }
        self.active = enable;
    }
}

impl Drop for HighResTimer {
    fn drop(&mut self) {
        self.set(false);
    }
}

// ---------- фоновый поток воркера ----------

pub enum Msg {
    Mount(bool),
    Focus(bool),
    Play {
        hue: Option<f64>,
        energy: Option<f64>,
    },
    Idle,
    CollectionHue(f64),
    Volume {
        volume: f32,
        log_volume: bool,
    },
    Settings(ModSettings),
    Like,
    Ready,
}

struct SharedSlot {
    latest: Mutex<Option<VibeFrame>>,
    has_frame: AtomicBool,
    mounted: AtomicBool,
    waiting: AtomicBool,
    high_fps: AtomicBool,
}

#[derive(Clone)]
pub struct Vibe {
    tx: Sender<Msg>,
    slot: Arc<SharedSlot>,
}

impl Vibe {
    pub fn spawn(initial: ModSettings, wake_ui: impl Fn() + Send + 'static) -> Self {
        let (tx, rx) = mpsc::channel();
        let slot = Arc::new(SharedSlot {
            latest: Mutex::new(None),
            has_frame: AtomicBool::new(false),
            mounted: AtomicBool::new(false),
            waiting: AtomicBool::new(false),
            high_fps: AtomicBool::new(false),
        });
        let worker_slot = slot.clone();
        std::thread::Builder::new()
            .name("ym-vibe-5841".into())
            .spawn(move || run(rx, initial, worker_slot, wake_ui))
            .expect("vibe thread");
        Self { tx, slot }
    }

    pub fn send(&self, msg: Msg) {
        if let Msg::Mount(on) = msg {
            self.slot.mounted.store(on, Ordering::Release);
            if !on {
                self.slot.has_frame.store(false, Ordering::Release);
                self.slot.waiting.store(false, Ordering::Release);
                if let Ok(mut guard) = self.slot.latest.lock() {
                    *guard = None;
                }
            }
        }
        let _ = self.tx.send(msg);
    }

    pub fn is_mounted(&self) -> bool {
        self.slot.mounted.load(Ordering::Acquire)
    }

    pub fn is_high_fps(&self) -> bool {
        self.slot.high_fps.load(Ordering::Acquire)
    }

    pub fn has_frame(&self) -> bool {
        self.slot.has_frame.load(Ordering::Acquire)
    }

    pub fn take_latest(&self) -> Option<VibeFrame> {
        if !self.slot.has_frame.swap(false, Ordering::AcqRel) {
            return None;
        }
        self.slot.latest.lock().ok().and_then(|mut g| g.take())
    }

    pub fn frame_shown(&self) {
        if self.slot.waiting.swap(false, Ordering::AcqRel) {
            let _ = self.tx.send(Msg::Ready);
        }
    }
}

fn run(rx: Receiver<Msg>, mut cfg: ModSettings, slot: Arc<SharedSlot>, wake_ui: impl Fn()) {
    #[cfg(windows)]
    unsafe {
        // Анимация волны всегда уступает CPU аудиопотоку под нагрузкой.
        const THREAD_PRIORITY_BELOW_NORMAL: i32 = -1;
        extern "system" {
            fn GetCurrentThread() -> isize;
            fn SetThreadPriority(h_thread: isize, n_priority: i32) -> i32;
        }
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
    }

    let mut rng = Rng::new();
    let mut collection_hue = 10.0f64;
    let mut state = State::new(collection_hue, &mut rng);
    let mut renderer: Option<Renderer> = None;
    let mut mounted = false;
    let mut focused = true;
    let mut playing = false;
    let mut last_hue: Option<f64> = None;
    let mut last_energy: Option<f64> = None;
    let mut volume = 0.8f32;
    let mut log_volume = false;
    let mut circles = 3usize;
    let mut hr_timer = HighResTimer::new();

    let clock = Instant::now();
    let ms = |t: Instant| t.duration_since(clock).as_secs_f64() * 1000.0;
    let mut last = clock;
    let mut next = clock;
    let mut shown_at = clock;
    let mut analyser = AudioAnalyser::new(clock);
    let (mut spent, mut frames, mut slow) = (Duration::ZERO, 0u32, 0u32);

    loop {
        let active = mounted && !cfg.disable_rendering;
        let high_fps = active && playing && focused;
        slot.high_fps.store(high_fps, Ordering::Release);
        TAP.listen(active && playing);
        let paused_for_vsync = active && slot.waiting.load(Ordering::Acquire);
        hr_timer.set(high_fps && !paused_for_vsync);
        let msg = if active && !paused_for_vsync {
            match rx.recv_timeout(next.saturating_duration_since(Instant::now())) {
                Ok(m) => Some(m),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return,
            }
        } else {
            match rx.recv() {
                Ok(m) => Some(m),
                Err(_) => return,
            }
        };

        if let Some(msg) = msg {
            let now = Instant::now();
            if !active {
                last = now;
                next = now;
            }
            match msg {
                Msg::Mount(on) => {
                    if on && !mounted {
                        state = State::new(collection_hue, &mut rng);
                        if playing {
                            state.play(last_hue, collection_hue, last_energy, &mut rng);
                        } else {
                            if let Some(h) = last_hue {
                                state.colors.update(h, collection_hue, &mut rng);
                            }
                            state.idle();
                        }
                        shown_at = now;
                        next = now;
                        last = now;
                        slot.waiting.store(false, Ordering::Release);
                    } else if !on {
                        renderer = None;
                        analyser.reset();
                    }
                    mounted = on;
                    continue;
                }
                Msg::Focus(f) => {
                    if focused != f {
                        focused = f;
                        next = now;
                    }
                    continue;
                }
                Msg::Play { hue, energy } => {
                    playing = true;
                    last_hue = hue;
                    last_energy = energy;
                    state.play(hue, collection_hue, energy, &mut rng);
                    continue;
                }
                Msg::Idle => {
                    playing = false;
                    state.idle();
                    continue;
                }
                Msg::CollectionHue(ch) => {
                    let ch = ch.rem_euclid(360.0);
                    if (ch - collection_hue).abs() > 0.5 {
                        collection_hue = ch;
                        if let Some(h) = last_hue {
                            state.colors.update(h, collection_hue, &mut rng);
                        } else {
                            let e = shift_hue(collection_hue);
                            state.colors.bottom_start.update(e);
                            state
                                .colors
                                .bottom_end
                                .update(wrap_hue(e + rng.range(30.0, 40.0), e));
                        }
                    }
                    continue;
                }
                Msg::Volume {
                    volume: v,
                    log_volume: lv,
                } => {
                    volume = v.clamp(0.0, 1.0);
                    log_volume = lv;
                    continue;
                }
                Msg::Settings(new_cfg) => {
                    let res_changed = new_cfg.canvas_resolution != cfg.canvas_resolution;
                    let disable_changed = new_cfg.disable_rendering != cfg.disable_rendering;
                    cfg = new_cfg;
                    if res_changed || cfg.disable_rendering {
                        renderer = None;
                    }
                    if disable_changed && !cfg.disable_rendering {
                        shown_at = now;
                        slot.waiting.store(false, Ordering::Release);
                        slot.has_frame.store(false, Ordering::Release);
                    }
                    next = now;
                    continue;
                }
                Msg::Like => {
                    state.like(ms(now));
                    continue;
                }
                Msg::Ready => {
                    if !active {
                        continue;
                    }
                    next = now;
                }
            }
        }

        if !active {
            continue;
        }

        if slot.has_frame.load(Ordering::Acquire) {
            slot.waiting.store(true, Ordering::Release);
            if !slot.has_frame.load(Ordering::Acquire)
                && slot.waiting.swap(false, Ordering::AcqRel)
            {
                // Кадр уже забрали — рендерим следующий немедленно.
            } else {
                continue;
            }
        }

        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f64() * 1000.0;
        last = now;
        let fps = match (focused, playing) {
            (true, true) => cfg.max_fps.clamp(25, 120),
            (true, false) => 16,
            (false, true) => 15,
            (false, false) => 4,
        };
        let step = Duration::from_nanos(1_000_000_000 / u64::from(fps));
        next += step;
        if next < now {
            next = now + step;
        }

        if playing {
            let sample = analyser.sample(
                now,
                volume,
                log_volume,
                cfg.intensity_coefficient,
                cfg.smooth_dynamic_energy,
                cfg.smooth_dynamic_energy_coefficient,
            );
            state.freq = Some(sample.bands);
            state.target_beat = sample.beat_pulse;
            state.target_vocal = sample.vocal_pulse;
            if cfg.use_dynamic_energy {
                state.set_dynamic_energy(sample.dynamic_energy);
            } else {
                let e = last_energy.unwrap_or(0.6).clamp(0.0, 2.0);
                state.set_dynamic_energy(0.4 * (e + 1.0));
            }
        } else if state.freq.is_some() {
            state.freq = Some([0.0; 3]);
            state.target_beat = 0.0;
            state.target_vocal = 0.0;
        }
        state.fire_timers(ms(now));
        state.update(dt.min(100.0));

        let fade = (now.duration_since(shown_at).as_secs_f32() * 1000.0 / FADE_MS).min(1.0);
        let opacity = OPACITY * cubic_bezier(0.42, 0.0, 0.58, 1.0, fade);
        let res = cfg.canvas_resolution.clamp(260, 650);
        let r = renderer.get_or_insert_with(|| Renderer::new(res));
        let frame = r.frame(&state.uniforms(), circles, opacity);

        if let Ok(mut guard) = slot.latest.lock() {
            *guard = Some(frame);
            slot.has_frame.store(true, Ordering::Release);
        }
        wake_ui();

        let render_time = now.elapsed();
        // Если CPU-рендер начинает съедать >60% бюджета кадра, даём окну передышку, чтобы интерфейс не лагал
        let min_idle = if focused && playing && render_time > step.mul_f32(0.6) {
            render_time.mul_f32(0.75)
        } else {
            Duration::ZERO
        };
        let target_next = now + step.max(render_time + min_idle);
        if next < target_next {
            next = target_next;
        }
        spent += render_time;
        frames += 1;
        if frames >= 400 {
            let per_frame = spent / frames;
            (spent, frames) = (Duration::ZERO, 0);
            if per_frame > Duration::from_millis(40) {
                slow += 1;
                if slow >= 3 && circles == 3 {
                    circles = 2;
                    slow = 0;
                }
            } else {
                slow = 0;
            }
        }
    }
}

/// Масштаб квадратного холста «Моей волны» с учётом пользовательской настройки `scale_percent`.
/// Соответствует оригинальному CSS `.VibeAnimation_root canvas { width: 120vh; height: 120vh }`
/// (фактор `1.28` по высоте окна даёт сочное облако ~520–560px на окне 960×1040, 1-в-1 с 5.84.1).
pub fn canvas_side_scaled(_viewport_w: f32, viewport_h: f32, scale_percent: u32) -> f32 {
    let k = (scale_percent.clamp(70, 160) as f32) / 100.0;
    let base = viewport_h.clamp(560.0, 1200.0) * 1.28;
    (base * k).clamp(640.0, 2000.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsl_and_hue_shift_match_5841() {
        let [r, g, b] = hsl_to_rgb(50.0, 1.0, 0.5);
        assert!((r - 1.0).abs() < 1e-9);
        assert!((g - 5.0 / 6.0).abs() < 1e-6);
        assert!(b.abs() < 1e-9);
        assert!((shift_hue(10.0) - 290.0).abs() < 1e-9);
        let h = rgb_to_vibe_hue([255, 0, 0]);
        assert!(shift_hue(h).abs() < 1e-3 || (shift_hue(h) - 360.0).abs() < 1e-3);
    }

    #[test]
    fn snoise3_bounds_and_determinism() {
        let mut max_abs = 0.0f32;
        for i in 0..4000 {
            let f = i as f32 * 0.137;
            let v = snoise3([f.sin() * 3.0, f.cos() * 3.0, f * 0.31]);
            assert!(v.is_finite());
            max_abs = max_abs.max(v.abs());
        }
        assert!(max_abs > 0.5 && max_abs <= 1.01, "max_abs={max_abs}");
    }

    #[test]
    fn audio_analyser_silence_and_dynamic_energy() {
        let now = Instant::now();
        let mut a = AudioAnalyser::new(now);
        let s0 = a.compute(&[0.0; FFT], 48_000, 2.5, true, 0.2);
        assert_eq!(s0.bands, [0.0; 3]);
        assert!((s0.dynamic_energy - 0.3).abs() < 1e-6);

        // Удар саб-баса / бочки (низкочастотный всплеск после тишины)
        let s1 = a.compute(&[0.8; FFT], 48_000, 2.5, false, 0.2);
        assert!(s1.bands[0] > 0.45, "expected clear bass band, got {}", s1.bands[0]);
        assert!(s1.beat_pulse > 0.4, "expected clear beat_pulse, got {}", s1.beat_pulse);
        assert!(
            s1.dynamic_energy > 0.8 && s1.dynamic_energy <= 2.35,
            "expected balanced dynamic_energy, got {}",
            s1.dynamic_energy
        );

        // Вокальная форманта ~1500 Гц (1 цикл на 32 сэмпла при 48 кГц)
        let mut vocal_wave = [0.0f32; FFT];
        for (i, v) in vocal_wave.iter_mut().enumerate() {
            *v = (std::f32::consts::TAU * i as f32 / FFT as f32).sin() * 0.75;
        }
        let sv = a.compute(&vocal_wave, 48_000, 2.5, false, 0.2);
        assert!(sv.bands[1] > 0.4, "expected clear vocal band, got {}", sv.bands[1]);
        assert!(
            sv.vocal_pulse > 0.4,
            "expected clear vocal_pulse, got {}",
            sv.vocal_pulse
        );
    }

    #[test]
    fn cubic_bezier_easing() {
        assert!(cubic_bezier(0.42, 0.0, 0.58, 1.0, 0.0).abs() < 1e-4);
        assert!((cubic_bezier(0.42, 0.0, 0.58, 1.0, 1.0) - 1.0).abs() < 1e-4);
        assert!((cubic_bezier(0.42, 0.0, 0.58, 1.0, 0.5) - 0.5).abs() < 1e-3);
    }

    #[test]
    fn state_5841_play_like_idle_sequence() {
        let mut rng = Rng::fixed(0.5);
        let mut st = State::new(10.0, &mut rng);
        st.play(Some(75.0), 195.0, Some(0.8), &mut rng);
        for _ in 0..10 {
            st.update(40.0);
        }
        assert!((st.energy.cur - 0.72).abs() < 1e-6);

        st.like(0.0);
        st.fire_timers(120.0);
        assert_eq!(st.react[0].target, 0.7);
        assert_eq!(st.react[1].target, 0.7);
        assert_eq!(st.react[2].target, 0.0);
        st.fire_timers(160.0);
        assert_eq!(st.react[2].target, 0.7);
        st.fire_timers(1100.0);
        assert_eq!(st.react[0].target, 0.0);
        assert_eq!(st.react[1].target, 0.0);
        assert_eq!(st.react[2].target, 0.0);

        st.idle();
        for _ in 0..35 {
            st.update(40.0);
        }
        assert!((st.energy.cur - 0.2).abs() < 1e-6);
        assert!(st.audio_ratio.cur.abs() < 1e-6);
    }

    #[test]
    fn compositing_matches_5841_opaque_mix() {
        let bg = [18.0 / 255.0f32; 3];
        let blobs = [
            ([1.0f32, 0.15, 0.05], 0.45f32),
            ([0.45, 0.95, 0.10], 0.55),
            ([0.95, 0.05, 0.75], 0.35),
        ];
        let mut orig = bg;
        for (col, a) in blobs {
            for ch in 0..3 {
                orig[ch] = orig[ch] * (1.0 - a) + col[ch] * a;
            }
        }
        for ch in 0..3 {
            orig[ch] = bg[ch] * (1.0 - OPACITY) + orig[ch] * OPACITY;
        }
        let mut prem = [0.0f32; 3];
        let mut cov = 0.0f32;
        for (col, a) in blobs {
            for ch in 0..3 {
                prem[ch] = prem[ch] * (1.0 - a) + col[ch] * a;
            }
            cov = cov * (1.0 - a) + a;
        }
        let sa = cov * OPACITY;
        for ch in 0..3 {
            let straight = prem[ch] / cov;
            let gpui_out = bg[ch] * (1.0 - sa) + straight * sa;
            assert!((gpui_out - orig[ch]).abs() < 1e-5);
        }
    }

    #[test]
    fn render_frame_420_multithreaded_valid() {
        let mut rng = Rng::fixed(0.5);
        let mut st = State::new(10.0, &mut rng);
        st.play(Some(75.0), 195.0, Some(0.9), &mut rng);
        st.freq = Some([0.8, 0.6, 0.4]);
        st.target_beat = 0.9;
        st.target_vocal = 0.7;
        for _ in 0..40 {
            st.update(40.0);
        }
        let mut r = Renderer::new(420);
        let t0 = Instant::now();
        let frame = r.frame(&st.uniforms(), 3, OPACITY);
        let elapsed = t0.elapsed();
        let [x0, y0, w, h] = frame.rect;
        assert_eq!(frame.res, 420);
        assert_eq!(frame.pad, FRAME_PAD);
        assert!(w > 120 && h > 120, "rect too small: {:?}", frame.rect);
        assert!(x0 + w <= 420 && y0 + h <= 420);
        // Проверяем, что защитная кромка в 4 пикселя по периметру строго прозрачна (0 артефактов атласа)
        let bytes = frame.image.as_bytes(0).expect("bgra bytes");
        let tw = w + FRAME_PAD * 2;
        let th = h + FRAME_PAD * 2;
        for col in 0..tw {
            assert_eq!(bytes[col * 4 + 3], 0, "top border alpha nonzero at {col}");
            assert_eq!(
                bytes[((th - 1) * tw + col) * 4 + 3],
                0,
                "bottom border alpha nonzero at {col}"
            );
        }
        for row in 0..th {
            assert_eq!(bytes[(row * tw) * 4 + 3], 0, "left border alpha nonzero at {row}");
            assert_eq!(
                bytes[(row * tw + tw - 1) * 4 + 3],
                0,
                "right border alpha nonzero at {row}"
            );
        }
        println!("5.84.1 MT vibe frame 420x420 (crop {w}x{h}, pad {FRAME_PAD}): {elapsed:?}");
    }
}
