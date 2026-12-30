use crate::{
    art::*,
    deck,
    platform::{self, Drive},
    scene::{Camera, Hit},
    widgets::*,
};
use egui::*;
use file_galaxy::{index::*, sample, scan::Worker};
use std::{
    path::PathBuf,
    sync::{Arc, atomic::Ordering},
    time::{Duration, Instant},
};
use windows::Win32::Foundation::HWND;
use winit::event_loop::EventLoopProxy;
pub struct App {
    pub space: crate::universe::Space,
    view: Arc<View>,
    worker: Option<Worker>,
    drives: Vec<Drive>,
    drive_page: usize,
    proxy: EventLoopProxy<()>,
    q: Query,
    sel: Id,
    history: Vec<(Query, Id, crate::scene::Pose)>,
    travel: Option<(Query, Id, bool, crate::scene::Pose)>,
    arrival: Option<(bool, Id)>,
    settings: bool,
    issues: bool,
    wide: bool,
    notice: Option<(String, Instant)>,
    scroll: Option<usize>,
    debounce: Option<Instant>,
    pub cam: Camera,
    pub fps: u32,
    pub software: bool,
    pub frame_ms: f32,

    first: bool,
    intro: bool,
    tour: bool,
    owner: HWND,
    confirm: Option<PathBuf>,
}
impl App {
    pub fn new(_ctx: &Context, proxy: EventLoopProxy<()>, owner: HWND, software: bool) -> Self {
        let has = |flag: &str| std::env::args_os().any(|a| a == flag);
        let eco = has("--eco") || software;
        let mode = if eco {
            0
        } else if has("--ultra") {
            2
        } else {
            1
        };
        let mut app = Self {
            space: Default::default(),
            view: Arc::new(sample::galaxy().view(&Query::default())),
            worker: None,
            drives: platform::drives(),
            drive_page: 0,
            proxy,
            q: Query::default(),
            sel: 1,
            history: vec![],
            travel: None,
            arrival: None,
            settings: false,
            issues: false,
            wide: false,
            notice: None,
            scroll: None,
            debounce: None,
            cam: Camera::new(mode, software || has("--reduced-motion")),
            fps: if eco {
                30
            } else if has("--165") {
                165
            } else {
                60
            },
            software,
            frame_ms: 0.,

            first: true,
            intro: !has("--no-intro"),
            tour: has("--tour"),
            owner,
            confirm: None,
        };
        if let Some(path) = std::env::args_os()
            .skip(1)
            .find(|a| !a.to_string_lossy().starts_with("--"))
        {
            app.start(Some(path.into()));
        } else if !has("--demo") && !has("--profile") {
            app.home();
        }
        app
    }
    fn sample(&self) -> bool {
        self.worker.is_none()
    }
    fn home(&mut self) {
        if let Some(path) = std::env::var_os("USERPROFILE")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
        {
            self.set_root(Some(path), true);
        } else {
            self.notify("Не удалось найти домашнюю папку. Выберите папку для сканирования.");
        }
    }
    fn start(&mut self, path: Option<PathBuf>) {
        self.set_root(path, false)
    }
    fn set_root(&mut self, path: Option<PathBuf>, browse: bool) {
        self.history.clear();
        self.cam.restore = None;
        self.cam.list_hover = None;
        self.cam.map_hover = None;
        self.q = Query::default();
        self.cam.interrupt();
        self.sel = 0;
        self.travel = None;
        self.arrival = None;
        self.debounce = None;
        self.scroll = Some(0);
        self.worker = path.map(|root| {
            let mut index = Index::new(&root);
            index.stats.browse = browse;
            self.view = Arc::new(index.view(&self.q));
            let proxy = self.proxy.clone();
            let wake = move || {
                let _ = proxy.send_event(());
            };
            if browse {
                Worker::browse(root, wake)
            } else {
                Worker::start(Some(root), wake)
            }
        });
        if self.sample() {
            self.sel = 1;
            self.view = Arc::new(sample::galaxy().view(&self.q));
        }
        self.cam.arrive(false, None, &self.view);
    }
    fn notify(&mut self, s: &str) {
        self.notice = Some((s.into(), Instant::now()));
    }
    fn update(&mut self, v: View) {
        if v.query != self.q {
            return;
        }
        if let Some((back, child)) = self.arrival.take() {
            self.cam.arrive(back, Some(child), &v);

            self.scroll = Some(v.rows.iter().position(|r| r.id == self.sel).unwrap_or(0));
        }
        if self.sel != v.here.id && !v.rows.iter().any(|r| r.id == self.sel) {
            self.sel = v.here.id;
        }
        self.view = Arc::new(v);
    }
    fn request(&mut self) {
        self.debounce = None;
        if let Some(worker) = &self.worker {
            let _ = worker.tx.send(self.q.clone());
        } else {
            self.update(sample::galaxy().view(&self.q))
        }
    }
    fn reorder(&mut self) {
        self.q.page = 0;
        self.q.locate = None;
        self.scroll = Some(0);
        self.request()
    }
    fn travel(&mut self, q: Query, id: Id, back: bool, focus: Id) {
        if self.travel.is_some() || self.arrival.is_some() {
            return;
        }
        self.travel = Some((q, id, back, self.cam.pose));
        self.cam.depart(focus, back);
    }
    fn up(&mut self, to: Option<Id>) {
        if self.travel.is_some() || self.arrival.is_some() {
            return;
        }
        if self.view.here.id == 0 && to.is_none() {
            self.clear();
            return;
        }
        let dest = to.unwrap_or(self.view.here.item.parent);
        let child = self
            .view
            .trail
            .iter()
            .skip_while(|r| r.0 != dest)
            .nth(1)
            .map(|r| r.0)
            .unwrap_or(dest);
        self.cam.restore = None;
        self.travel(
            Query {
                here: dest,
                locate: Some(child),
                ..Default::default()
            },
            child,
            true,
            child,
        );
    }
    fn back(&mut self) {
        if self.travel.is_some() || self.arrival.is_some() {
            return;
        }
        if let Some((q, id, pose)) = self.history.last().cloned() {
            self.cam.restore = Some(pose);
            self.travel(q, id, true, id)
        } else {
            self.up(None)
        }
    }
    fn clear(&mut self) {
        self.cam.reset();
        self.q.text.clear();
        self.q.global = false;
        self.q.filter = 0;
        self.reorder()
    }
    fn select(&mut self, v: &View, id: Id) {
        self.sel = id;
        self.scroll = v.rows.iter().position(|row| row.id == id);
    }
    fn enter(&mut self, row: &Row) {
        if self.travel.is_some() || self.arrival.is_some() {
            return;
        }
        if row.item.dir {
            if row.id == self.view.here.id {
                self.cam.reset();
                return;
            }
            self.travel(
                Query {
                    here: row.id,
                    ..Default::default()
                },
                row.id,
                false,
                row.id,
            )
        } else if self.sample() {
            self.notify("Демофайлов на диске нет")
        } else {
            self.confirm = Some(row.path.clone())
        }
    }
    fn header(&mut self, ui: &mut Ui, w: f32) {
        let p = ui.painter();
        deck::header(p, w, self.cam.seconds);
        let sw = (w * 0.36).min(510.);
        let r = rect(w / 2. - sw / 2., 14., sw, 36.);
        p.rect_filled(r, 9, Color32::from_rgb(8, 10, 26));
        p.rect_stroke(r, 9, Stroke::new(1_f32, LINE), StrokeKind::Inside);
        icon(p, r.left_center() + vec2(19., 0.), "search", DIM, 0.94);
        if self.q.text.is_empty() && w >= 1080. {
            let key = rect(r.right() - 66., r.top() + 7., 56., 22.);
            p.rect_filled(key, 6, Color32::from_rgb(30, 36, 67));
            bold(
                p,
                key.center(),
                Align2::CENTER_CENTER,
                "Ctrl + F",
                11.5,
                DIM,
            );
        }
        let resp = ui.put(
            r.shrink2(vec2(35., 7.)),
            TextEdit::singleline(&mut self.q.text)
                .hint_text(if self.view.stats.browse {
                    "Поиск в открытых папках"
                } else {
                    "Поиск по файлам и папкам"
                })
                .frame(false)
                .font(FontId::proportional(14.)),
        );
        let heat = ease(
            ui,
            resp.id.with("focus-frame"),
            resp.has_focus() || ui.rect_contains_pointer(r),
            0.21,
        );
        if heat > 0.001 {
            let p = ui.painter();
            p.rect_stroke(
                r,
                9,
                Stroke::new(1.25_f32, ACCENT.gamma_multiply(heat * 0.8)),
                StrokeKind::Inside,
            );
            p.rect_stroke(
                r.expand(2.),
                11,
                Stroke::new(2_f32, ACCENT.gamma_multiply(heat * 0.09)),
                StrokeKind::Outside,
            );
            icon(
                p,
                r.left_center() + vec2(19., 0.),
                "search",
                ACCENT.gamma_multiply(heat),
                0.94,
            );
        }
        if ui.input(|i| {
            i.events.iter().any(
                |e| matches!(e,Event::Key{key:Key::F,pressed:true,modifiers,..} if modifiers.ctrl),
            )
        }) {
            resp.request_focus()
        }
        if resp.changed() {
            self.cam.reset();
            self.q.page = 0;
            self.q.locate = None;
            self.scroll = Some(0);
            self.debounce = Some(Instant::now())
        }
        if !self.q.text.is_empty()
            && button(ui, rect(r.right() - 34., 18., 28., 28.), "close", "", 0).clicked()
        {
            self.clear()
        }
        if button(ui, rect(w - 204., 14., 36., 36.), "settings", "", 2)
            .on_hover_text("Настройки графики")
            .clicked()
        {
            self.settings = !self.settings
        }
        if button(ui, rect(w - 156., 14., 136., 36.), "scan", "Сканировать", 1).clicked()
        {
            match platform::pick(self.owner) {
                Ok(path) => self.start(Some(path)),
                Err(e) if e.code().0 as u32 != 0x800704c7 => self.notify(&e.to_string()),
                _ => {}
            }
        }
    }
    fn left(&mut self, ui: &Ui, v: &View, r: Rect) {
        let p = ui.painter();
        deck::panel(p, r, self.cam.seconds, true);
        line(p, r.right_top(), r.right_bottom());
        let w = r.width();
        deck::section(p, 18., 87., "route", "Диски");
        if button(
            ui,
            rect(11., 106., w - 65., 36.),
            "folder",
            "Мои файлы",
            if v.stats.browse { 3 } else { 2 },
        )
        .on_hover_text("Открыть домашнюю папку Windows и обновить список")
        .clicked()
        {
            self.home();
        }
        if button(
            ui,
            rect(w - 47., 106., 36., 36.),
            "rocket",
            "",
            if self.sample() { 3 } else { 2 },
        )
        .on_hover_text("Демогалактика")
        .clicked()
        {
            self.start(None);
        }
        let mut y = 162.;
        let mut chosen = None;
        let slots = (((r.height() - 295.) / 76.) as usize).max(1);
        if self.drives.len() > slots {
            if button(ui, rect(w - 78., 73., 28., 28.), "back", "", 0)
                .on_hover_text("Предыдущие диски")
                .clicked()
            {
                self.drive_page = self.drive_page.saturating_sub(1)
            }
            if button(ui, rect(w - 46., 73., 28., 28.), "next", "", 0)
                .on_hover_text("Следующие диски")
                .clicked()
            {
                self.drive_page += 1
            }
            self.drive_page = self.drive_page.min((self.drives.len() - 1) / slots);
        } else {
            self.drive_page = 0
        }
        for drive in self.drives.iter().skip(slots * self.drive_page).take(slots) {
            let row = rect(10., y - 9., w - 20., 68.);
            let resp = hit(ui, row).on_hover_text(format!("Сканировать {}", drive.path.display()));
            if resp.clicked() {
                chosen = Some(drive.path.clone())
            }
            let glow = ease(ui, resp.id.with("drive"), resp.hovered(), 0.22);
            let shift = if self.cam.reduced { 0. } else { glow };
            let active = v.here.path.starts_with(&drive.path);
            deck::plate(
                p,
                row,
                9.,
                Color32::from_rgb(27, 37, 71),
                Color32::from_rgb(17, 22, 47),
                Color32::from_rgb(51, 62, 104),
            );
            if active || glow > 0.001 {
                p.rect_filled(
                    row,
                    10,
                    Color32::from_rgb(22, 39, 55).gamma_multiply(if active { 1. } else { glow }),
                );
                p.rect_stroke(
                    row,
                    10,
                    Stroke::new(1_f32, ACCENT.gamma_multiply(glow * 0.52)),
                    StrokeKind::Inside,
                );
            }
            icon(
                p,
                pos2(29., y + 5. - shift * 2.),
                "drive",
                ACCENT,
                0.95 + shift * 0.11,
            );
            text(
                p,
                pos2(48., y + 5.),
                Align2::LEFT_CENTER,
                format!(
                    "Локальный диск ({})",
                    drive.path.display().to_string().trim_end_matches('\\')
                ),
                13.,
                INK,
            );
            bar(
                p,
                rect(21., y + 23., w - 42., 5.),
                drive.used as f32 / drive.capacity.max(1) as f32,
                ACCENT,
            );
            text(
                p,
                pos2(21., y + 41.),
                Align2::LEFT_CENTER,
                if drive.capacity == 0 {
                    "Недоступен".into()
                } else {
                    format!("{} / {}", bytes(drive.used), bytes(drive.capacity))
                },
                12.,
                DIM,
            );
            y += 76.;
        }
        if let Some(path) = chosen {
            self.start(Some(path))
        }
        line(p, pos2(18., y), pos2(w - 18., y));
        y += 24.;
        let browse = v.stats.browse;
        let sizes = if browse { v.categories } else { v.stats.sizes };
        let total = if browse { v.total as u64 } else { v.root_size };
        deck::section(
            p,
            18.,
            y,
            "pie",
            if browse {
                "Типы объектов"
            } else {
                "Объём данных"
            },
        );
        let available = r.bottom() - y - 48.;
        let radius = ((available - 230.) / 2.).clamp(0., 74.).min(w * 0.36);
        let graph = if radius > 48. {
            let at = pos2(w / 2., y + radius + 37.);
            y += radius * 2. + 72.;
            Some(at)
        } else {
            y += 30.;
            bold(
                p,
                pos2(20., y),
                Align2::LEFT_CENTER,
                if browse {
                    format!("{} шт.", total)
                } else {
                    bytes(total)
                },
                20.,
                ACCENT,
            );
            y += 30.;
            None
        };
        let pointer = ui
            .input(|i| i.pointer.hover_pos())
            .filter(|pt| ui.ctx().layer_id_at(*pt) == Some(ui.layer_id()));
        let mut category =
            graph.and_then(|at| pointer.and_then(|pt| segment(pt, at, radius, &sizes)));

        let mut order = [0, 1, 2, 3, 4, 5, 6, 7];
        order.sort_by_key(|k| std::cmp::Reverse(sizes[*k]));
        let labels = [
            "Видео",
            "Фото",
            "Музыка",
            "Документы",
            "Архивы",
            "Код",
            "Программы",
            "Прочее",
        ];
        let dy = ((r.bottom() - 67. - y) / 7.).clamp(16., 33.);
        for k in order {
            if sizes[k] == 0 || y > r.bottom() - 48. {
                continue;
            }
            let hit_box = rect(12., y - dy * 0.5, w - 24., dy);
            if pointer.is_some_and(|pt| hit_box.contains(pt)) {
                category = Some(k)
            }
            let hot = ease(ui, egui::Id::new(("category", k)), category == Some(k), 0.2);
            let shift = if self.cam.reduced { 0. } else { hot };
            if hot > 0.001 {
                p.rect_filled(hit_box.shrink(1.), 7, color(k).gamma_multiply(0.105 * hot));
                p.circle_filled(pos2(24., y), 8., color(k).gamma_multiply(hot * 0.22));
            }
            icon(
                p,
                pos2(27., y),
                deck::TYPES[k],
                color(k),
                0.86 + shift * 0.14,
            );
            if w > 219. && dy > 24. {
                let fraction = sizes[k] as f32 / total.max(1) as f32;
                bar(p, rect(124., y - 1.6, w - 206., 3.2), fraction, color(k));
            }
            text(
                p,
                pos2(44. + shift * 3., y),
                Align2::LEFT_CENTER,
                labels[k],
                13.,
                INK.lerp_to_gamma(color(k), hot),
            );
            text(
                p,
                pos2(w - 19., y),
                Align2::RIGHT_CENTER,
                if browse {
                    format!("{}", sizes[k])
                } else {
                    bytes(sizes[k])
                },
                13.,
                DIM.lerp_to_gamma(INK, hot),
            );
            y += dy;
        }
        self.cam.category_hover = category;
        if let Some(at) = graph {
            let phase = if self.cam.live && !self.cam.reduced {
                (self.cam.seconds * 1.35).clamp(0.05, 1.)
            } else {
                1.
            };
            deck::dial(
                p,
                at,
                radius,
                category.map(color).unwrap_or(deck::VIOLET),
                self.cam.seconds,
            );
            donut(ui, at, radius, &sizes, total, phase, category);
            let (amount, caption, clr) = if let Some(k) = category {
                (
                    format!("{:.1}%", 100. * sizes[k] as f32 / total.max(1) as f32),
                    labels[k],
                    color(k),
                )
            } else {
                if browse {
                    (format!("{total}"), "объектов", INK)
                } else {
                    (bytes(total), "всего", INK)
                }
            };
            bold(
                p,
                at - vec2(0., 8.),
                Align2::CENTER_CENTER,
                amount,
                if radius > 64. { 20. } else { 15. },
                clr,
            );
            text(
                p,
                at + vec2(0., 13.),
                Align2::CENTER_CENTER,
                caption,
                12.5,
                DIM,
            );
        }
        icon(p, pos2(27., r.bottom() - 19.), "shield", color(3), 0.9);
        text(
            p,
            pos2(44., r.bottom() - 19.),
            Align2::LEFT_CENTER,
            "Только чтение",
            13.,
            DIM,
        );
    }
    fn inspector(&mut self, ui: &Ui, v: &View, row: &Row, r: Rect) {
        let p = ui.painter();
        let x = r.left() + 16.;
        let w = r.width() - 32.;
        let y = r.top();
        let root = row.id == v.here.id;
        let h = (r.height() - 144.).clamp(72., 136.);
        let preview = rect(r.left(), y, r.width(), h);
        let hover = ease(
            ui,
            egui::Id::new("preview"),
            ui.rect_contains_pointer(preview),
            0.38,
        );
        let turn = if self.cam.reduced { 0. } else { hover };
        let frame = &mut self.space.preview;
        frame.preview = true;
        frame.configure(
            preview,
            h * 0.68,
            self.cam.seconds,
            self.cam.mode,
            [
                self.cam.seconds * 0.035 + turn * 0.54,
                0.42 + turn * 0.17,
                1. + turn * 0.11,
                1.,
            ],
            pos2(x + w * 0.76, preview.center().y),
        );
        let galaxy = root && row.id == 0;
        frame.data.counts = if galaxy {
            [120., 2000., 1., 0.]
        } else {
            [150., 0., 1., 0.]
        };
        if !galaxy {
            frame.push(crate::universe::Body::world(
                [0., 0., 0., 0.51],
                row.id,
                row.item.kind,
                row.item.dir,
                true,
            ));
        }
        let tint = if root && row.id == 0 {
            deck::VIOLET
        } else {
            color(row.item.kind)
        };
        let ip = &p.with_clip_rect(preview);
        let globe = pos2(x + w * 0.76, preview.center().y);
        let track = h * 0.43;
        ip.circle_stroke(globe, track, (1., tint.gamma_multiply(0.37)));
        for i in 0..36 {
            let v = Vec2::angled(std::f32::consts::TAU * i as f32 / 36. + self.cam.seconds * 0.11);
            ip.line_segment(
                [
                    globe + v * (track + 1.),
                    globe + v * (track + if i % 3 == 0 { 5. } else { 2.8 }),
                ],
                (1., tint.gamma_multiply(0.61)),
            );
        }
        let name = if v.stats.browse
            && row.id == 0
            && std::env::var_os("USERPROFILE").is_some_and(|s| std::path::Path::new(&s) == row.path)
        {
            "Мои файлы".into()
        } else if self.sample() && row.id == 0 {
            "Демогалактика".into()
        } else {
            short(&row.name(), (w / 17.) as usize)
        };
        icon(
            p,
            pos2(x + 8., y + h * 0.27),
            if root {
                "compass"
            } else {
                deck::TYPES[row.item.kind]
            },
            tint,
            0.98,
        );
        let a = bold(
            &p.with_clip_rect(rect(x, y, w * 0.52, h)),
            pos2(x + 24., y + h * 0.27),
            Align2::LEFT_CENTER,
            name,
            18.,
            INK,
        );
        hit(ui, a).on_hover_text(row.path.display().to_string());
        text(
            p,
            pos2(x, y + h * 0.55),
            Align2::LEFT_CENTER,
            if root {
                "Текущая папка"
            } else if row.item.dir {
                "Папка"
            } else {
                "Файл"
            },
            13.,
            DIM,
        );
        bold(
            p,
            pos2(x, y + h * 0.80),
            Align2::LEFT_CENTER,
            if v.stats.browse && row.item.dir {
                if root {
                    format!("{} объектов", row.item.count)
                } else {
                    "Без замера".to_owned()
                }
            } else {
                bytes(row.item.bytes)
            },
            16.,
            color(row.item.kind),
        );
        gradient(
            p,
            rect(r.left(), y + h, r.width(), r.height() - h),
            PANEL.lerp_to_gamma(tint, 0.095),
            PANEL,
        );
        p.line_segment(
            [preview.left_bottom(), preview.right_bottom()],
            (1., tint.gamma_multiply(0.58)),
        );
        line(p, r.left_top(), r.right_top());
        line(p, r.left_top(), r.left_bottom());
        let cy = y + h + 21.;
        if v.stats.browse && row.item.dir {
            text(
                p,
                pos2(x, cy),
                Align2::LEFT_CENTER,
                "Размер с подпапками",
                13.,
                DIM,
            );
            if button(
                ui,
                rect(x + w - 113., cy - 13., 113., 28.),
                "scan",
                "Измерить",
                3,
            )
            .on_hover_text("Сканировать эту папку и все вложенные папки")
            .clicked()
            {
                self.start(Some(row.path.clone()));
                ui.ctx().request_repaint();
                return;
            }
            text(
                p,
                pos2(x, cy + 32.),
                Align2::LEFT_CENTER,
                short(&row.path.display().to_string(), (w / 7.) as usize),
                12.,
                DIM,
            );
        } else {
            let fraction = row.item.bytes as f32 / v.root_size.max(1) as f32;
            let desc = if row.item.dir {
                format!("Объектов   {}", row.item.count)
            } else {
                platform::timestamp(row.item.modified)
            };
            text(p, pos2(x, cy), Align2::LEFT_CENTER, desc, 13., DIM);
            text(
                p,
                pos2(x + w, cy),
                Align2::RIGHT_CENTER,
                format!("{:.1}% объёма", fraction * 100.),
                13.,
                INK,
            );
            bar(p, rect(x, cy + 14., w, 4.), fraction, color(row.item.kind));
            let meta = if self.sample() {
                format!("{} байт", row.item.bytes)
            } else {
                format!(
                    "{} Б    ·    {}",
                    row.item.bytes,
                    platform::timestamp(row.item.modified)
                )
            };
            text(p, pos2(x, cy + 36.), Align2::LEFT_CENTER, meta, 12., DIM);
        }
        let b = cy + 55.;
        let action_w = if self.sample() { w - 50. } else { w - 135. };
        if button(
            ui,
            rect(x, b, action_w, 38.),
            if row.item.dir { "rocket" } else { "file" },
            if root {
                "К обзору"
            } else {
                "Открыть"
            },
            1,
        )
        .clicked()
        {
            self.enter(row)
        }
        let locate = !root && (v.query.global || !v.query.text.is_empty());
        if button(ui, rect(x + action_w + 7., b, 38., 38.), "focus", "", 2)
            .on_hover_text(if locate {
                "Перейти к расположению"
            } else {
                "В фокус"
            })
            .clicked()
        {
            if locate {
                self.travel(
                    Query {
                        here: row.item.parent,
                        locate: Some(row.id),
                        ..Default::default()
                    },
                    row.id,
                    false,
                    row.id,
                )
            } else {
                self.cam.focus(row.id)
            }
        }
        if !self.sample() {
            if button(ui, rect(x + w - 83., b, 38., 38.), "folder", "", 2)
                .on_hover_text("Показать в Проводнике")
                .clicked()
            {
                let dir = if row.item.dir {
                    row.path.as_path()
                } else {
                    row.path.parent().unwrap_or(&row.path)
                };
                if !platform::open(dir) {
                    self.notify("Не удалось открыть папку")
                }
            }
            if button(ui, rect(x + w - 38., b, 38., 38.), "copy", "", 2)
                .on_hover_text("Копировать путь")
                .clicked()
            {
                ui.ctx().copy_text(row.path.display().to_string());
                self.notify("Путь скопирован")
            }
        }
    }

    fn map(&mut self, ui: &mut Ui, v: &View, r: Rect) {
        let p = ui.painter().clone();
        let x = r.left();
        let y = r.top();
        gradient(
            &p,
            rect(x, y, r.width(), 44.),
            Color32::from_rgb(18, 21, 46),
            Color32::from_rgb(9, 12, 30),
        );
        let mut xx = x + 10.;
        if button(ui, rect(xx, y + 7., 30., 30.), "back", "", 0)
            .on_hover_text("Назад  ·  Backspace")
            .clicked()
        {
            self.back()
        }
        xx += 32.;
        if button(ui, rect(xx, y + 7., 30., 30.), "up", "", 0)
            .on_hover_text("На уровень выше")
            .clicked()
        {
            self.up(None)
        }
        xx += 42.;
        if !self.sample()
            && v.stats.finished
            && button(
                ui,
                rect(r.right() - 122., y + 7., 74., 30.),
                "",
                "Обновить",
                0,
            )
            .on_hover_text(if v.stats.browse {
                "Обновить и открыть как корень обзора"
            } else {
                "Сканировать заново с корневой папки"
            })
            .clicked()
        {
            if v.stats.browse {
                self.set_root(Some(v.here.path.clone()), true);
                ui.ctx().request_repaint();
                return;
            }
            let mut path = v.here.path.clone();
            for _ in 1..v.trail.len() {
                path.pop();
            }
            self.start(Some(path));
            ui.ctx().request_repaint();
            return;
        }
        let mut crumbs = vec![];
        let mut remaining = r.width() - if self.sample() { 162. } else { 221. };
        for (id, s) in v.trail.iter().rev() {
            let name = if v.stats.browse
                && *id == 0
                && v.here.path.ancestors().nth(v.trail.len() - 1)
                    == std::env::var_os("USERPROFILE")
                        .map(PathBuf::from)
                        .as_deref()
            {
                "Мои файлы".into()
            } else if self.sample() && *id == 0 {
                "Демогалактика".to_owned()
            } else {
                short(s, 24)
            };
            let width = p
                .layout_no_wrap(name.clone(), FontId::proportional(13.), INK)
                .size()
                .x
                + 18.;
            if width > remaining {
                break;
            }
            remaining -= width + 16.;
            crumbs.push((*id, name, width));
        }
        for (id, name, width) in crumbs.into_iter().rev() {
            if button(
                ui,
                rect(xx, y + 7., width, 30.),
                "",
                &name,
                if id == v.here.id { 3 } else { 0 },
            )
            .clicked()
            {
                if id != v.here.id {
                    self.up(Some(id))
                } else {
                    self.clear()
                }
            }
            xx += width;
            if id != v.here.id {
                icon(&p, pos2(xx + 8., y + 22.), "next", DIM, 0.68);
                xx += 16.
            }
        }
        let help = rect(r.right() - 45., y + 6., 32., 32.);
        if button(ui,help,"compass","",0).on_hover_text("Левая кнопка — вращение, правая — сдвиг, колесо — масштаб. Двойной щелчок открывает папку.").clicked(){self.cam.reset()}
        p.rect_filled(rect(x, y, r.width(), 1.), 0, LINE);
        let scene = crate::voyage::aperture(
            ui.max_rect(),
            Rect::from_min_max(pos2(x, y + 44.), r.max),
            self.cam.flight_time(),
        );
        if let Some(hit) = self.cam.show(ui, scene, &mut self.space.map, v, self.sel) {
            match hit {
                Hit::Select(id) => self.select(v, id),
                Hit::Enter(id) => {
                    if let Some(row) = v.rows.iter().find(|r| r.id == id) {
                        self.enter(row)
                    } else {
                        self.cam.reset()
                    }
                }
                Hit::Cluster => {
                    self.scroll = Some([14, 34, 72][self.cam.mode]);
                    if self.wide {
                        self.wide = false
                    }
                }
            }
        }

        deck::hud(&p, scene, self.cam.bearings());
        let cy = r.bottom() - 36.;
        let panel = rect(r.center().x - 137., cy - 20., 274., 40.);
        aura(&p, panel, deck::VIOLET, 0.62);
        deck::plate(
            &p,
            panel,
            13.,
            Color32::from_rgb(37, 34, 73),
            Color32::from_rgb(15, 26, 54),
            Color32::from_rgb(83, 91, 144),
        );
        let on = self.cam.live && !self.cam.reduced;
        if button(
            ui,
            rect(panel.left() + 4., cy - 16., 108., 32.),
            if on { "pause" } else { "play" },
            if on {
                "Пауза"
            } else {
                "Запустить"
            },
            3,
        )
        .on_hover_text("Движение звёзд и планет")
        .clicked()
        {
            self.cam.live = !on;
            self.cam.reduced = false;
            self.cam.continuous = !on;
        }
        for (i, (name, tip, k)) in [
            ("minus", "Отдалить", 0.81),
            ("plus", "Приблизить", 1.24),
            ("focus", "Сбросить камеру", 0.),
            ("expand", "Во весь экран · F11", -1.),
        ]
        .into_iter()
        .enumerate()
        {
            if button(
                ui,
                rect(panel.left() + 116. + i as f32 * 39., cy - 16., 34., 32.),
                name,
                "",
                0,
            )
            .on_hover_text(tip)
            .clicked()
            {
                if k < 0. {
                    self.wide = !self.wide
                } else if k == 0. {
                    self.cam.reset()
                } else {
                    self.cam.zoom(k)
                }
            }
        }
        line(&p, scene.left_top(), scene.right_top());
    }
    fn list(&mut self, ui: &mut Ui, v: &View, r: Rect) {
        let p = ui.painter().clone();
        deck::panel(&p, r, self.cam.seconds, false);
        line(&p, r.left_top(), r.right_top());
        let x = r.left();
        let y = r.top();
        let right = r.right();
        let search = !v.query.text.is_empty() || v.query.global;
        let title = if !v.query.text.is_empty() {
            "Результаты"
        } else if search {
            "Крупнейшие"
        } else {
            "Содержимое"
        };
        line(&p, r.left_top(), r.left_bottom());
        deck::section(
            &p,
            x + 16.,
            y + 24.,
            if search { "search" } else { "layers" },
            title,
        );
        let count = format!("{}", v.total);
        let tag = rect(
            x + 152.,
            y + 14.,
            (count.len() as f32 * 7. + 14.).max(26.),
            20.,
        );
        if v.total <= PAGE || tag.right() + 128. < right {
            p.rect_filled(tag, 7, Color32::from_rgb(48, 46, 91));
            bold(
                &p,
                tag.center(),
                Align2::CENTER_CENTER,
                count,
                12.,
                deck::VIOLET,
            );
        }
        let mut end = right - 12.;
        if v.total > PAGE {
            end -= 30.;
            if button(ui, rect(end, y + 8., 28., 28.), "next", "", 2).clicked()
                && v.start + PAGE < v.total
            {
                self.q.locate = None;
                self.q.page = v.start / PAGE + 1;
                self.scroll = Some(0);
                self.request()
            }
            end -= 54.;
            text(
                &p,
                pos2(end + 27., y + 22.),
                Align2::CENTER_CENTER,
                format!("{}", v.start / PAGE + 1),
                12.,
                DIM,
            );
            end -= 30.;
            if button(ui, rect(end, y + 8., 28., 28.), "back", "", 2).clicked() && v.start > 0 {
                self.q.locate = None;
                self.q.page = v.start / PAGE - 1;
                self.scroll = Some(0);
                self.request()
            }
        }
        if button(
            ui,
            rect(x + 13., y + 47., 121., 29.),
            if search { "close" } else { "rank" },
            if search {
                "Сбросить"
            } else {
                "Крупнейшие"
            },
            if search { 3 } else { 2 },
        )
        .on_hover_text(if v.stats.browse {
            "Крупнейшие файлы в открытых папках"
        } else {
            "По всему индексу"
        })
        .clicked()
        {
            if search {
                self.clear()
            } else {
                self.q.global = true;
                if v.stats.browse {
                    self.q.filter = 0;
                }
                self.q.sort = 0;
                self.q.reverse = true;
                self.reorder()
            }
        }
        if button(
            ui,
            rect(x + 140., y + 47., 84., 29.),
            "filter",
            ["Все", "Папки", "Файлы"][self.q.filter],
            2,
        )
        .clicked()
        {
            self.q.filter = (self.q.filter + 1) % 3;
            if v.stats.browse && self.q.filter == 1 {
                self.q.global = false;
            }
            self.reorder()
        }
        if button(
            ui,
            rect(right - 54., y + 47., 40., 29.),
            "clock",
            "",
            if self.q.sort == 2 { 3 } else { 2 },
        )
        .on_hover_text("Сортировка по дате")
        .clicked()
        {
            self.q.reverse = self.q.sort != 2 || !self.q.reverse;
            self.q.sort = 2;
            self.reorder();
        }
        let name_x = x + 17.;
        let size_x = right - 17.;
        for (sort, at, align, name) in [
            (1, name_x, Align2::LEFT_CENTER, "Имя"),
            (0, size_x, Align2::RIGHT_CENTER, "Размер"),
        ] {
            let label = if self.q.sort == sort {
                format!("{}  {}", name, if self.q.reverse { "↓" } else { "↑" })
            } else {
                name.into()
            };
            let a = text(&p, pos2(at, y + 97.), align, label, 12., DIM);
            if hit(ui, a.expand2(vec2(5., 6.))).clicked() {
                self.q.reverse = if self.q.sort == sort {
                    !self.q.reverse
                } else {
                    sort != 1
                };
                self.q.sort = sort;
                self.reorder()
            }
        }
        line(&p, pos2(x + 13., y + 112.), pos2(right - 13., y + 112.));
        let list = Rect::from_min_max(pos2(x, y + 113.), r.max);
        if v.rows.is_empty() {
            self.cam.list_hover = None;
            text(
                &p,
                list.center(),
                Align2::CENTER_CENTER,
                if !v.stats.finished {
                    "Читаю метаданные…"
                } else if search || self.q.filter > 0 {
                    "Совпадений нет"
                } else {
                    "Здесь пока пусто"
                },
                14.,
                DIM,
            );
            return;
        }
        let mut sub = ui.new_child(UiBuilder::new().max_rect(list));
        sub.set_clip_rect(list);
        sub.spacing_mut().item_spacing = Vec2::ZERO;
        let mut area = ScrollArea::vertical()
            .id_salt("table")
            .auto_shrink([false, false]);
        if let Some(n) = self.scroll.take() {
            area = area.vertical_scroll_offset((n as f32 - 1.).max(0.) * 43.)
        }
        let mut over = None;
        area.show_rows(&mut sub, 43., v.rows.len(), |ui, range| {
            let first = range.start;
            for i in range {
                let row = &v.rows[i];
                let (area, resp) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 43.), Sense::click());
                let mut paint = ui.painter().clone();
                let reveal = self.cam.reveal(i - first);
                paint.set_opacity(0.12 + 0.88 * reveal);
                let p = &paint;
                let area = area.translate(vec2(16. * (1. - reveal), 0.));
                let cy = area.center().y;
                let name_x = name_x + 16. * (1. - reveal);
                let size_x = size_x + 12. * (1. - reveal);
                let mark = self.sel == row.id;
                if resp.hovered() {
                    over = Some(row.id)
                }
                let linked = resp.hovered() || self.cam.map_hover == Some(row.id);
                let related = self.cam.category_hover == Some(row.item.kind);
                let anim = ease(ui, resp.id.with("select"), mark || linked || related, 0.17);
                let hot = ease(ui, resp.id.with("hover"), linked, 0.20);
                let shift = if self.cam.reduced { 0. } else { hot };
                let clr = color(row.item.kind);
                if anim > 0.001 {
                    let a = area.shrink2(vec2(9., 2.));
                    p.rect_filled(
                        a,
                        8,
                        if mark {
                            clr.gamma_multiply(0.21)
                        } else {
                            clr.gamma_multiply(0.105)
                        }
                        .gamma_multiply(anim),
                    );
                    if mark {
                        p.rect_stroke(
                            a,
                            8,
                            (1., clr.gamma_multiply(0.40 * anim)),
                            StrokeKind::Inside,
                        );
                        p.rect_filled(rect(a.left() + 1., cy - 11., 3., 22.), 2, clr);
                    }
                    if hot > 0.001 {
                        let height = hot * 20.;
                        p.rect_filled(
                            rect(a.left() + 1., cy - height / 2., 3., height),
                            2,
                            clr.gamma_multiply(hot),
                        );
                        p.circle_filled(
                            pos2(name_x + 11. + shift * 3., cy),
                            14.,
                            clr.gamma_multiply(0.12 * hot),
                        );
                    }
                }
                deck::badge(
                    p,
                    pos2(name_x + 15. + shift * 2., cy),
                    row.item.kind,
                    row.item.dir,
                    shift,
                );
                let name = short(&row.name(), ((r.width() - 155.) / 7.6) as usize);
                text(
                    &p.with_clip_rect(Rect::from_min_max(
                        area.min,
                        pos2(size_x - 86., area.bottom()),
                    )),
                    pos2(name_x + 43. + shift * 4., cy),
                    Align2::LEFT_CENTER,
                    name,
                    14.,
                    if mark {
                        clr.lerp_to_gamma(INK, 0.55)
                    } else {
                        INK.lerp_to_gamma(clr, hot * 0.68)
                    },
                );
                text(
                    p,
                    pos2(size_x - 4., cy - 3.),
                    Align2::RIGHT_CENTER,
                    if v.stats.browse && row.item.dir {
                        "Папка".to_owned()
                    } else {
                        bytes(row.item.bytes)
                    },
                    13.,
                    INK,
                );
                if !(v.stats.browse && row.item.dir) {
                    bar(
                        p,
                        rect(size_x - 65., cy + 9., 61., 2. + shift),
                        row.item.bytes as f32 / v.here.item.bytes.max(1) as f32,
                        clr,
                    );
                }
                if resp.clicked() {
                    self.sel = row.id;
                    if search && !resp.double_clicked() {
                        self.cam.focus(row.id)
                    }
                }
                if resp.double_clicked() {
                    self.enter(row)
                }
                resp.on_hover_cursor(CursorIcon::PointingHand)
                    .on_hover_text(row.path.display().to_string());
            }
        });
        if self.cam.list_hover != over {
            self.cam.list_hover = over;
            ui.ctx().request_repaint();
        }
    }
    fn dialogs(&mut self, ctx: &Context, v: &View) {
        let mut settings = self.settings;
        egui::Window::new("Настройки графики")
            .open(&mut settings)
            .collapsible(false)
            .resizable(false)
            .default_width(292.)
            .anchor(Align2::RIGHT_TOP, vec2(-20., 65.))
            .show(ctx, |ui| {
                ui.add_space(6.);
                ui.horizontal(|ui| {
                    for (n, title) in ["Eco", "Normal", "Ultra"].iter().enumerate() {
                        if ui.selectable_value(&mut self.cam.mode, n, *title).changed() && n == 0 {
                            self.fps = 30
                        }
                    }
                });
                ui.separator();
                ui.label("Ограничение кадров");
                ui.horizontal(|ui| {
                    for n in [30, 60, 165] {
                        ui.selectable_value(&mut self.fps, n, format!("{n} FPS"));
                    }
                });
                ui.separator();
                if ui
                    .checkbox(&mut self.cam.reduced, "Уменьшить движение")
                    .changed()
                {
                    self.cam.interrupt();
                    self.cam.live = !self.cam.reduced;
                }
                ui.checkbox(&mut self.cam.continuous, "Без остановки при простое");
                ui.checkbox(&mut self.cam.labels, "Подписи объектов");
                ui.horizontal(|ui| {
                    if ui.button("Полёт  ·  F5").clicked() {
                        self.cam.launch(false);
                        self.settings = false;
                    }
                    if ui.button("Длинный полёт  ·  Shift+F5").clicked() {
                        self.cam.launch(true);
                        self.settings = false;
                    }
                });
                ui.separator();
                ui.label(format!(
                    "Direct3D 11  ·  {}  ·  {:.1} ms",
                    if self.software {
                        "WARP"
                    } else {
                        "Видеокарта"
                    },
                    self.frame_ms
                ));
                ui.label("Запуск без полёта   --no-intro");
            });
        self.settings = settings && self.cam.flight_time() >= 1.;
        egui::Window::new("Отчёт сканирования")
            .open(&mut self.issues)
            .default_width(490.)
            .show(ctx, |ui| {
                ui.label(format!(
                    "Ошибок  {}  ·  Пропущено ссылок  {}",
                    v.stats.errors, v.stats.skipped
                ));
                ui.label("В итогах учтены только доступные данные.");
                ScrollArea::vertical().max_height(330.).show(ui, |ui| {
                    for msg in &v.stats.samples {
                        ui.separator();
                        ui.label(msg);
                    }
                });
            });
        if let Some(path) = self.confirm.clone() {
            egui::Modal::new(egui::Id::new("open")).show(ctx, |ui| {
                ui.heading("Открыть в Windows?");
                ui.label(path.display().to_string());
                ui.label("Открывайте файлы только из надёжных источников.");
                ui.horizontal(|ui| {
                    if ui.button("Отмена").clicked() {
                        self.confirm = None;
                    }
                    if ui.button("Открыть").clicked() {
                        self.confirm = None;
                        if !platform::open(&path) {
                            self.notify("Не удалось открыть файл")
                        }
                    }
                });
            });
        }
    }
    pub fn draw(&mut self, ctx: &Context) {
        while let Some(v) = self.worker.as_ref().and_then(|w| w.rx.try_recv().ok()) {
            self.update(v)
        }
        if let Some(t) = self.debounce {
            if t.elapsed().as_millis() >= 115 {
                self.request()
            } else {
                ctx.request_repaint_after(Duration::from_millis(40))
            }
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) && self.travel.take().is_some() {
            self.cam.interrupt();
            self.cam.restore = None;
        }
        if self.travel.is_some() && !self.cam.playing() {
            let (q, id, back, pose) = self.travel.take().unwrap();
            // Commit history at the handoff so Escape leaves it untouched.
            if !back {
                self.history.push((self.view.query.clone(), id, pose));
            } else if self.cam.restore.is_some() {
                self.history.pop();
            } else {
                self.history.clear();
            }
            self.arrival = Some((back, id));
            self.sel = id;
            self.q = q;
            self.request()
        }
        if self.first {
            self.first = false;
            if self.intro {
                self.cam.launch(self.tour)
            }
        }
        let skipping = self.cam.flight_time() < 1. && ctx.input(|i| i.pointer.any_pressed());
        if ctx.input(|i| i.pointer.any_pressed() || i.key_pressed(Key::Escape))
            && self.travel.is_none()
            && self.cam.playing()
        {
            self.cam.interrupt()
        }
        if !ctx.wants_keyboard_input() && self.confirm.is_none() {
            if ctx.input(|i| i.key_pressed(Key::Backspace)) {
                self.back()
            }
            // A full key chord may arrive and be released within one capped frame.
            if let Some(long) = ctx.input(|i| {
                i.events.iter().find_map(|e| match e {
                    Event::Key {
                        key: Key::F5,
                        pressed: true,
                        repeat: false,
                        modifiers,
                        ..
                    } => Some(modifiers.shift),
                    _ => None,
                })
            }) && self.travel.is_none()
                && self.arrival.is_none()
            {
                self.cam.launch(long);
            }
            if ctx.input(|i| i.key_pressed(Key::F11)) {
                self.wide = !self.wide
            }
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.wide = false;
                self.settings = false;
            }
        }
        self.space.preview.rect = Rect::NOTHING;
        self.space.map.rect = Rect::NOTHING;
        let v = self.view.clone();
        CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
            ui.style_mut().animation_time = if self.cam.reduced { 0. } else { 0.16 };
            let screen = ui.max_rect();
            if skipping {
                ui.disable();
                ctx.request_repaint();
            }
            let w = screen.width();
            let h = screen.height();
            let bottom = h - 29.;
            let phase = self.cam.flight_time();
            if phase < 0.75 {
                self.cam.show(ui, screen, &mut self.space.map, &v, self.sel);
                if phase < 0.22 {
                    let opacity = 1. - crate::voyage::smooth(0.07, 0.22, phase);
                    text(
                        ui.painter(),
                        screen.right_bottom() - vec2(23., 23.),
                        Align2::RIGHT_BOTTOM,
                        "Esc   Пропустить",
                        13.,
                        INK.gamma_multiply(0.72 * opacity),
                    );
                }
                return;
            }
            if phase < 1. {
                ui.set_opacity(crate::voyage::reveal(phase));
            }
            if self.wide {
                self.cam.list_hover = None;
                self.cam.category_hover = None;
            }
            let left = if self.wide {
                0.
            } else {
                (w * 0.155).clamp(186., 244.)
            };
            let right = if self.wide {
                0.
            } else {
                (w * 0.229).clamp(284., 372.)
            };
            let table = if self.wide {
                0.
            } else {
                (h * 0.36).clamp(216., 304.)
            };
            self.header(ui, w);
            if !Arc::ptr_eq(&v, &self.view) {
                ctx.request_repaint();
                return;
            }
            if !self.wide {
                self.left(ui, &v, rect(0., 64., left, bottom - 64.));
                if !Arc::ptr_eq(&v, &self.view) {
                    ctx.request_repaint();
                    return;
                }
            }
            self.map(ui, &v, rect(left, 64., w - left - right, bottom - 64.));
            if !Arc::ptr_eq(&v, &self.view) {
                ctx.request_repaint();
                return;
            }
            if !self.wide {
                self.list(ui, &v, rect(w - right, 64., right, bottom - table - 64.));
                let row = v
                    .rows
                    .iter()
                    .find(|row| row.id == self.sel)
                    .unwrap_or(&v.here);
                self.inspector(ui, &v, row, rect(w - right, bottom - table, right, table));
            }
            let p = ui.painter();
            p.rect_filled(rect(0., bottom, w, 29.), 0, Color32::from_rgb(13, 16, 36));
            line(p, pos2(0., bottom), pos2(w, bottom));
            let s = &v.stats;
            let cy = bottom + 14.;
            let state = if s.browse && s.errors > 0 {
                "Ошибки чтения"
            } else if s.browse {
                "Мои файлы"
            } else if self.sample() {
                "Деморежим"
            } else if s.cancelled {
                "Прервано"
            } else if !s.finished {
                "Сканирование…"
            } else if s.errors > 0 {
                "Частичный индекс"
            } else {
                "Готово"
            };
            p.circle_filled(
                pos2(19., cy),
                3.5,
                if self.sample() {
                    ACCENT
                } else if s.cancelled || s.errors > 0 {
                    color(4)
                } else {
                    color(3)
                },
            );
            let mut msg = format!(
                "{state}    ·    Файлов  {}    ·    Папок  {}",
                s.files, s.dirs
            );
            if !self.sample() && !s.browse {
                msg += &format!("    ·    {:.2} с", s.seconds)
            }
            if let Some((note, time)) = &self.notice {
                if time.elapsed().as_secs() < 3 {
                    msg = note.clone();
                    ctx.request_repaint_after(
                        Duration::from_secs(3) - time.elapsed().min(Duration::from_secs(3)),
                    )
                } else {
                    self.notice = None
                }
            }
            text(p, pos2(31., cy), Align2::LEFT_CENTER, msg, 12., DIM);
            if !s.finished
                && button(ui, rect(397., bottom + 2., 84., 25.), "close", "Отмена", 3).clicked()
                && let Some(worker) = &self.worker
            {
                worker.cancel.store(true, Ordering::Relaxed)
            }
            if (s.errors + s.skipped > 0)
                && button(
                    ui,
                    rect(490., bottom + 2., 185., 25.),
                    "",
                    &format!("Ошибок {} · Пропущено {}", s.errors, s.skipped),
                    3,
                )
                .clicked()
            {
                self.issues = true
            }
            let info = format!(
                "{}   ·   До {} FPS   ·   {}",
                ["Eco", "Normal", "Ultra"][self.cam.mode],
                self.fps,
                if self.software { "WARP" } else { "Direct3D 11" }
            );
            text(p, pos2(w - 18., cy), Align2::RIGHT_CENTER, info, 12., DIM);
        });
        self.dialogs(ctx, &v);
        if self.cam.playing() || self.travel.is_some() {
            ctx.request_repaint()
        }
    }
}
use file_galaxy::index::Id;
