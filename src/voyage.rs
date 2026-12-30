//! Opening dolly. Coordinates are in the same camera space as the spiral arms
//! in journey.hlsl. Positive depth is distance in front of the virtual lens.
use crate::universe::{Body, Viewport};
use egui::Rect;
#[cfg(test)]
use egui::pos2;

pub const SHORT: f32 = 2.18;
pub const TOUR: f32 = 12.;
pub fn smooth(start: f32, end: f32, x: f32) -> f32 {
    let t = ((x - start) / (end - start)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
pub fn reveal(t: f32) -> f32 {
    smooth(0.75, 0.986, t)
}
pub fn aperture(full: Rect, map: Rect, t: f32) -> Rect {
    let f = reveal(t);
    Rect::from_min_max(full.min.lerp(map.min, f), full.max.lerp(map.max, f))
}

pub fn populate(scene: &mut Viewport, t: f32) {
    let travel = 29. * smooth(0., 0.98, t);
    let drift = (travel * 0.36).sin() * 0.43;
    scene.data.transit[2] = travel;
    scene.data.transit[3] = drift;
    let aspect = scene.rect.aspect_ratio();
    // Offset, elevation, depth, radius, seed, material, ring span, axial roll.
    for (x, y, z, r, id, kind, ring, roll) in [
        (-1.92, 0.78, 4.7, 1.14, 37, 1, 0., 0.23),
        (-1.15, -0.36, 5.4, 0.21, 28, 7, 0., -0.1),
        (2.43, -0.65, 13.4, 1.27, 24, 0, 1.86, 0.32),
        (1.33, 0.57, 12.2, 0.25, 82, 5, 0., 0.71),
        (-1.94, -0.62, 20.2, 0.93, 19, 6, 0., -0.4),
        (-1.08, -1.34, 21.5, 0.23, 18, 4, 0., -0.26),
    ] {
        let d = z - travel;
        // Conservative bounds include ring edges and the atmospheric limb.
        let extent = r * f32::max(ring, 1.22);
        let x: f32 = x - drift;
        if d + extent < 0.12 || x.abs() > extent + aspect * (d + extent) * 0.54 {
            continue;
        }
        let mut world = Body::world([x, y, d, r], id, kind, true, false);
        world.fx[1] = 1.;
        world.material[2] = ring;
        world.tint[3] = roll;
        scene.push(world);
    }
    if t < 0.74 {
        scene.data.focus[2] = [36., 68., 88.][scene.data.focus[3] as usize];
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn approach_visits_three_worlds_then_clears_the_map() {
        let mut s = Viewport::default();
        let screen = Rect::from_min_max(pos2(0., 0.), pos2(1600., 837.));
        let map = screen.shrink(120.);
        let mut depth = 0.;
        let mut nearest = vec![];
        for i in 0..=100 {
            let t = i as f32 / 100.;
            s.rect = aperture(screen, map, t);
            s.n = 0;
            populate(&mut s, t);
            assert!(s.n <= 6 && s.data.transit[2] >= depth);
            depth = s.data.transit[2];
            if let Some(b) = s.data.bodies[..s.n as usize]
                .iter()
                .find(|b| b.center[3] > 0.8 && b.center[2] > 0.)
            {
                let k = b.material[0] as u32;
                if nearest.last() != Some(&k) {
                    nearest.push(k);
                }
            }
        }
        assert_eq!(nearest, [1, 0, 6]);
        assert_eq!(s.n, 0);
        assert_eq!(s.rect, map);
    }
}
