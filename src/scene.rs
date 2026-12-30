use crate::{
    art::*,
    universe::{Body, Viewport},
};
use egui::*;
use file_galaxy::index::*;
use std::time::Instant;

#[derive(Clone, Copy)]
pub(crate) struct Pose {
    yaw: f32,
    pitch: f32,
    zoom: f32,
    pan: Vec2,
}
impl Default for Pose {
    fn default() -> Self {
        Self {
            yaw: 0.,
            pitch: 0.48,
            zoom: 1.,
            pan: Vec2::ZERO,
        }
    }
}
impl Pose {
    fn project(self, rad: f32, a: f32, h: f32) -> (Vec2, f32, f32) {
        let (sin, cos) = (a + self.yaw).sin_cos();
        let (s, c) = self.pitch.sin_cos();
        let z = rad * sin * c - h * s;
        let perspective = 7. / (7. - z);
        (
            vec2(rad * cos, rad * sin * s + h * c) * perspective,
            z,
            perspective,
        )
    }
}
// The same body spans two views. The parent orbit contracts around it, then
// the children emerge from behind it. Hold the seam until the worker replies.
#[derive(Clone, Copy)]
struct Passage {
    start: Instant,
    rest: Pose,
    parent: bool,
    outgoing: bool,
    object: Id,
}
impl Passage {
    fn duration(self) -> f32 {
        if self.parent { 0.53 } else { 0.47 }
    }
    fn sample(self, progress: f32, slot: Option<usize>, clock: f32) -> (Pose, f32) {
        let t = if self.outgoing {
            progress
        } else {
            1. - progress
        };
        let w = (t * t * t * (10. + t * (-15. + 6. * t))).clamp(0., 1.);
        let bend = (t * std::f32::consts::PI).sin().powi(2);
        let mut pose = self.rest;
        let heading = (pose.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        pose.yaw = heading * (1. - w) + bend * if self.parent { 0.17 } else { -0.42 };
        pose.pitch = lerp(pose.pitch..=0.48, w) - 0.14 * bend;
        pose.zoom = (pose.zoom.ln() * (1. - w)).exp()
            * if self.parent {
                1. + 0.65 * bend
            } else {
                1. - 0.53 * bend
            };
        let aim = slot
            .filter(|_| self.parent)
            .map(|i| -position(pose, i, clock).0)
            .unwrap_or_default();
        let follow = 1. - (1. - w).powi(2);
        pose.pan =
            (pose.pan * (1. - follow) + aim * follow * (1. - w.powi(2))) + vec2(0.09, -0.13) * bend;
        (pose, w)
    }
}
pub struct Camera {
    pub(crate) pose: Pose,
    passage: Option<Passage>,
    pub(crate) restore: Option<Pose>,
    drag: Option<(Pos2, bool)>,
    tween: Option<(Instant, f32, Pose, Pose)>,
    intro: Option<Instant>,
    positions: Vec<(Id, Vec2)>,
    pub mode: usize,
    pub reduced: bool,
    pub labels: bool,
    pub live: bool,
    pub continuous: bool,
    pub seconds: f32,
    pub map_hover: Option<Id>,
    pub list_hover: Option<Id>,
    pub category_hover: Option<usize>,
    tick: Instant,
    last_activity: Instant,
}
pub enum Hit {
    Select(Id),
    Enter(Id),
    Cluster,
}
impl Camera {
    pub fn new(mode: usize, reduced: bool) -> Self {
        Self {
            pose: Pose::default(),
            passage: None,
            restore: None,
            drag: None,
            tween: None,
            intro: None,
            positions: vec![],
            mode,
            reduced,
            labels: true,
            live: !reduced,
            continuous: false,
            seconds: 0.,
            map_hover: None,
            list_hover: None,
            category_hover: None,
            tick: Instant::now(),
            last_activity: Instant::now(),
        }
    }
    pub fn launch(&mut self, slow: bool) {
        if self.reduced {
            return;
        }
        self.interrupt();
        self.map_hover = None;
        self.list_hover = None;
        self.category_hover = None;
        self.pose = Pose {
            zoom: 0.034,
            yaw: -0.68,
            pitch: 0.14,
            pan: Vec2::ZERO,
        };
        self.go(
            Pose::default(),
            if slow {
                crate::voyage::TOUR
            } else {
                crate::voyage::SHORT
            },
        );
        self.intro = self.tween.map(|a| a.0);
    }
    pub fn flight_time(&self) -> f32 {
        if let (Some(start), Some((_, dur, _, _))) = (self.intro, self.tween) {
            (start.elapsed().as_secs_f32() / dur).min(1.)
        } else {
            1.
        }
    }
    fn go(&mut self, end: Pose, dur: f32) {
        self.passage = None;
        if self.reduced {
            self.pose = end;
            self.tween = None
        } else {
            self.tween = Some((Instant::now(), dur, self.pose, end))
        }
    }
    pub fn reset(&mut self) {
        self.intro = None;
        self.go(Pose::default(), 0.45)
    }
    pub fn zoom(&mut self, k: f32) {
        self.interrupt();
        self.pose.zoom = (self.pose.zoom * k).clamp(0.35, 6.)
    }
    pub fn focus(&mut self, id: Id) {
        let delta = self
            .positions
            .iter()
            .find(|x| x.0 == id)
            .map_or(Vec2::ZERO, |x| x.1);
        self.go(
            Pose {
                zoom: 2.65,
                pan: -delta,
                ..self.pose
            },
            0.56,
        )
    }
    pub fn depart(&mut self, id: Id, back: bool) {
        self.interrupt();
        if !self.reduced {
            self.passage = Some(Passage {
                start: Instant::now(),
                rest: self.pose,
                parent: !back,
                outgoing: true,
                object: id,
            });
        }
    }
    pub fn arrive(&mut self, back: bool, child: Option<Id>, view: &View) {
        self.interrupt();
        self.map_hover = None;
        self.list_hover = None;
        let rest = self.restore.take().filter(|_| back).unwrap_or_default();
        self.pose = rest;
        if self.reduced {
            return;
        }
        if let Some(id) = child {
            self.passage = Some(Passage {
                start: Instant::now(),
                rest,
                parent: back,
                outgoing: false,
                object: if back { id } else { view.here.id },
            });
        } else {
            self.pose.zoom = 0.58;
            self.pose.yaw = -0.42;
            self.reset();
        }
    }
    pub fn interrupt(&mut self) {
        if let Some(pass) = self.passage.take() {
            self.pose = pass.rest;
        }
        if self.intro.take().is_some() {
            self.pose = Pose::default()
        }
        self.tween = None;
    }
    pub fn playing(&self) -> bool {
        self.tween.is_some()
            || self
                .passage
                .is_some_and(|p| !p.outgoing || p.start.elapsed().as_secs_f32() < p.duration())
    }
    pub fn travelling(&self) -> bool {
        self.passage.is_some()
    }
    pub fn reveal(&self, index: usize) -> f32 {
        if let Some(pass) = self.passage
            && !pass.outgoing
        {
            let time = pass.start.elapsed().as_secs_f32() / pass.duration();
            let x = ((time - 0.025 * (index.min(8) as f32)) / 0.78).clamp(0., 1.);
            return x * x * (3. - 2. * x);
        }
        1.
    }
    pub fn bearings(&self) -> (f32, f32) {
        (self.pose.yaw, self.pose.zoom)
    }
    pub fn rotate(&mut self, t: f32) {
        self.pose.yaw = t
    }
    fn step(&mut self) -> (f32, f32) {
        if let Some((start, dur, a, b)) = self.tween {
            let t = (start.elapsed().as_secs_f32() / dur).min(1.);
            let f = if self.intro.is_some() {
                crate::voyage::smooth(0.52, 0.995, t)
            } else {
                t * t * t * (10. + t * (-15. + 6. * t))
            };
            self.pose = Pose {
                yaw: lerp(a.yaw..=b.yaw, f),
                pitch: lerp(a.pitch..=b.pitch, f),
                zoom: lerp(a.zoom..=b.zoom, f),
                pan: (a.pan * a.zoom * (1. - f) + b.pan * b.zoom * f) / lerp(a.zoom..=b.zoom, f),
            };
            if t >= 1. {
                self.tween = None;
                self.intro = None;
            }
            if self.intro.is_some() {
                return (t, (std::f32::consts::PI * t).sin());
            }
        }
        (1., 0.)
    }
    pub fn show(
        &mut self,
        ui: &mut Ui,
        r: Rect,
        space: &mut Viewport,
        view: &View,
        sel: Id,
    ) -> Option<Hit> {
        let resp = ui.interact(r, egui::Id::new("cosmos"), Sense::click_and_drag());
        let unit = (r.width() / 5.25).min(r.height() / 3.55);
        // Preserve strokes which start and finish in the same capped frame.
        let mut delta = Vec2::ZERO;
        let mut pan = false;
        ui.input(|input| {
            for event in &input.events {
                match event {
                    Event::PointerButton {
                        pos,
                        button,
                        pressed: true,
                        modifiers,
                        ..
                    } if r.contains(*pos) && pos.y < r.bottom() - 58. => {
                        self.drag =
                            Some((*pos, *button != PointerButton::Primary || modifiers.shift));
                    }
                    Event::PointerMoved(pos) => {
                        if let Some((old, is_pan)) = self.drag {
                            delta += *pos - old;
                            pan = is_pan;
                            self.drag = Some((*pos, is_pan));
                        }
                    }
                    Event::PointerButton { pressed: false, .. } | Event::PointerGone => {
                        self.drag = None
                    }
                    _ => {}
                }
            }
        });
        if delta.length_sq() > 0.
            && ui
                .ctx()
                .layer_id_at(resp.interact_pointer_pos().unwrap_or(r.center()))
                == Some(ui.layer_id())
        {
            self.interrupt();
            if pan {
                self.pose.pan += delta / (unit * self.pose.zoom)
            } else {
                self.pose.yaw += delta.x * 0.006;
                self.pose.pitch = (self.pose.pitch + delta.y * 0.006).clamp(-1.5, 1.5)
            }
        }
        if resp.hovered() {
            let wheel = ui.input(|i| i.raw_scroll_delta.y);
            if wheel != 0. {
                self.zoom((wheel * 0.0025).exp())
            }
        }
        let (flight, _) = self.step();
        if ui.input(|i| !i.events.is_empty()) {
            self.last_activity = Instant::now();
        }
        let now = Instant::now();
        let delta = now.duration_since(self.tick).as_secs_f32().min(0.06);
        self.tick = now;
        if self.live
            && !self.reduced
            && ui.input(|i| i.focused)
            && (self.continuous
                || self.last_activity.elapsed().as_secs() < if self.mode == 0 { 10 } else { 60 })
        {
            self.seconds += delta;
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs_f32(
                    1. / [18., 30., 60.][self.mode],
                ));
        }
        let t = self.seconds;
        let limit = [14, 34, 72][self.mode];
        let count = view.rows.len().min(limit);
        let mut indices: Vec<_> = (0..count).collect();
        let target = self.passage.map(|pass| pass.object).unwrap_or(sel);
        if let Some(i) = view.rows.iter().position(|it| it.id == target)
            && i >= count
            && count > 0
        {
            indices[count - 1] = i;
        }
        let mut warp = 0.;
        let mut anchor = None;
        let mut path = 0.;
        if let Some(pass) = self.passage {
            let slot = indices.iter().position(|i| view.rows[*i].id == pass.object);
            let u = (pass.start.elapsed().as_secs_f32() / pass.duration()).min(1.);
            (self.pose, warp) = pass.sample(u, slot, t);
            path = if pass.parent { warp } else { 2. - warp };
            anchor = Some(if pass.parent && slot.is_some() {
                pass.object
            } else {
                view.here.id
            });
            if !pass.outgoing && u >= 1. {
                self.pose = pass.rest;
                self.passage = None;
            }
        }
        let cam = self.pose;
        // Keep the full orbital disc in the frame when turning toward a pole.
        let unit = unit.min(r.height() / (1.13 + 4.63 * cam.pitch.sin().abs()));
        let mut p = ui.painter().with_clip_rect(r);
        let center = r.center() - vec2(0., 6.);
        let scale = unit * cam.zoom;
        let origin = center + cam.pan * scale;
        space.configure(
            r,
            unit,
            t,
            self.mode,
            [cam.yaw, cam.pitch, cam.zoom, flight],
            origin,
        );
        space.data.transit = [warp, path, 0., 0.];
        if flight < 1. {
            crate::voyage::populate(space, flight);
            if flight < 0.548 {
                self.positions.clear();
                return None;
            }
        }
        let extras = view.total.saturating_sub(count);
        let mut cluster = None;
        if extras > 0 && warp < 0.92 {
            for j in 0..[12, 24, 36][self.mode] {
                let (v, z, s) = cam.project(
                    2.14 + seed(j * 3) * 0.18,
                    -2.61 + seed(j * 3 + 1) * 0.64 + 0.07 * t.sin(),
                    seed(j * 3 + 2) * 0.16 - 0.08,
                );
                let pos = origin + v * scale;
                if r.contains(pos) {
                    space.push(Body::world(
                        [v.x / s, v.y / s, z, (0.008 + seed(j) * 0.017) * (1. - warp)],
                        j as usize,
                        7,
                        false,
                        false,
                    ));
                }
            }
            cluster = Some(origin + cam.project(2.21, -2.34, 0.).0 * scale);
        }
        let max = view
            .rows
            .iter()
            .map(|n| n.item.bytes)
            .max()
            .unwrap_or(1)
            .max(1) as f32;
        self.positions.clear();
        let core = view.here.id != 0;
        let mut bodies = vec![(
            0.,
            origin,
            (if core { 0.235 } else { 0.30 }) * scale,
            &view.here,
            0,
        )];
        for (slot, i) in indices.into_iter().enumerate() {
            let row = &view.rows[i];
            let (v, z, s) = position(cam, slot, t);
            self.positions.push((row.id, v));
            let at = origin + v * scale;
            let mut radius = (0.086 + 0.26 * (row.item.bytes as f32 / max).sqrt()) * s * scale;
            if view.stats.browse && row.item.dir {
                radius = 0.277 * s * scale;
            }
            if !row.item.dir {
                radius *= 0.69
            }
            if slot >= 7 {
                radius *= if view.stats.browse && row.item.dir {
                    0.44
                } else {
                    0.6
                }
            }
            if !r.expand(radius * 2.).contains(at) {
                continue;
            }
            bodies.push((z, at, radius.max(2.), row, slot))
        }
        // Drop tessellation when a page contains many small objects.
        if flight >= 0.76
            && warp < 0.24
            && space.data.focus[2] > 24.
            && bodies.len() > 20
            && cam.zoom < 1.6
        {
            space.data.focus[2] = 24.;
        }
        bodies.sort_by(|a, b| a.0.total_cmp(&b.0));
        let pointer = if resp.dragged() || self.travelling() || flight < 1. {
            None
        } else {
            resp.hover_pos()
        };
        let mut hover = None;
        for &(_, at, radius, row, _) in &bodies {
            if pointer.is_some_and(|pt| pt.distance(at) < radius.max(9.) + 4.) {
                hover = Some(row.id)
            }
        }
        // Animate by bounded slot, never by unbounded index ID.
        let mut heat = [0f32; 73];
        for &(depth_z, at, radius, row, slot) in &bodies {
            let here = row.id == view.here.id;
            let index = if here { 72 } else { slot };
            let hot =
                !self.travelling() && hover.or(self.map_hover).or(self.list_hover) == Some(row.id);
            let related = self.category_hover == Some(row.item.kind) && !here;
            let amount =
                crate::widgets::ease(ui, egui::Id::new(("world-motion", index)), hot, 0.255);
            let accent =
                crate::widgets::ease(ui, egui::Id::new(("category-motion", index)), related, 0.18);
            heat[index] = amount;
            if !here || core {
                let key = seed(row.id as u32 + 91);
                let motion = if self.reduced {
                    0.
                } else {
                    amount * (1. - warp)
                };
                let (lift, size, offset) = crate::effects::reaction(row.item.kind, motion, key);
                let hero = Some(row.id) == anchor;
                let z = (depth_z + lift) * if hero { 1. - warp } else { 1. };
                let radius = if hero {
                    lerp(radius * size..=unit * 0.91, warp)
                } else {
                    radius * size * (1. - warp * warp)
                };
                if radius < 0.65 {
                    continue;
                }
                let at = at + offset;
                let at = if hero {
                    at + (center - at) * (1. - (1. - warp).powi(2))
                } else {
                    at
                };
                let depth = 1. - z / 7.;
                let xy = (at - origin) / scale * depth;
                let radius = radius / scale * depth;
                let mut body = Body::world(
                    [xy.x, xy.y, z, radius],
                    row.id,
                    row.item.kind,
                    row.item.dir,
                    row.id == sel,
                );
                body.material[3] = (body.material[3] + 2.6 * amount + 1.5 * accent) * (1. - warp)
                    + if hero { 1.45 * warp } else { 0. };
                body.fx[0] = motion;
                if row.item.kind == 0 {
                    body.tint[3] -= motion * (0.2 + key * 0.12);
                    body.material[2] *= 1. + 0.13 * motion;
                }
                if row.item.kind == 2 {
                    body.tint[3] += 0.22 * motion;
                }
                space.push(body);
                if !here
                    && warp < 0.94
                    && row.item.dir
                    && slot < 6
                    && self.mode != 0
                    && radius * scale > 17.
                {
                    let key = seed(row.id as u32 + 73);
                    let a = t * (0.37 + key * 0.25) + key * 20. + cam.yaw;
                    let d = radius * (body.material[2].max(1.) + 0.5 + key * 0.4);
                    let tilt = cam.pitch + 0.35 * key;
                    let offset = emath::Rot2::from_angle(body.tint[3])
                        * vec2(a.cos(), a.sin() * tilt.sin())
                        * d;
                    space.push(Body::world(
                        [
                            xy.x + offset.x,
                            xy.y + offset.y,
                            z + a.sin() * tilt.cos() * d,
                            radius * (0.08 + key * 0.065) * (1. - warp),
                        ],
                        row.id + 303,
                        7,
                        false,
                        false,
                    ));
                }
            }
        }
        gradient(
            &p,
            Rect::from_min_size(r.min, vec2(r.width(), 46.)),
            Color32::from_black_alpha(65),
            Color32::TRANSPARENT,
        );
        gradient(
            &p,
            Rect::from_min_size(r.left_bottom() - vec2(0., 85.), vec2(r.width(), 85.)),
            Color32::TRANSPARENT,
            Color32::from_black_alpha(116),
        );
        if flight < 0.82 {
            return None;
        }
        if warp > 0.001 {
            p.set_opacity((1. - warp * 3.).clamp(0., 1.));
        }
        let mut areas: Vec<Rect> = bodies
            .iter()
            .map(|it| Rect::from_center_size(it.1, Vec2::splat(it.2 * 1.85)))
            .collect();
        areas.push(Rect::from_center_size(
            r.center_bottom() - vec2(0., 36.),
            vec2(280., 46.),
        ));
        bodies.sort_by_key(|x| (x.3.id != sel, Some(x.3.id) != hover, x.4));
        let mut on_cluster = false;
        if let Some(at) = cluster {
            let area = Rect::from_center_size(at - vec2(0., 17.), vec2(118., 22.));
            p.rect_filled(area, 6, Color32::from_black_alpha(170));
            text(
                &p,
                area.center(),
                Align2::CENTER_CENTER,
                format!("Ещё {extras}"),
                12.,
                INK,
            );
            on_cluster = pointer.is_some_and(|pt| area.contains(pt));
        }
        for &(depth_z, at, radius, row, slot) in &bodies {
            let _ = depth_z;
            let active = row.id == sel;
            let amount = heat[if row.id == view.here.id { 72 } else { slot }];
            let raise = if self.reduced { 0. } else { amount };
            let highlight = color(row.item.kind).lerp_to_gamma(INK, 0.43);
            let key = seed(row.id as u32 + 91);
            let (_, size, offset) = crate::effects::reaction(row.item.kind, raise, key);
            let above = at + offset;
            let ring = radius * size + 9.;
            if amount > 0.001 {
                if self.reduced {
                    p.circle_stroke(above, ring, (1.5, highlight.gamma_multiply(amount)));
                } else {
                    crate::effects::paint(
                        &p,
                        above,
                        radius * size,
                        if row.id == 0 { 8 } else { row.item.kind },
                        if row.id != view.here.id
                            && view
                                .rows
                                .iter()
                                .take(limit)
                                .filter(|r| r.item.kind == row.item.kind)
                                .nth(1)
                                .is_some()
                        {
                            row.id % 3
                        } else {
                            0
                        },
                        amount,
                        t,
                        key,
                        self.mode == 0,
                    );
                }
            }
            if active && row.id != view.here.id {
                let fade = (t * 2.7).sin() * 0.5 + 0.5;
                let clr = if active { ACCENT } else { INK };
                for k in 0..4 {
                    let a = k as f32 * std::f32::consts::FRAC_PI_2 + t * 0.26;
                    let pts = (0..=14)
                        .map(|i| {
                            above + Vec2::angled(a + i as f32 * 0.039) * (ring - 2. + fade * 3.)
                        })
                        .collect();
                    p.add(Shape::line(pts, Stroke::new(1.65_f32, clr)));
                }
            }
            if flight < 0.7
                || (!active && hover != Some(row.id) && (!self.labels || slot > 11 || radius < 6.))
            {
                continue;
            }
            if row.id == view.here.id && !active && hover != Some(row.id) {
                continue;
            }
            let name = if view.stats.browse
                && row.id == 0
                && std::env::var_os("USERPROFILE")
                    .is_some_and(|s| std::path::Path::new(&s) == row.path)
            {
                "Мои файлы".into()
            } else if row.id == 0 && row.name() == "Sample Galaxy" {
                "Демогалактика".into()
            } else {
                short(&row.name(), 17)
            };
            let gal = p.layout_no_wrap(
                name,
                FontId::new(14., FontFamily::Name("strong".into())),
                INK,
            );
            let size = vec2((gal.size().x + 24.).max(77.), 42.);
            let delta = vec2(0., radius + 34.);
            let Some(area) = [
                at + delta,
                at - delta,
                at + vec2(radius + size.x / 2. + 8., 0.),
                at - vec2(radius + size.x / 2. + 8., 0.),
            ]
            .into_iter()
            .map(|c| Rect::from_center_size(c, size))
            .find(|a| r.contains_rect(*a) && !areas.iter().any(|b| b.intersects(*a))) else {
                continue;
            };
            areas.push(area);
            if pointer.is_some_and(|pt| area.contains(pt)) {
                hover = Some(row.id)
            }
            let glow = active || hover == Some(row.id);
            // The tag grows around its anchor without moving the hit box.
            let area = area.expand2(vec2(5., 1.) * raise);
            if amount > 0.001 {
                crate::widgets::aura(&p, area, highlight, amount);
            }
            crate::deck::nameplate(&p, area, row.item.kind, active, amount);
            if amount > 0.001 {
                let half = (area.width() * 0.5 - 12.) * amount;
                p.line_segment(
                    [
                        area.center_bottom() - vec2(half, 1.),
                        area.center_bottom() + vec2(half, -1.),
                    ],
                    Stroke::new(1.7_f32, highlight.gamma_multiply(amount)),
                );
            }
            p.galley(area.center_top() + vec2(-gal.size().x / 2., 3.), gal, INK);
            text(
                &p,
                area.center_bottom() - vec2(0., 4.),
                Align2::CENTER_BOTTOM,
                if view.stats.browse && row.item.dir {
                    "Папка".into()
                } else {
                    bytes(row.item.bytes)
                },
                12.,
                if glow { highlight } else { DIM },
            );
        }
        if self.map_hover != hover {
            self.map_hover = hover;
            ui.ctx().request_repaint();
        }
        if resp.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing)
        } else if hover.is_some() || on_cluster {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand)
        }
        if on_cluster && resp.clicked() {
            return Some(Hit::Cluster);
        }
        if let Some(id) = hover {
            if resp.double_clicked() {
                return Some(Hit::Enter(id));
            }
            if resp.clicked() {
                return Some(Hit::Select(id));
            }
        }
        None
    }
}
fn position(pose: Pose, i: usize, t: f32) -> (Vec2, f32, f32) {
    let (rad, angle, h) = match i {
        0 => (1.86, 3.80, -0.22),
        1 => (1.88, -0.57, -0.13),
        2 => (1.85, 0.50, 0.045),
        3 => (1.8, 2.47, 0.08),
        4 => (2.22, -1.53, -0.17),
        5 => (1.66, 1.44, 0.1),
        6 => (2.18, 3.13, -0.04),
        _ => (
            0.87 + seed(i as u32 * 7) * 1.23,
            i as f32 * 2.39996,
            seed(i as u32) * 0.59 - 0.3,
        ),
    };
    pose.project(
        rad,
        angle + 0.073 * (t * 0.17 + i as f32 * 0.69).sin(),
        h + 0.035 * (t * 0.37 + i as f32).sin(),
    )
}
use file_galaxy::index::Id;
#[cfg(test)]
mod tests {
    use super::*;
    use file_galaxy::sample;

    #[test]
    fn both_sides_of_flight_match_at_handoff_and_reverse() {
        let rest = Pose {
            yaw: 0.72,
            pitch: 1.04,
            zoom: 1.56,
            pan: vec2(0.42, 0.83),
        };
        for parent in [false, true] {
            let from = Passage {
                start: Instant::now(),
                rest,
                parent,
                outgoing: true,
                object: 5,
            };
            let to = Passage {
                outgoing: false,
                ..from
            };
            for i in 0..=50 {
                let t = i as f32 / 50.;
                let (a, w) = from.sample(t, Some(3), 4.);
                let (b, v) = to.sample(1. - t, Some(3), 4.);
                assert!(
                    (a.zoom - b.zoom).abs() < 0.0001
                        && (a.pan - b.pan).length() < 0.0001
                        && (w - v).abs() < 0.0001
                );
                assert!(a.zoom > 0. && (0.0..=1.0).contains(&w));
            }
            let (middle, w) = from.sample(1., Some(3), 4.);
            assert!((middle.zoom - 1.).abs() < 1e-5 && middle.pan.length() < 1e-5 && w == 1.);
            assert!((middle.pitch - 0.48).abs() < 1e-5 && middle.yaw.abs() < 1e-5);
            let (end, _) = to.sample(1., Some(3), 4.);
            assert!((rest.zoom - end.zoom).abs() < 1e-5 && (rest.pan - end.pan).length() < 1e-5);
        }
    }

    #[test]
    fn reduced_motion_skips_both_parts_and_interrupt_restores_view() {
        let v = sample::galaxy().view(&Query::default());
        let mut cam = Camera::new(0, true);
        cam.depart(1, false);
        assert!(!cam.playing());
        cam.arrive(true, Some(1), &v);
        assert!(!cam.travelling());
        cam.reduced = false;
        cam.pose.zoom = 1.6;
        cam.depart(1, false);
        assert!(cam.travelling());
        cam.interrupt();
        assert_eq!(cam.pose.zoom, 1.6);
        assert!(!cam.playing());
    }
    #[test]
    fn hovering_lifts_only_the_target_then_settles_without_clicking() {
        let ctx = Context::default();
        let mut fonts = FontDefinitions::default();
        let family = fonts.families[&FontFamily::Proportional].clone();
        fonts
            .families
            .insert(FontFamily::Name("strong".into()), family);
        ctx.set_fonts(fonts);
        let view = sample::galaxy().view(&Query::default());
        let target = view.rows[1].id;
        let mut camera = Camera::new(1, false);
        camera.live = false;
        let mut space = Viewport::default();
        let bounds = Rect::from_min_size(Pos2::ZERO, vec2(1050., 710.));
        let pt = bounds.center() - vec2(0., 6.) + position(camera.pose, 1, 0.).0 * 200.;
        let mut tick = 0;
        let mut frame = |camera: &mut Camera, hover: bool| {
            tick += 1;
            let input = RawInput {
                time: Some(tick as f64 / 60.),
                screen_rect: Some(bounds),
                events: vec![Event::PointerMoved(if hover { pt } else { pos2(16., 28.) })],
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
                    if camera.reduced {
                        ui.style_mut().animation_time = 0.;
                    }
                    assert!(camera.show(ui, bounds, &mut space, &view, 1).is_none());
                });
            });
            let world = space.data.bodies[..space.n as usize]
                .iter()
                .find(|body| body.material[0] == 1.)
                .unwrap();
            (world.center[2], world.material[3])
        };
        let (base, _) = frame(&mut camera, false);
        for _ in 0..6 {
            frame(&mut camera, true);
        }
        let mid = frame(&mut camera, true).0;
        for _ in 0..20 {
            frame(&mut camera, true);
        }
        let peak = frame(&mut camera, true).0;
        assert_eq!(camera.map_hover, Some(target));
        assert!(base < mid && mid < peak);
        for _ in 0..24 {
            frame(&mut camera, false);
        }
        assert_eq!(camera.map_hover, None);
        assert!((frame(&mut camera, false).0 - base).abs() < 0.0001);
        camera.reduced = true;
        camera.list_hover = Some(target);
        let (still, glow) = frame(&mut camera, false);
        assert!((still - base).abs() < 0.0001 && glow > 1.);
    }
}
