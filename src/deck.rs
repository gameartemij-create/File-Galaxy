//! Vector artwork and navigation instruments. All geometry is in logical points.
use crate::{art::*, effects::sparkle, widgets::*};
use egui::*;
use std::f32::consts::TAU;
pub const TYPES: [&str; 8] = [
    "video", "photo", "audio", "doc", "archive", "code", "apps", "cube",
];
pub const VIOLET: Color32 = Color32::from_rgb(175, 151, 255);
const BLUE: Color32 = Color32::from_rgb(88, 126, 255);

fn vertex(m: &mut Mesh, pos: Pos2, color: Color32) {
    m.vertices.push(epaint::Vertex {
        pos,
        uv: epaint::WHITE_UV,
        color,
    });
}
pub fn plate(p: &Painter, r: Rect, cut: f32, left: Color32, right: Color32, rim: Color32) {
    let v = vec2(cut, 0.);
    let h = vec2(0., cut);
    let points = [
        r.left_top(),
        r.right_top() - v,
        r.right_top() + h,
        r.right_bottom(),
        r.left_bottom() + v,
        r.left_bottom() - h,
    ];
    let mut m = Mesh::default();
    for at in points {
        vertex(
            &mut m,
            at,
            left.lerp_to_gamma(right, (at.x - r.left()) / r.width()),
        );
    }
    for i in 1..5 {
        m.add_triangle(0, i, i + 1);
    }
    p.add(m);
    p.add(Shape::closed_line(points.into(), (1., rim)));
}

pub fn bloom(p: &Painter, at: Pos2, sz: Vec2, c: Color32) {
    let mut m = Mesh::default();
    vertex(&mut m, at, c);
    for j in 0..28 {
        let v = Vec2::angled(j as f32 * TAU / 28.);
        vertex(
            &mut m,
            at + vec2(sz.x * v.x, sz.y * v.y),
            Color32::TRANSPARENT,
        );
        m.add_triangle(0, j + 1, (j + 1) % 28 + 1);
    }
    p.add(m);
}
fn stars(p: &Painter, r: Rect, n: u32, t: f32) {
    let mut m = Mesh::default();
    for i in 1..=n {
        let at = r.min + vec2(seed(i * 7) * r.width(), seed(i * 13 + 1) * r.height());
        let value = seed(3 * i + 11);
        let s = 0.46 + value * value * 0.49;
        let c = INK.lerp_to_gamma(ACCENT, seed(i)).gamma_multiply(
            (0.07 + value * 0.34) * (0.77 + 0.22 * (t * 1.1 + i as f32 * 6.66).sin()),
        );
        m.add_colored_rect(Rect::from_center_size(at, Vec2::splat(s * 1.5)), c);
        if i % 48 == 4 {
            sparkle(p, at, 2.4 + s, c);
        }
    }
    p.add(m);
}
pub fn header(p: &Painter, w: f32, t: f32) {
    let r = rect(0., 0., w, 64.);
    gradient(p, r, Color32::from_rgb(21, 24, 53), PANEL);
    let cp = &p.with_clip_rect(r);
    bloom(
        cp,
        pos2(81., 4.),
        vec2(290., 112.),
        color(0).gamma_multiply(0.20),
    );
    bloom(
        cp,
        pos2(w - 100., 62.),
        vec2(370., 120.),
        BLUE.gamma_multiply(0.21),
    );
    stars(cp, r, (w * 0.16) as u32, t);
    // A stellar navigation chart in the negative space beside the search bar.
    for (x, sign) in [(240., 1.), (w - 234., -1.)] {
        let width = (0.32 * w - 252.).clamp(44., 265.);
        let points = [
            (0., 44.),
            (0.16, 22.),
            (0.34, 32.),
            (0.57, 9.),
            (0.71, 31.),
            (0.89, 26.),
            (1., 46.),
        ];
        let mut last = None;
        for (i, (a, y)) in points.into_iter().enumerate() {
            let pt = pos2(x + sign * width * a, y);
            if let Some(prev) = last {
                cp.line_segment([prev, pt], (1., VIOLET.gamma_multiply(0.21)));
            }
            cp.circle_filled(pt, 1.35, ACCENT.gamma_multiply(0.63));
            if i == 2 || i == 5 {
                sparkle(
                    cp,
                    pt,
                    4.6,
                    INK.gamma_multiply(0.62 + 0.27 * (t * 1.5 + a * 9.).sin()),
                );
            }
            last = Some(pt);
        }
    }
    let at = pos2(40., 32.);
    bloom(p, at, vec2(41., 32.), BLUE.gamma_multiply(0.62));
    let orbit = |start: f32| {
        let pts = (0..=32)
            .map(|j| {
                let a = start + j as f32 * TAU / 64.;
                at + emath::Rot2::from_angle(-0.49) * vec2(26. * a.cos(), 6.8 * a.sin())
            })
            .collect();
        p.add(Shape::line(pts, (2.3, ACCENT)));
    };
    orbit(TAU / 2.);
    p.circle_filled(at, 15.8, Color32::from_rgb(102, 79, 224));
    bloom(
        p,
        at - vec2(4., 6.),
        vec2(14., 11.),
        Color32::from_rgb(239, 217, 255),
    );
    p.circle_stroke(at, 15.8, (1.15, VIOLET));
    orbit(0.);
    sparkle(p, at + vec2(15., -15.), 5.7, INK);
    bold(p, pos2(78., 31.), Align2::LEFT_CENTER, "File", 23., INK);
    bold(
        p,
        pos2(119., 31.),
        Align2::LEFT_CENTER,
        "Galaxy",
        23.,
        Color32::from_rgb(191, 176, 255),
    );
    line(p, r.left_bottom(), r.right_bottom());
}

pub fn panel(p: &Painter, r: Rect, t: f32, left: bool) {
    let p = &p.with_clip_rect(r);
    gradient(
        p,
        r,
        Color32::from_rgb(19, 22, 47),
        Color32::from_rgb(9, 12, 30),
    );
    bloom(
        p,
        r.left_top(),
        vec2(r.width(), 196.),
        color(0).gamma_multiply(0.13),
    );
    bloom(
        p,
        r.right_bottom(),
        vec2(r.width(), 185.),
        BLUE.gamma_multiply(0.115),
    );
    stars(p, r, if left { 181 } else { 129 }, t);
    if left {
        // A grazing sunrise along the limb of a planet.
        let y = r.bottom() - 39.;
        let mut m = Mesh::default();
        for j in 0..=48 {
            let u = j as f32 / 48.;
            let x = r.left() + u * r.width();
            let at = pos2(x, y + 47. * (u - 0.8).powi(2));
            let sky = BLUE.lerp_to_gamma(VIOLET, u);
            for (dy, c) in [
                (-29., Color32::TRANSPARENT),
                (-4., sky.gamma_multiply(0.26)),
                (0., sky.gamma_multiply(0.96)),
                (2., sky.gamma_multiply(0.35)),
                (12., Color32::from_rgb(19, 27, 64)),
                (42., PANEL),
            ] {
                vertex(&mut m, at + vec2(0., dy), c);
            }
            if j > 0 {
                for l in 0..5 {
                    let a = (j - 1) * 6 + l;
                    m.add_triangle(a, a + 1, a + 6);
                    m.add_triangle(a + 1, a + 7, a + 6);
                }
            }
        }
        p.add(m);
        let at = pos2(r.right() - 45., y);
        bloom(p, at, vec2(59., 17.), VIOLET.gamma_multiply(0.6));
        bloom(p, at, vec2(36., 3.2), INK);
        sparkle(p, at, 8., INK);
    }
}
pub fn section(p: &Painter, x: f32, y: f32, symbol: &str, title: &str) {
    icon(p, pos2(x + 9., y), symbol, VIOLET, 1.);
    bold(p, pos2(x + 28., y), Align2::LEFT_CENTER, title, 15., INK);
}
pub fn dial(p: &Painter, at: Pos2, r: f32, c: Color32, t: f32) {
    bloom(p, at, Vec2::splat(r * 1.56), c.gamma_multiply(0.18));
    p.circle_filled(at, r - 8., PANEL.gamma_multiply(0.72));
    p.circle_stroke(at, r - 10., (1., c.gamma_multiply(0.35)));
    p.circle_stroke(at, r + 10., (1., VIOLET.gamma_multiply(0.19)));
    for i in 0..60 {
        let v = Vec2::angled(i as f32 * TAU / 60.);
        let strong = i % 5 == 0;
        p.line_segment(
            [
                at + v * (r + 10.),
                at + v * (r + if strong { 16. } else { 13. }),
            ],
            (1., c.gamma_multiply(if strong { 0.78 } else { 0.3 })),
        );
    }
    let pt = at + Vec2::angled(-0.36 * t) * (r + 10.);
    sparkle(p, pt, 4.2, INK);
}
pub fn badge(p: &Painter, at: Pos2, k: usize, folder: bool, hot: f32) {
    let c = color(k);
    let r = Rect::from_center_size(at, Vec2::splat(28.));
    if folder {
        p.rect_filled(r, 8, c.gamma_multiply(0.14 + hot * 0.11));
        p.rect_stroke(
            r,
            8,
            (1., c.gamma_multiply(0.25 + hot * 0.31)),
            StrokeKind::Inside,
        );
        icon(p, at, TYPES[k], c, 0.93 + hot * 0.09);
        let mini = r.right_bottom() - vec2(1.7, 2.);
        p.circle_filled(mini, 6.6, PANEL);
        icon(p, mini, "folder", c, 0.52);
    } else {
        icon(p, at, TYPES[k], c, 1.08 + hot * 0.1);
    }
}

pub fn hud(p: &Painter, r: Rect, (yaw, zoom): (f32, f32)) {
    if r.width() < 540. || r.height() < 394. {
        return;
    }
    let c = Color32::from_rgb(146, 185, 249);
    for (at, x, y) in [
        (r.left_top(), 1., 1.),
        (r.right_top(), -1., 1.),
        (r.left_bottom(), 1., -1.),
        (r.right_bottom(), -1., -1.),
    ] {
        let at = at + vec2(x * 12., y * 12.);
        p.add(Shape::line(
            vec![
                at + vec2(0., 14. * y),
                at + vec2(0., 4. * y),
                at + vec2(4. * x, 0.),
                at + vec2(22. * x, 0.),
            ],
            (1., c.gamma_multiply(0.57)),
        ));
    }
    let at = r.right_top() + vec2(-47., 47.);
    p.circle_filled(at, 24., PANEL.gamma_multiply(0.6));
    p.circle_stroke(at, 24., (1., c.gamma_multiply(0.41)));
    for i in 0..24 {
        let v = Vec2::angled(yaw + i as f32 * TAU / 24.);
        p.line_segment(
            [at + v * 21., at + v * if i % 6 == 0 { 16. } else { 19. }],
            (1., c.gamma_multiply(0.72)),
        );
    }
    let dir = Vec2::angled(yaw - 1.22);
    for sign in [1., -1.] {
        p.add(Shape::convex_polygon(
            vec![
                at - dir.rot90() * 4.,
                at + dir * 15. * sign,
                at + dir.rot90() * 4.,
            ],
            if sign > 0. {
                ACCENT
            } else {
                VIOLET.gamma_multiply(0.52)
            },
            Stroke::NONE,
        ));
    }
    let at = r.left_bottom() + vec2(28., -34.);
    icon(p, at, "search", c, 0.82);
    bold(
        p,
        at + vec2(15., 0.),
        Align2::LEFT_CENTER,
        format!("{:.0} %", zoom * 100.),
        12.,
        c,
    );
}
pub fn nameplate(p: &Painter, r: Rect, k: usize, active: bool, hot: f32) {
    let c = color(k).lerp_to_gamma(INK, 0.26);
    let rim = if active {
        c
    } else {
        c.gamma_multiply(0.26 + hot * 0.68)
    };
    let l = Color32::from_rgb(9, 12, 30)
        .lerp_to_gamma(color(k), if active { 0.25 } else { 0.06 + 0.12 * hot });
    plate(
        p,
        r,
        7.,
        l.gamma_multiply(0.94),
        PANEL.gamma_multiply(0.84),
        rim,
    );
    p.line_segment(
        [r.left_top(), r.left_top() + vec2(r.width() * 0.32, 0.)],
        (1.7, c),
    );
}
