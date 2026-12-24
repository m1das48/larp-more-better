const KEYS: [&str; 25] = [
    "ToneMapPeakNits",
    "ToneMapGameNits",
    "ToneMapUINits",
    "ToneMapType",
    "ToneMapGamutTarget",
    "ColorGradeExposure",
    "ColorGradeHighlights",
    "ColorGradeShadows",
    "ColorGradeContrast",
    "ColorGradeSaturation",
    "ColorGradeBlowout",
    "ColorGradeFlare",
    "ColorGradeStrength",
    "ColorGradeScotopicShiftStrength",
    "LocalExposureShadowContrast",
    "LocalExposureHighlightContrast",
    "LocalExposureDetailContrast",
    "FxBloomStrength",
    "FxLensFlareStrength",
    "FxDynamicGradientStrength",
    "FxVignetteStrength",
    "PsychoVMatchExposure",
    "PsychoVMatchBelow",
    "PsychoVMatchAbove",
    "PsychoVTransitionEV",
];
const DEFAULTS: [u16; 25] = [
    0, 155, 155, 2, 0, 100, 50, 50, 50, 50, 0, 0, 100, 100, 100, 100, 100, 100, 100, 100, 100, 1, 1, 0, 20,
];
const MAX_INDEX: [u16; 25] = [
    9953, 452, 452, 4, 2, 200, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100,
    100, 100, 1, 1, 1, 45,
];
use std::io;
use std::path::PathBuf;
use std::sync::{OnceLock, RwLock};
#[path = "renodx_config.rs"]
mod config;
pub(crate) use config::{active, directory};
pub(crate) const PROGRAMS: &[(&str, &str)] = include!("renodx_programs.rs");

fn file() -> PathBuf {
    directory().with_file_name("renodx-musa.ini")
}

fn parse(text: &str) -> [u16; 25] {
    let mut result = DEFAULTS;
    for line in text.lines() {
        let Some((key, val)) = line.split_once('=') else {
            continue;
        };
        let key = match key.trim() {
            "ColorGradeHighlightIntensity" => "ColorGradeHighlights",
            "ColorGradeShadowBrightness" => "ColorGradeShadows",
            "ColorGradeDeepShadow" => "ColorGradeFlare",
            name => name,
        };
        let Some(i) = KEYS.iter().position(|k| *k == key) else {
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
            3 if v == 5. => 3., // Legacy custom37 selection
            5 => v * 100.,
            24 => v * 10. - 5.,
            _ => v,
        };
        if (0.0..=f32::from(MAX_INDEX[i]) + 0.001).contains(&index) {
            result[i] = index.round() as u16;
        }
    }
    result
}
fn values() -> &'static RwLock<[u16; 25]> {
    static VALUES: OnceLock<RwLock<[u16; 25]>> = OnceLock::new();
    VALUES.get_or_init(|| RwLock::new(parse(&std::fs::read_to_string(file()).unwrap_or_default())))
}
pub fn get(i: usize) -> u16 {
    values().read().unwrap_or_else(|e| e.into_inner())[i]
}
pub fn set(i: usize, v: u16) -> bool {
    if !active() || i >= KEYS.len() || v > MAX_INDEX[i] {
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
        24 => (n + 5.) / 10.,
        _ => n,
    }
}
fn serialize(v: &[u16; 25]) -> String {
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

#[path = "renodx_gamut.rs"]
mod matrices;
use matrices::{BT2020, DCI_P3, Matrix};
fn gamut(p: [[f32; 2]; 3]) -> Matrix {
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
        return BT2020;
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
    matrices::from_xy(result).unwrap_or(BT2020)
}

// ShaderInjectData in Musa b2844a6, b0 space50. F10 lists local exposure before effects.
fn pack(v: [u16; 25], peak: f32, auto: Matrix) -> [u32; 32] {
    let mut out = [0f32; 32];
    for (i, dst) in [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 18, 19, 20, 14, 15, 16, 17,
    ]
    .into_iter()
    .enumerate()
    {
        let n = display_value(i, v[i]);
        out[dst] = match i {
            0 if v[0] == 0 => peak,
            6..=9 => n * 0.02,
            10..=20 => n * 0.01,
            _ => n,
        };
    }
    let matrix = match v[4] {
        1 => DCI_P3,
        2 => BT2020,
        _ => auto,
    };
    out[21..30].copy_from_slice(&matrix);
    // Two spare floats in the existing 128-byte buffer.
    if v[3] == 3 {
        // The unified menu entry always runs custom37 in the existing shader pack.
        out[3] = 5.;
        out[30] = (v[21] | (v[22] << 1) | ((v[22] & v[23]) << 2)) as f32;
        out[31] = display_value(24, v[24]);
    }
    out.map(f32::to_bits)
}
pub(crate) fn note_pass(hash: &str) {
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    const WORDS: usize = PROGRAMS.len().div_ceil(64);
    static SEEN: [AtomicU64; WORDS] = [const { AtomicU64::new(0) }; WORDS];
    // Mark the first settings upload of each pass, not PSO creation.
    if let Some(i) = PROGRAMS.iter().position(|&(h, _)| hash == h) {
        let seen = &SEEN[i / 64];
        let bit = 1u64 << (i % 64);
        if seen.load(Relaxed) & bit == 0 && seen.fetch_or(bit, Relaxed) & bit == 0 {
            tracing::info!(hash, "RenoDX Musa binding settings");
        }
    }
}
pub(crate) fn constants() -> [u32; 32] {
    static DISPLAY: OnceLock<(f32, Matrix)> = OnceLock::new();
    let (peak, matrix) = DISPLAY.get_or_init(|| {
        let d = crate::hdr::musa_display();
        let matrix = d.map(|(_, p)| gamut(p)).unwrap_or(BT2020);
        let peak = d
            .map(|(v, _)| v)
            .filter(|v| v.is_finite() && *v > 0.)
            .unwrap_or(1000.)
            .clamp(48., 10000.);
        tracing::info!(peak, ?matrix, "RenoDX Musa display");
        (peak, matrix)
    });
    let v = *values().read().unwrap_or_else(|e| e.into_inner());
    pack(v, *peak, *matrix)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn musa_round_trip() {
        for settings in [DEFAULTS, MAX_INDEX, [0; 25]] {
            assert_eq!(parse(&serialize(&settings)), settings);
        }
        assert_eq!(parse("ToneMapPeakNits=NaN\nToneMapGameNits=9999"), DEFAULTS);
        assert_eq!(gamut([[0.; 2]; 3]), BT2020);
    }
    #[test]
    fn musa_buffer() {
        let mut v = DEFAULTS;
        v[4] = 2;
        v[14] = 30;
        v[20] = 70;
        let p = pack(v, 450., DCI_P3).map(f32::from_bits);
        assert_eq!(p[..6], [450., 203., 203., 2., 2., 1.]);
        assert_eq!(p[6..10], [1.; 4]);
        assert!((p[17] - 0.7).abs() < 0.0001 && (p[18] - 0.3).abs() < 0.0001);
        assert_eq!(p[21..30], BT2020);
        assert_eq!(p[30..], [0.; 2]);
        v[4] = 1;
        v[6..9].copy_from_slice(&[0, 50, 100]);
        let p = pack(v, 450., BT2020).map(f32::from_bits);
        assert_eq!(p[6..9], [0., 1., 2.]);
        assert_eq!(p[21..30], DCI_P3);
        assert_eq!(
            pack(DEFAULTS, 450., DCI_P3).map(f32::from_bits)[21..30],
            DCI_P3
        );
    }
    #[test]
    fn legacy_ini() {
        let v = parse(
            "ColorGradeHighlightIntensity=45\nColorGradeShadowBrightness=32\nColorGradeDeepShadow=75\nColorGradeShadowSoftness=7\nFxVignetteStrength=82",
        );
        assert_eq!([v[6], v[7], v[11], v[20]], [45, 32, 75, 82]);
        assert_eq!(parse(&serialize(&v)), v);
    }
}

#[test]
fn custom37_constants() {
    let v = parse("ToneMapType=5\nColorGradeSaturation=50");
    let values = pack(v, 450., BT2020).map(f32::from_bits);
    assert_eq!(v[3], 3);
    assert_eq!(v, parse("ToneMapType=3"));
    assert_eq!(values[3], 5.);
    assert_eq!(values[9], 1.);
    assert_eq!(values[30..], [3., 2.5]);
    for flags in 0..8 {
        for step in 0..=45 {
            let mut cfg = v;
            cfg[21..].copy_from_slice(&[flags & 1, (flags >> 1) & 1, flags >> 2, step]);
            assert_eq!(parse(&serialize(&cfg)), cfg);
            let out = pack(cfg, 450., BT2020).map(f32::from_bits);
            assert_eq!(out[30], (if flags & 2 == 0 {flags & 1} else {flags}) as f32);
            assert_eq!(out[31], (step + 5) as f32 / 10.);
        }
    }
}
