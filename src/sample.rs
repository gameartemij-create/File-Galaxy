use crate::index::*;
use std::path::Path;

pub fn galaxy() -> Index {
    let mut index = Index::new(Path::new("Sample Galaxy"));
    let groups = [
        (
            "Videos",
            82600,
            "mp4",
            ["Wildlife", "Short films", "City lights"],
        ),
        ("Pictures", 52100, "jpg", ["Travel", "Studio", "Mountains"]),
        (
            "Games",
            40800,
            "exe",
            ["Lunar drift", "Orbit", "Dust trails"],
        ),
        ("Music", 27500, "flac", ["Piano", "Ambient", "Jazz"]),
        ("Projects", 18600, "rs", ["Engine", "Tools", "Design"]),
        (
            "Documents",
            12100,
            "pdf",
            ["Reference", "Research", "Notes"],
        ),
        ("Archives", 7400, "zip", ["Backup", "Winter", "Summer"]),
    ];
    for (name, ..) in groups {
        index.push(Entry::new(0, name.into(), true, 0));
    }
    for (i, (_, _, _, names)) in groups.iter().enumerate() {
        for n in names {
            index.push(Entry::new(i + 1, (*n).into(), true, 0));
        }
    }
    for (i, (_, mb, ext, names)) in groups.iter().enumerate() {
        for (j, n) in names.iter().enumerate() {
            for (k, weight) in [41, 25, 17, 11, 6].iter().enumerate() {
                index.push(Entry::new(
                    8 + i * 3 + j,
                    format!("{n} {:02}.{ext}", k + 1).into(),
                    false,
                    mb * [52, 32, 16][j] * weight * 100,
                ));
            }
        }
    }
    index.classify();
    index.stats.finished = true;
    index
}
