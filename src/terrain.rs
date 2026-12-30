//! Periodic scalar maps generated once at compile time. No planet photographs.
use super::hash;
const N: i32 = 512;
fn at(x: i32, y: i32) -> usize {
    ((y & 511) * 512 + (x & 511)) as usize
}
fn saturate(x: f32) -> u8 {
    (255. * x.clamp(0., 1.)) as u8
}

pub fn generate(noise: &[u8]) -> Vec<u8> {
    let mut relief = vec![0.5f32; (N * N) as usize];
    // Random impact basins at multiple scales with a raised rim and a
    // central rebound peak. Small impacts partially erase earlier ones.
    for i in 1..=2450 {
        let x = (hash(i * 9) * 512.) as i32;
        let y = (hash(i * 9 + 1) * 512.) as i32;
        let r = 1.5 + 37. / (1. + i as f32 * 0.058).powf(0.69);
        let half = (r * 1.48).ceil() as i32;
        for dy in -half..=half {
            for dx in -half..=half {
                let d = ((dx * dx + dy * dy) as f32).sqrt() / r;
                if d > 1.45 {
                    continue;
                }
                let j = at(x + dx, y + dy);
                let peak = 0.16 * (1. - d * 4.8).max(0.);
                let rim = (1. - (d - 1.).abs() * 4.).max(0.).powi(2) * 0.27;
                let pit = (d * d - 1.).min(0.) * 0.38;
                let debris = hash((j as u32) ^ i) * 0.052;
                let f = (1.45 - d).min(1.) * (r / 6.).min(1.);
                relief[j] = relief[j] * (1. - f) + (0.50 + pit + rim + peak + debris) * f;
            }
        }
    }
    let mut out = Vec::with_capacity(noise.len());
    for y in 0..N {
        for x in 0..N {
            let n = |x: i32, y: i32, k: usize| noise[at(x, y) * 4 + k] as f32 / 255.;
            let u = x as f32 / 512.;
            let v = y as f32 / 512.;
            let turbulence = n(x * 2, y * 2, 0) - 0.5;
            let ridge = (n(x, y, 1) - 0.5).abs();
            let px = u * 12. + turbulence * 0.33;
            let py = v * 12. + (n(x * 2, y * 2, 1) - 0.5) * 0.3;
            let mut a = 100f32;
            let mut b = 100f32;
            for j in -1..=1 {
                for i in -1..=1 {
                    let ix = px.floor() as i32 + i;
                    let iy = py.floor() as i32 + j;
                    let k = (iy.rem_euclid(12) * 12 + ix.rem_euclid(12)) as u32;
                    let dx = ix as f32 + 0.07 + 0.86 * hash(k + 61) - px;
                    let dy = iy as f32 + 0.07 + 0.86 * hash(k + 2209) - py;
                    let d = dx * dx + dy * dy;
                    b = b.min(a.max(d));
                    a = a.min(d);
                }
            }
            let edge = b.sqrt() - a.sqrt();
            let mountains =
                (1. - ridge * 2.7).max(0.).powi(3) * 0.64 + 0.36 * (1. - turbulence.abs() * 2.);
            let filaments = 0.5 + 0.5 * (13.6 * n(x, y, 0) + 5.2 * turbulence + ridge * 4.).sin();
            out.extend([
                saturate(relief[at(x, y)]),
                saturate(edge * 1.9),
                saturate(mountains),
                saturate(filaments),
            ]);
        }
    }
    out
}
