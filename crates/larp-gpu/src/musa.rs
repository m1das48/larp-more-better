const KEYS: [&str; 23] = [
    "ToneMapPeakNits",
    "ToneMapGameNits",
    "ToneMapUINits",
    "ToneMapType",
    "ToneMapGamutTarget",
    "ColorGradeExposure",
    "ColorGradeHighlightIntensity",
    "ColorGradeHighlightDefinition",
    "ColorGradeShadowBrightness",
    "ColorGradeShadowSoftness",
    "ColorGradeContrast",
    "ColorGradeSaturation",
    "ColorGradeBlowout",
    "ColorGradeDeepShadow",
    "ColorGradeStrength",
    "ColorGradeScotopicShiftStrength",
    "LocalExposureShadowContrast",
    "LocalExposureHighlightContrast",
    "LocalExposureDetailContrast",
    "FxBloomStrength",
    "FxLensFlareStrength",
    "FxDynamicGradientStrength",
    "FxVignetteStrength",
];
const DEFAULTS: [u16; 23] = [
    0, 155, 155, 2, 0, 100, 50, 50, 50, 50, 50, 50, 0, 0, 100, 100, 100, 100, 100, 100, 100, 100,
    100,
];
const MAX_INDEX: [u16; 23] = [
    9953, 452, 452, 4, 2, 200, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100,
    100, 100, 100, 100,
];
use std::io;
use std::path::PathBuf;
use std::sync::{OnceLock, RwLock};
#[path = "musa_config.rs"]
mod config;
pub(crate) use config::{active, directory};
pub(crate) const PROGRAMS: &[(&str, &str)] = include!("musa_programs.rs");

fn file() -> PathBuf {
    directory().with_file_name("renodx-musa.ini")
}

fn parse(text: &str) -> [u16; 23] {
    let mut result = DEFAULTS;
    for line in text.lines() {
        let Some((key, val)) = line.split_once('=') else {
            continue;
        };
        let Some(i) = KEYS.iter().position(|k| *k == key.trim()) else {
            continue;
        };
        let Ok(v) = val.trim().parse::<f32>() else {
            continue;
        };
        if !v.is_finite() {
            continue;
        }
        let index = match i {
            0 if v == 0. => 0.,
            0 if v >= 48. => v - 47.,
            0 => continue,
            1 | 2 => v - 48.,
            5 => v * 100.,
            _ => v,
        };
        if (0.0..=f32::from(MAX_INDEX[i]) + 0.001).contains(&index) {
            result[i] = index.round() as u16;
        }
    }
    result
}
fn values() -> &'static RwLock<[u16; 23]> {
    static VALUES: OnceLock<RwLock<[u16; 23]>> = OnceLock::new();
    VALUES.get_or_init(|| RwLock::new(parse(&std::fs::read_to_string(file()).unwrap_or_default())))
}
pub fn get(i: usize) -> u16 {
    values().read().unwrap_or_else(|e| e.into_inner())[i]
}
pub fn set(i: usize, v: u16) -> bool {
    if !active() || i >= 23 || v > MAX_INDEX[i] {
        return false;
    }
    values().write().unwrap_or_else(|e| e.into_inner())[i] = v;
    true
}
fn display_value(i: usize, v: u16) -> f32 {
    let n = f32::from(v);
    match i {
        0 if v > 0 => n + 47.,
        1 | 2 => n + 48.,
        5 => n / 100.,
        _ => n,
    }
}
fn serialize(v: &[u16; 23]) -> String {
    let mut s = String::from("[RenoDX]\n");
    for (i, key) in KEYS.iter().enumerate() {
        s.push_str(&format!("{key}={}\n", display_value(i, v[i])));
    }
    s
}
pub fn save() -> io::Result<()> {
    static WRITE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = WRITE.lock().unwrap_or_else(|e| e.into_inner());
    let tmp = file().with_extension("ini.tmp");
    let text = serialize(&values().read().unwrap_or_else(|e| e.into_inner()));
    std::fs::write(&tmp, text)?;
    std::fs::rename(tmp, file())
}

const FALLBACK: [f32; 6] = [0.708, 0.292, 0.170, 0.797, 0.131, 0.046];
fn gamut(p: [[f32; 2]; 3]) -> [f32; 6] {
    let [[rx, ry], [gx, gy], [bx, by]] = p;
    if !p.iter().all(|[x, y]| *x > 0. && *y > 0. && x + y < 1.)
        || rx <= 0.5
        || ry <= 0.2
        || gy <= 0.5
        || bx >= 0.25
        || by <= 0.01
        || by >= 0.2
        || ((gx - rx) * (by - ry) - (bx - rx) * (gy - ry)).abs() <= 0.1
    {
        return FALLBACK;
    }
    let mut result = [0.; 6];
    for (i, [x, y]) in p.into_iter().enumerate() {
        let z = (1. - x - y) / y;
        let x = x / y;
        let r = (1.716651188 * x - 0.3556707838 - 0.2533662814 * z).max(0.);
        let g = (-0.6666843518 * x + 1.6164812366 + 0.0157685458 * z).max(0.);
        let b = (0.0176398574 * x - 0.0427706133 + 0.9421031212 * z).max(0.);
        let cx = 0.6369580483 * r + 0.1446169036 * g + 0.1688809752 * b;
        let cy = 0.262700212 * r + 0.6779980715 * g + 0.0593017165 * b;
        let cz = 0.028072693 * g + 1.0609850577 * b;
        result[i * 2] = cx / (cx + cy + cz);
        result[i * 2 + 1] = cy / (cx + cy + cz);
    }
    result
}
// Exact ShaderInjectData order in Musa 54d71c9. F10 indices are UI order.
fn pack(v: [u16; 23], peak: f32, xy: [f32; 6]) -> [u32; 32] {
    let mut out = [0f32; 32];
    for (i, dst) in [
        0, 1, 2, 3, 22, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 19, 20, 21, 15, 16, 17, 18,
    ]
    .into_iter()
    .enumerate()
    {
        out[dst] = display_value(i, v[i])
            * match i {
                6..=11 => 0.02,
                12..=22 => 0.01,
                _ => 1.,
            };
    }
    if v[0] == 0 {
        out[0] = peak
    }
    out[24..30].copy_from_slice(&xy);
    out.map(f32::to_bits)
}
pub(crate) fn note_pass(hash: &str) {
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    static SEEN: AtomicU64 = AtomicU64::new(0);
    // Mark the first settings upload of each pass, not PSO creation.
    if let Some(i) = PROGRAMS.iter().position(|&(h, _)| hash == h) {
        let bit = 1u64 << i;
        if SEEN.load(Relaxed) & bit == 0 && SEEN.fetch_or(bit, Relaxed) & bit == 0 {
            tracing::info!(hash, "RenoDX Musa binding settings");
        }
    }
}
pub(crate) fn constants() -> [u32; 32] {
    static DISPLAY: OnceLock<(f32, [f32; 6])> = OnceLock::new();
    let (peak, xy) = DISPLAY.get_or_init(|| {
        let d = crate::hdr::musa_display();
        let xy = d.map(|(_, p)| gamut(p)).unwrap_or(FALLBACK);
        let peak = d
            .map(|(v, _)| v)
            .filter(|v| v.is_finite() && *v > 0.)
            .unwrap_or(1000.)
            .clamp(48., 10000.);
        tracing::info!(peak, ?xy, "RenoDX Musa display");
        (peak, xy)
    });
    let v = *values().read().unwrap_or_else(|e| e.into_inner());
    pack(v, *peak, *xy)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn musa_round_trip() {
        for settings in [DEFAULTS, MAX_INDEX, [0; 23]] {
            assert_eq!(parse(&serialize(&settings)), settings);
        }
        assert_eq!(parse("ToneMapPeakNits=NaN\nToneMapGameNits=9999"), DEFAULTS);
        assert_eq!(gamut([[0.; 2]; 3]), FALLBACK);
    }
    #[test]
    fn musa_buffer() {
        let mut v = DEFAULTS;
        v[4] = 2;
        v[16] = 30;
        v[22] = 70;
        let p = pack(v, 450., FALLBACK).map(f32::from_bits);
        assert_eq!(p[..5], [450., 203., 203., 2., 1.]);
        assert_eq!(p[5..11], [1.; 6]);
        assert_eq!(p[22], 2.);
        assert!((p[18] - 0.7).abs() < 0.0001 && (p[19] - 0.3).abs() < 0.0001);
        assert_eq!(p[24..30], FALLBACK);
    }
}
