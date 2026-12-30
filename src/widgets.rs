use crate::art::*;
use egui::*;
pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
pub fn line(p: &Painter, a: Pos2, b: Pos2) {
    p.line_segment([a, b], (1., LINE));
}
pub fn bar(p: &Painter, r: Rect, f: f32, c: Color32) {
    p.rect_filled(r, 4, LINE);
    p.rect_filled(
        Rect::from_min_size(r.min, vec2(r.width() * f.clamp(0., 1.), r.height())),
        4,
        c,
    );
}
pub fn icon(p: &Painter, at: Pos2, name: &str, color: Color32, s: f32) {
    let point = |x, y| at + vec2(x, y) * s;
    let pen = Stroke::new(s * 1.5, color);
    let path = |pts: &[(f32, f32)]| {
        p.add(Shape::line(
            pts.iter().map(|(x, y)| point(*x, *y)).collect(),
            pen,
        ));
    };
    let circle = |x, y, r| {
        p.circle_stroke(point(x, y), r * s, pen);
    };
    let dot = |x, y, r| {
        p.circle_filled(point(x, y), r * s, color);
    };
    let boxx = |x, y, w, h| {
        p.rect_stroke(
            Rect::from_min_size(point(x, y), vec2(w, h) * s),
            2,
            pen,
            StrokeKind::Middle,
        );
    };
    match name {
        "video" => {
            boxx(-8., -6., 16., 12.);
            path(&[(-2., -3.), (3., 0.), (-2., 3.), (-2., -3.)]);
        }
        "photo" => {
            boxx(-8., -7., 16., 14.);
            dot(3., -3., 1.5);
            path(&[(-8., 4.), (-3., -1.), (1., 3.), (4., 1.), (8., 5.)]);
        }
        "audio" => {
            path(&[(-4., 5.), (-4., -5.), (6., -7.), (6., 3.)]);
            path(&[(-4., -2.), (6., -4.)]);
            dot(-5.6, 5., 2.4);
            dot(4.4, 3., 2.4);
        }
        "doc" => {
            boxx(-6., -8., 12., 16.);
            for y in [-4., 0., 4.] {
                path(&[(-3., y), (if y == 4. { 0. } else { 3. }, y)]);
            }
        }
        "archive" => {
            boxx(-8., -7., 16., 4.);
            boxx(-6.5, -3., 13., 10.);
            path(&[(-2., 1.), (2., 1.)]);
        }
        "code" => {
            path(&[(-4., -4.), (-8., 0.), (-4., 4.)]);
            path(&[(4., -4.), (8., 0.), (4., 4.)]);
            path(&[(2., -7.), (-2., 7.)]);
        }
        "apps" => {
            for x in [-7., 1.5] {
                for y in [-7., 1.5] {
                    boxx(x, y, 5.5, 5.5);
                }
            }
        }
        "cube" => {
            path(&[
                (0., -8.),
                (7., -4.),
                (7., 4.),
                (0., 8.),
                (-7., 4.),
                (-7., -4.),
                (0., -8.),
            ]);
            path(&[(-7., -4.), (0., 0.), (7., -4.)]);
            path(&[(0., 0.), (0., 8.)]);
        }
        "layers" => {
            path(&[(0., -8.), (8., -4.), (0., 0.), (-8., -4.), (0., -8.)]);
            for y in [0., 4.] {
                path(&[(-8., y), (0., y + 4.), (8., y)]);
            }
        }
        "route" => {
            path(&[(-6., 4.), (-2., -5.), (6., 1.)]);
            for (x, y) in [(-6., 4.), (-2., -5.), (6., 1.)] {
                circle(x, y, 2.1);
            }
        }
        "pie" => {
            let pts: Vec<_> = (0..=24)
                .map(|i| at + Vec2::angled(i as f32 * std::f32::consts::PI / 16.) * 7. * s)
                .collect();
            p.add(Shape::line(pts, pen));
            path(&[(0., -7.), (0., 0.), (7., 0.)]);
            path(&[(3., -8.), (6., -6.), (8., -3.), (3., -3.), (3., -8.)]);
        }
        "rocket" => {
            path(&[
                (-5., 1.),
                (-2., -3.),
                (3., -7.),
                (8., -8.),
                (7., -3.),
                (3., 2.),
                (-1., 5.),
                (-5., 1.),
            ]);
            path(&[(-3., -2.), (-6., -2.), (-9., 1.), (-5., 1.)]);
            path(&[(2., 3.), (2., 6.), (-1., 9.), (-1., 5.)]);
            circle(3., -3., 1.45);
            path(&[(-4., 4.), (-7., 7.)]);
        }
        "scan" => {
            for x in [-1., 1.] {
                for y in [-1., 1.] {
                    path(&[(4. * x, 7. * y), (8. * x, 7. * y), (8. * x, 3. * y)]);
                }
            }
            path(&[(-9., 0.), (9., 0.)]);
            dot(0., -3., 1.1);
        }
        "rank" => {
            for (x, y) in [(-6., 2.), (-1., -3.), (4., -7.)] {
                boxx(x, y, 2.4, 7. - y);
            }
        }
        "clock" => {
            circle(0., 0., 7.);
            path(&[(0., -4.), (0., 0.), (3., 2.)]);
        }
        "shield" => {
            path(&[
                (0., -8.),
                (7., -5.),
                (6., 3.),
                (0., 8.),
                (-6., 3.),
                (-7., -5.),
                (0., -8.),
            ]);
            path(&[(-3., 0.), (-1., 2.), (3., -2.)]);
        }
        "compass" => {
            circle(0., 0., 7.9);
            path(&[(-4., 4.), (-1.5, -1.5), (4., -4.), (1.5, 1.5), (-4., 4.)]);
        }
        "play" => {
            p.add(Shape::convex_polygon(
                vec![point(-4., -7.), point(7., 0.), point(-4., 7.)],
                color,
                Stroke::NONE,
            ));
        }
        "pause" => {
            for x in [-4., 2.] {
                p.rect_filled(
                    Rect::from_min_size(point(x, -6.), vec2(2.8, 12.) * s),
                    1,
                    color,
                );
            }
        }
        "logo" => {
            circle(0., 0., 5.6);
            dot(0., 0., 3.4);
            let rot = emath::Rot2::from_angle(-0.55);
            p.add(Shape::closed_line(
                (0..52)
                    .map(|i| {
                        let a = i as f32 * std::f32::consts::TAU / 52.;
                        at + rot * vec2(a.cos() * 10., a.sin() * 3.2) * s
                    })
                    .collect(),
                pen,
            ));
            dot(6., -6., 1.4)
        }
        "search" => {
            circle(-1., -1., 5.5);
            path(&[(3., 3.), (7., 7.)])
        }
        "folder" => path(&[
            (-8., 6.),
            (-8., -6.),
            (-2., -6.),
            (0., -3.5),
            (8., -3.5),
            (8., 6.),
            (-8., 6.),
            (-8., -1.),
            (8., -1.),
        ]),
        "file" => path(&[
            (-5., 7.),
            (-5., -7.),
            (1., -7.),
            (5., -3.),
            (5., 7.),
            (-5., 7.),
            (-5., -7.),
            (1., -7.),
            (1., -3.),
            (5., -3.),
        ]),
        "copy" => {
            boxx(-3., -3., 10., 11.);
            path(&[(-6., 4.), (-7., 4.), (-7., -7.), (3., -7.), (3., -6.)])
        }
        "drive" => {
            boxx(-8., -1., 16., 7.);
            path(&[(-8., 0.), (-5., -6.), (5., -6.), (8., 0.)]);
            dot(5., 2.5, 1.);
            dot(1.5, 2.5, 1.)
        }
        "back" => path(&[(2., -5.), (-3., 0.), (2., 5.)]),
        "next" => path(&[(-2., -5.), (3., 0.), (-2., 5.)]),
        "up" => {
            path(&[(-6., 0.), (0., -6.), (6., 0.)]);
            path(&[(0., -6.), (0., 7.)])
        }
        "plus" => {
            path(&[(-6., 0.), (6., 0.)]);
            path(&[(0., -6.), (0., 6.)])
        }
        "minus" => path(&[(-6., 0.), (6., 0.)]),
        "close" => {
            path(&[(-5., -5.), (5., 5.)]);
            path(&[(-5., 5.), (5., -5.)])
        }
        "focus" => {
            circle(0., 0., 6.);
            dot(0., 0., 1.8);
            for a in 0..4 {
                let v = Vec2::angled(a as f32 * 1.570796);
                p.line_segment([at + v * s * 5., at + v * s * 9.], pen);
            }
        }
        "settings" => {
            for (y, x) in [(-5., 3.), (0., -3.), (5., 2.)] {
                path(&[(-7., y), (7., y)]);
                dot(x, y, 2.3);
            }
        }
        "lock" => {
            boxx(-5., -1., 10., 8.);
            path(&[(-3., -1.), (-3., -5.), (0., -7.), (3., -5.), (3., -1.)])
        }
        "expand" => {
            path(&[(-7., -2.), (-7., -7.), (-2., -7.)]);
            path(&[(2., 7.), (7., 7.), (7., 2.)]);
            path(&[(2., -7.), (7., -7.), (7., -2.)]);
            path(&[(-7., 2.), (-7., 7.), (-2., 7.)])
        }
        "filter" => {
            path(&[(-7., -5.), (7., -5.)]);
            path(&[(-5., 0.), (5., 0.)]);
            path(&[(-2., 5.), (2., 5.)])
        }
        "list" => {
            for y in [-5., 0., 5.] {
                dot(-7., y, 1.1);
                path(&[(-3., y), (7., y)])
            }
        }
        _ => {}
    }
}
pub fn hit(ui: &Ui, r: Rect) -> Response {
    ui.interact(
        r,
        ui.make_persistent_id((r.min.x as i32, r.min.y as i32, r.width() as i32)),
        Sense::click(),
    )
    .on_hover_cursor(CursorIcon::PointingHand)
}
/// Keep interaction rectangles fixed while the painted surfaces move.
pub fn ease(ui: &Ui, id: Id, active: bool, seconds: f32) -> f32 {
    if ui.style().animation_time == 0. {
        return if active { 1. } else { 0. };
    }
    let x = ui.ctx().animate_bool_with_time(id, active, seconds);
    x * x * (3. - 2. * x)
}

pub fn aura(p: &Painter, r: Rect, c: Color32, intensity: f32) {
    if intensity <= 0.001 {
        return;
    }
    for i in [8., 5., 3., 1.5] {
        p.rect_filled(
            r.expand(i),
            10. + i,
            c.gamma_multiply(intensity * (0.012 + 0.054 / i)),
        );
    }
}
pub fn button(ui: &Ui, bounds: Rect, symbol: &str, label: &str, style: u8) -> Response {
    let resp = hit(ui, bounds);
    let p = ui.painter();
    let hover = resp.hovered() || resp.has_focus();
    let t = ease(ui, resp.id.with("glow"), hover, 0.19);
    let motion = if ui.style().animation_time > 0. {
        1.
    } else {
        0.
    };
    let click = ease(
        ui,
        resp.id.with("press"),
        resp.is_pointer_button_down_on(),
        0.075,
    );
    let lift = t * motion;
    let pop = (t * std::f32::consts::PI).sin() * motion;
    let r = bounds
        .translate(vec2(0., -1.6 * lift + click * 1.6 * motion))
        .expand(0.65 * lift - 1.7 * click * motion);
    let base = match style {
        1 => Color32::from_rgb(96, 78, 223).lerp_to_gamma(color(0), t),
        2 => Color32::from_rgb(28, 33, 63).lerp_to_gamma(Color32::from_rgb(46, 55, 96), t),
        3 => Color32::from_rgb(41, 38, 84).lerp_to_gamma(Color32::from_rgb(48, 64, 117), t),
        _ => Color32::from_rgb(24, 56, 66).gamma_multiply(t),
    };
    let fg = match style {
        1 => Color32::WHITE,
        3 => Color32::from_rgb(204, 194, 255).lerp_to_gamma(INK, t),
        2 => INK.lerp_to_gamma(ACCENT, t),
        _ => DIM.lerp_to_gamma(ACCENT, t),
    };
    aura(p, r, ACCENT, t * if style == 1 { 1.5 } else { 0.96 });
    if style == 1 || style == 3 {
        let primary = style == 1;
        let col = if primary {
            Color32::from_rgb(64, 127, 231)
        } else {
            Color32::from_rgb(23, 38, 78)
        };
        crate::deck::plate(
            p,
            r,
            if primary { 10. } else { 7. },
            base,
            col.lerp_to_gamma(ACCENT, 0.28 * t),
            if primary {
                Color32::from_rgb(156, 171, 255)
            } else {
                Color32::from_rgb(77, 77, 139)
            },
        );
    } else {
        p.rect_filled(r, 8, base);
    }
    // One reflected streak traverses the control on entry, then settles.
    if hover && motion > 0. {
        let phase = ease(ui, resp.id.with("sweep"), true, 0.43);
        let gain = (phase * std::f32::consts::PI).sin().max(0.);
        if gain > 0.001 {
            let cp = p.with_clip_rect(r.shrink(2.5));
            let x = lerp(r.left() - 19.0..=r.right() + 19., phase);
            for (dx, alpha) in [(12_f32, 14.), (5., 30.), (2., 21.)] {
                cp.line_segment(
                    [pos2(x + 8., r.top() - 4.), pos2(x - 8., r.bottom() + 4.)],
                    Stroke::new(dx, Color32::from_white_alpha((gain * alpha) as u8)),
                );
            }
        }
    } else if motion > 0. {
        ease(ui, resp.id.with("sweep"), false, 0.09);
    }
    if style == 2 || (style == 0 && t > 0.) {
        let rim = if style == 2 {
            Color32::from_rgb(59, 66, 107)
        } else {
            Color32::TRANSPARENT
        };
        p.rect_stroke(
            r,
            9,
            Stroke::new(
                1_f32,
                rim.lerp_to_gamma(
                    if style == 1 {
                        INK
                    } else {
                        ACCENT.gamma_multiply(0.69)
                    },
                    t,
                ),
            ),
            StrokeKind::Inside,
        );
    }
    let center = r.center();
    let galley = p.layout_no_wrap(
        label.into(),
        FontId::new(13., FontFamily::Name("strong".into())),
        fg,
    );
    let has_icon = !symbol.is_empty();
    if has_icon {
        let mut at = if label.is_empty() {
            center
        } else {
            center - vec2(galley.size().x / 2. + 4., 0.)
        };
        at += match symbol {
            "next" => vec2(2.8 * lift, 0.),
            "back" => vec2(-2.8 * lift, 0.),
            "rocket" => vec2(pop * 2., -pop * 2.),
            "up" | "folder" => vec2(0., -2. * pop),
            "copy" => vec2(pop, -pop),
            _ => Vec2::ZERO,
        };
        let scale = (if label.is_empty() { 1. } else { 0.94 }) + 0.10 * lift + 0.095 * pop
            - 0.12 * click * motion;
        if symbol == "settings" {
            for (y, x) in [(-5., 3.), (0., -3.), (5., 2.)] {
                p.line_segment(
                    [at + vec2(-7., y) * scale, at + vec2(7., y) * scale],
                    Stroke::new(1.5_f32, fg),
                );
                p.circle_filled(at + vec2(x * (1. - 2. * lift), y) * scale, 2.3 * scale, fg);
            }
        } else {
            icon(p, at, symbol, fg, scale)
        }
    }
    if !label.is_empty() {
        p.galley(
            center - galley.size() / 2. + vec2(if has_icon { 12. + lift } else { 0. }, 0.),
            galley,
            fg,
        );
    }
    resp
}
pub fn donut(
    ui: &Ui,
    at: Pos2,
    r: f32,
    sizes: &[u64; 8],
    total: u64,
    t: f32,
    hovered: Option<usize>,
) {
    let mut angle = -std::f32::consts::FRAC_PI_2;
    let mut order = [0, 1, 2, 3, 4, 5, 6, 7];
    order.sort_by_key(|k| std::cmp::Reverse(sizes[*k]));
    let p = ui.painter();
    p.circle_stroke(at, r, (8., LINE));
    for k in order {
        let arc = sizes[k] as f32 / total.max(1) as f32 * std::f32::consts::TAU * t;
        let active = ease(ui, Id::new(("sector", k)), hovered == Some(k), 0.225);
        let muted = ease(
            ui,
            Id::new(("dim-sector", k)),
            hovered.is_some() && hovered != Some(k),
            0.18,
        );
        let shift = if ui.style().animation_time > 0. {
            active
        } else {
            0.
        };
        if arc > 0.02 {
            let count = (arc * 25.) as usize + 2;
            let points: Vec<_> = (0..=count)
                .map(|i| {
                    at + Vec2::angled(angle + 0.009 + (arc - 0.018) * i as f32 / count as f32)
                        * (r + shift * 4.)
                })
                .collect();
            if active > 0.001 {
                p.add(Shape::line(
                    points.clone(),
                    Stroke::new(18_f32, color(k).gamma_multiply(0.13 * active)),
                ));
            }
            let c = color(k)
                .lerp_to_gamma(INK, active * 0.17)
                .gamma_multiply(1. - 0.65 * muted);
            p.add(Shape::line(points, Stroke::new(8. + 3. * shift, c)));
        }
        angle += arc;
    }
}
pub fn segment(pointer: Pos2, at: Pos2, r: f32, sizes: &[u64; 8]) -> Option<usize> {
    let v = pointer - at;
    if (v.length() - r).abs() > 12. {
        return None;
    }
    let mut order = [0, 1, 2, 3, 4, 5, 6, 7];
    order.sort_by_key(|k| std::cmp::Reverse(sizes[*k]));
    let f = (v.angle() + std::f32::consts::FRAC_PI_2).rem_euclid(std::f32::consts::TAU)
        / std::f32::consts::TAU;
    let mut pos = f * sizes.iter().sum::<u64>() as f32;
    for k in order {
        pos -= sizes[k] as f32;
        if pos < 0. {
            return Some(k);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pick_segment_by_area() {
        let sizes = [25, 0, 0, 75, 0, 0, 0, 0];
        assert_eq!(segment(pos2(40., 0.), Pos2::ZERO, 40., &sizes), Some(3));
        assert_eq!(segment(pos2(-28., -28.), Pos2::ZERO, 40., &sizes), Some(0));
        assert_eq!(segment(Pos2::ZERO, Pos2::ZERO, 40., &sizes), None);
        assert_eq!(segment(pos2(40., 0.), Pos2::ZERO, 40., &[0; 8]), None);
    }
}
