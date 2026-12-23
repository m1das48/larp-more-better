// Derived from Musa Haji's gamut.hpp (2026, MIT), revision 7ce1086.
// Rows of RGB to XYZ followed by M16(D65) to RGB, packed without row padding.
pub(super) type Pair = [f32; 18];
pub(super) const DISPLAY_P3: Pair = [
    0.4865709486,
    0.2656676932,
    0.1982172852,
    0.2289745641,
    0.6917385218,
    0.0792869141,
    0.0000000000,
    0.0451133819,
    1.0439443689,
    4.1835884542,
    -3.1375010678,
    -0.0460870202,
    -0.8407750345,
    1.9652899148,
    -0.1245149987,
    0.0215301334,
    -0.1181540487,
    1.0966239178,
];
pub(super) const BT2020: Pair = [
    0.6369580483,
    0.1446169036,
    0.1688809752,
    0.2627002120,
    0.6779980715,
    0.0593017165,
    0.0000000000,
    0.0280726930,
    1.0609850577,
    2.9877756485,
    -1.9804710838,
    -0.0073043122,
    -0.6001806626,
    1.7058694605,
    -0.1056888925,
    0.0013145744,
    -0.0778274193,
    1.0765128450,
];

type Mat = [f64; 9];

fn inverse([a, b, c, d, e, f, g, h, i]: Mat) -> Option<Mat> {
    let adj = [
        e * i - f * h,
        c * h - b * i,
        b * f - c * e,
        f * g - d * i,
        a * i - c * g,
        c * d - a * f,
        d * h - e * g,
        b * g - a * h,
        a * e - b * d,
    ];
    let det = a * adj[0] + b * adj[3] + c * adj[6];
    if !det.is_finite() || det.abs() < 1e-12 {
        return None;
    }
    Some(adj.map(|x| x * det.recip()))
}

pub(super) fn from_xy(xy: [f32; 6]) -> Option<Pair> {
    const WHITE: [f64; 3] = [0.9504559271, 1.0000000001, 1.0890577507];
    const M16: Mat = [
        1.8165134834,
        -1.0279230074,
        0.1618655983,
        0.3780459210,
        0.6316907313,
        -0.0097366501,
        -0.0154539437,
        -0.0346853793,
        1.1391970711,
    ];
    let mut primaries = [1.; 9];
    for (col, p) in xy.chunks_exact(2).enumerate() {
        let (x, y) = (p[0] as f64, p[1] as f64);
        primaries[col] = x / y;
        primaries[6 + col] = (1. - x - y) / y;
    }
    let inv = inverse(primaries)?;
    let scale: [f64; 3] = std::array::from_fn(|r| {
        inv[r * 3] * WHITE[0] + inv[r * 3 + 1] * WHITE[1] + inv[r * 3 + 2] * WHITE[2]
    });
    let xyz: Mat = std::array::from_fn(|i| primaries[i] * scale[i % 3]);
    let rgb = inverse(xyz)?;
    let mut out = [0.; 18];
    for i in 0..9 {
        let r = i / 3 * 3;
        let c = i % 3;
        out[i] = xyz[i] as f32;
        out[9 + i] = (rgb[r] * M16[c] + rgb[r + 1] * M16[3 + c] + rgb[r + 2] * M16[6 + c]) as f32;
    }
    out.iter().all(|v| v.is_finite()).then_some(out)
}

#[test]
fn display_matrices() {
    assert!(from_xy([0.; 6]).is_none());
    let srgb = from_xy([0.64, 0.33, 0.30, 0.60, 0.15, 0.06]).unwrap();
    let expected = [
        0.4123908, 0.3575843, 0.1804808, 0.2126390, 0.7151687, 0.0721923, 0.0193308, 0.1191948,
        0.9505322,
    ];
    for (a, b) in srgb.iter().zip(expected) {
        assert!((a - b).abs() < 2e-6);
    }
    for row in srgb[9..].chunks_exact(3) {
        assert!((row.iter().sum::<f32>() - 1.).abs() < 1e-5);
    }
}
