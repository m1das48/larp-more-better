// Derived from Musa Haji's gamut.hpp (2026, MIT), revision 04f5a17.
// RGB to XYZ, packed without row padding.
pub(super) type Matrix = [f32; 9];
pub(super) const DCI_P3: Matrix = [
    0.4865709486,
    0.2656676932,
    0.1982172852,
    0.2289745641,
    0.6917385218,
    0.0792869141,
    0.0000000000,
    0.0451133819,
    1.0439443689,
];
pub(super) const BT2020: Matrix = [
    0.6369580483,
    0.1446169036,
    0.1688809752,
    0.2627002120,
    0.6779980715,
    0.0593017165,
    0.0000000000,
    0.0280726930,
    1.0609850577,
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

pub(super) fn from_xy(xy: [f32; 6]) -> Option<Matrix> {
    const WHITE: [f64; 3] = [0.9504559271, 1.0000000001, 1.0890577507];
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
    let out = xyz.map(|x| x as f32);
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
}
