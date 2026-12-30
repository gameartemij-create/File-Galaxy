use egui::{epaint::Vertex, *};
pub const INK: Color32 = Color32::from_rgb(237, 241, 255);
pub const DIM: Color32 = Color32::from_rgb(161, 174, 211);
pub const ACCENT: Color32 = Color32::from_rgb(134, 220, 255);
pub const LINE: Color32 = Color32::from_rgb(43, 48, 80);
pub const PANEL: Color32 = Color32::from_rgb(12, 14, 33);
pub fn color(k: usize) -> Color32 {
    let [r, g, b] = [
        [168, 127, 255],
        [86, 197, 255],
        [255, 127, 176],
        [72, 219, 182],
        [255, 205, 98],
        [120, 146, 255],
        [255, 145, 86],
        [158, 177, 211],
    ][k];
    Color32::from_rgb(r, g, b)
}
pub fn bytes(n: u64) -> String {
    let mut value = n as f64;
    for suffix in ["Б", "КБ", "МБ", "ГБ", "ТБ"] {
        if value < 1000. {
            return if suffix == "Б" {
                format!("{n} Б")
            } else {
                format!("{value:.1} {suffix}")
            };
        }
        value /= 1000.;
    }
    format!("{value:.2} PB")
}
pub fn short(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.into()
    } else {
        format!(
            "{}…",
            s.chars().take(n.saturating_sub(1)).collect::<String>()
        )
    }
}
pub fn text(p: &Painter, at: Pos2, a: Align2, s: impl ToString, size: f32, c: Color32) -> Rect {
    p.text(at, a, s, FontId::proportional(size), c)
}
pub fn bold(p: &Painter, at: Pos2, a: Align2, s: impl ToString, size: f32, c: Color32) -> Rect {
    p.text(
        at,
        a,
        s,
        FontId::new(size, FontFamily::Name("strong".into())),
        c,
    )
}
pub fn gradient(p: &Painter, r: Rect, top: Color32, bottom: Color32) {
    let mut m = Mesh::default();
    for (pos, color) in [
        (r.left_top(), top),
        (r.right_top(), top),
        (r.right_bottom(), bottom),
        (r.left_bottom(), bottom),
    ] {
        m.vertices.push(Vertex {
            pos,
            uv: epaint::WHITE_UV,
            color,
        });
    }
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    p.add(m);
}
pub fn seed(mut n: u32) -> f32 {
    n = n.wrapping_mul(0x9e3779b9);
    n = (n ^ (n >> 15)).wrapping_mul(0x846ca68b);
    (n ^ (n >> 16)) as f32 / u32::MAX as f32
}
