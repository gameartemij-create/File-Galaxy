//! Motion signatures are calculated from the animation clock. No particle pool or per-file state.
use crate::art::*;
use egui::*;
use std::f32::consts::{PI, TAU};

pub fn reaction(kind: usize, h: f32, key: f32) -> (f32, f32, Vec2) {
    let spring = (h * PI).sin();
    let (lift, scale, x, y) = match kind {
        0 => (0.32, 0.12, -3. * spring, -6. * h),
        1 => (0.25, 0.08, 3. * spring, -4. * h),
        2 => (0.3, 0.10, 0., -9. * spring),
        3 => (0.18, 0.055, 0., -8. * h),
        4 => (0.25, 0.12, -4. * spring, -3. * h),
        5 => (0.28, 0.075, 0., -3. * h),
        6 => (0.34, 0.13, (key - 0.5) * spring * 6., -7. * spring),
        _ => (0.21, 0.09, 0., -3. * h),
    };
    (lift * h, 1. + scale * h + 0.026 * spring, vec2(x, y))
}

pub fn sparkle(p: &Painter, at: Pos2, size: f32, c: Color32) {
    let x = vec2(size * 0.68, 0.);
    let y = vec2(0., size);
    p.circle_filled(at, size * 1.35, c.gamma_multiply(0.075));
    for v in [x, y, -x, -y] {
        let w = v.rot90() * 0.22;
        p.add(Shape::convex_polygon(
            vec![at - w, at + v, at + w],
            c,
            Stroke::NONE,
        ));
    }
    p.circle_filled(at, size * 0.16, c);
}
pub fn paint(
    p: &Painter,
    at: Pos2,
    r: f32,
    k: usize,
    variant: usize,
    h: f32,
    time: f32,
    key: f32,
    eco: bool,
) {
    let t = time * (0.84 + key * 0.36) + key * 18.;
    let c = color(k.min(7)).lerp_to_gamma(INK, 0.25).gamma_multiply(h);
    let r = r.max(9.);
    let n = if eco { 12 } else { 24 };
    let beam = |a: Pos2, b: Pos2, s: f32, c: Color32| {
        p.line_segment([a, b], (s * 3., c.gamma_multiply(0.14)));
        p.line_segment([a, b], (s, c));
    };
    // Repeat categories retain their surface response. Siblings can carry
    // different orbital displays, seeded from the stable scan-local index.
    if variant == 1 {
        for j in 0..3 {
            let start = TAU * j as f32 / 3. + t * 0.75 + 1.3 * h;
            let position =
                |u: f32| at + Vec2::angled(start + 1.65 * h * u) * (r + 6. + u * r * 0.51 * h);
            let mut last = position(0.);
            for i in 1..=n {
                let u = i as f32 / n as f32;
                let pt = position(u);
                beam(last, pt, 0.6 + u * 1.25, c.gamma_multiply(u));
                last = pt;
            }
            sparkle(p, last, 5., INK.gamma_multiply(h));
        }
        return;
    }
    if variant == 2 {
        // Prominences grow and fold back onto the limb.
        for j in 0..7 {
            let a = TAU * j as f32 / 7. - 0.21 * t;
            let height = 0.33 + 0.20 * (t * 2.7 + j as f32 * 3.4).sin();
            let point = |u: f32| {
                at + Vec2::angled(a + 0.39 * u) * (r + 1. + (PI * u).sin() * height * h * r)
            };
            let mut last = point(0.);
            for i in 1..=n / 2 {
                let u = i as f32 * 2. / n as f32;
                let pt = point(u);
                beam(last, pt, 1.35, c);
                last = pt;
            }
            p.circle_filled(
                point((t * 0.78 + seed(11 * j)).fract()),
                1.9,
                INK.gamma_multiply(h),
            );
        }
        return;
    }
    match k {
        0 => {
            // A pair of comets follows tilted, precessing elliptical paths.
            let rot = emath::Rot2::from_angle(-0.49 - h * 0.16 + key * 0.18);
            for side in [0., PI] {
                let orbit = |a: f32| at + rot * vec2(a.cos() * 2.18, a.sin() * 0.66) * r;
                let angle = side + 2. * t + 2.55 * h;
                for j in 0..n {
                    let u = j as f32 / n as f32;
                    let a = angle - u * 1.2;
                    let pt = orbit(a);
                    if a.sin() < 0. && pt.distance(at) < r {
                        continue;
                    }
                    beam(
                        pt,
                        orbit(a - 1.21 / n as f32),
                        2.3 - u * 1.7,
                        c.gamma_multiply((1. - u) * 0.84),
                    );
                }
                if angle.sin() >= 0. || orbit(angle).distance(at) > r {
                    sparkle(p, orbit(angle), 7., INK.gamma_multiply(h));
                }
            }
        }
        1 => {
            // A refracted wave front spreads from the ocean.
            for j in 0..3 {
                let u = (0.51 * t + h * 0.59 + j as f32 / 3.).fract();
                let a = at - vec2(0., r * 0.15 * u);
                let width = r + 3. + u * r * 0.61;
                let alpha = (1. - u).powi(2) * h;
                p.circle_stroke(a, width, (4., color(1).gamma_multiply(0.14 * alpha)));
                p.circle_stroke(
                    a,
                    width,
                    (
                        1.6 - u,
                        Color32::from_rgb(143, 240, 255).gamma_multiply(alpha),
                    ),
                );
            }
        }
        2 => {
            // Mirrored audio spectrum. Heights vary in phase with the cloud pulse.
            for sign in [-1., 1.] {
                for j in 0..n {
                    let u = (j as f32 + 0.5) / n as f32 * 2. - 1.;
                    let dir = Vec2::angled(u * 1.20) * sign;
                    let beat = (t * 8. + u * 12. + (u * 7. - 4. * t).sin() * 3.).sin() * 0.5 + 0.5;
                    let base = at + dir * (r + 6.);
                    beam(
                        base,
                        base + dir * (3. + r * 0.36 * beat * (1. - u * u) * h),
                        1.85,
                        c.lerp_to_gamma(INK.gamma_multiply(h), beat * 0.5),
                    );
                }
            }
        }
        3 => {
            // Polar veils with independent phases, thin bright lower edge.
            for j in 0..n * 3 {
                let u = j as f32 / (3 * n) as f32;
                let a = PI * (1.04 + 0.92 * u);
                let dir = Vec2::angled(a);
                let wave = (t * 2.7 + u * 13. + h * 4.).sin() * 0.5 + 0.5;
                let start = at + dir * (r * (0.90 + 0.16 * wave));
                let b = vec2(dir.x * 0.28, -1.) * r * (0.3 + wave * 0.54) * h * (PI * u).sin();
                let tint = color(3)
                    .lerp_to_gamma(color(1), u)
                    .gamma_multiply(h * (0.45 + wave * 0.35));
                for l in 0..4 {
                    let f = l as f32 * 0.25;
                    p.line_segment(
                        [start + f * b, start + (f + 0.26) * b],
                        (2.4, tint.gamma_multiply((1. - f).powi(2))),
                    );
                }
            }
        }
        4 => {
            // Golden fragments rise from a cratered world.
            for i in 0..n {
                let a = t * 0.68 + seed(i * 13 + 1) * TAU + 1.6 * h;
                let size = 1.6 + seed(i + 61) * 2.7;
                let pt = at + Vec2::angled(a) * (r + 6. + (0.08 + seed(i + 5) * 0.69) * r * h);
                let v = Vec2::angled(1.7 * t + i as f32) * size;
                p.add(Shape::convex_polygon(
                    vec![pt + v, pt + v.rot90(), pt - v * 1.42, pt - v.rot90() * 0.58],
                    c.gamma_multiply(0.5 + seed(i * 32) * 0.5),
                    Stroke::NONE,
                ));
            }
        }
        5 => {
            // Six growing branches of ice.
            for j in 0..6 {
                let dir = Vec2::angled(j as f32 * TAU / 6. + 0.19 * t + h * 0.53);
                let base = at + dir * (r + 2.);
                let len = (8. + r * 0.38) * h * (0.9 + 0.18 * (t * 2. + j as f32).sin());
                beam(base, base + dir * len, 1.5, c);
                for side in [-1., 1.] {
                    beam(
                        base + dir * len * 0.38,
                        base + (dir * 0.66 + dir.rot90() * side * 0.23) * len,
                        1.2,
                        c,
                    );
                }
                sparkle(p, base + dir * len, 4.6, INK.gamma_multiply(h));
            }
        }
        6 => {
            // Fountains of glowing ejecta cool along ballistic arcs.
            for i in 0..n * 2 {
                let u = (seed(i + 1) + (t + 0.3 * h) * (0.65 + seed(i + 3) * 0.72)).fract();
                let a = TAU * seed(17 * i + 2);
                let v = Vec2::angled(a);
                let flight = |x: f32| {
                    at + v * r * (0.91 + x * (0.47 + seed(i + 31) * 0.74) * h)
                        + vec2(0., x * x * r * 0.92)
                };
                let pt = flight(u);
                if pt.distance(at) < r * 0.94 {
                    continue;
                }
                let fire = Color32::from_rgb(255, 244, 138)
                    .lerp_to_gamma(Color32::from_rgb(255, 69, 12), u);
                beam(
                    flight((u - 0.13).max(0.)),
                    pt,
                    1.8 - 0.9 * u,
                    fire.gamma_multiply(h * (1. - u)),
                );
                p.circle_filled(pt, 1.85, fire.gamma_multiply(h * (1. - u)));
            }
        }
        _ => {
            // Connect a drifting constellation around the core.
            let mut last = None;
            for j in 0..=9 {
                let a = (j % 9) as f32 * TAU / 9. + t * 0.41 + h;
                let pt = at + Vec2::angled(a) * (r * (1.38 + 0.21 * (a * 5. + t).sin()) + 4.);
                if let Some(old) = last {
                    beam(old, pt, 1., c.gamma_multiply(0.64));
                }
                last = Some(pt);
                sparkle(p, pt, 4.8, c);
            }
        }
    }
}
