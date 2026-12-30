use file_galaxy::{index::*, scan::walk};
use std::{fs, path::Path, sync::atomic::AtomicBool, time::Instant};
#[repr(C)]
#[derive(Default)]
struct Memory {
    size: u32,
    faults: u32,
    peak: usize,
    working: usize,
    rest: [usize; 6],
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn K32GetProcessMemoryInfo(h: isize, m: *mut Memory, len: u32) -> i32;
    fn GetProcessTimes(h: isize, a: *mut u64, b: *mut u64, c: *mut u64, d: *mut u64) -> i32;
}
fn sample() -> (f64, usize) {
    let (mut a, mut b, mut c, mut d) = (0, 0, 0, 0);
    let mut m = Memory::default();
    m.size = size_of::<Memory>() as _;
    unsafe {
        assert_ne!(GetProcessTimes(-1, &mut a, &mut b, &mut c, &mut d), 0);
        assert_ne!(K32GetProcessMemoryInfo(-1, &mut m, m.size), 0);
    }
    ((c + d) as f64 / 1e7, m.peak)
}
fn main() {
    let arg = std::env::args()
        .nth(1)
        .expect("Pass 10000, 100000 or model");
    let model = arg == "model";
    let n = if model {
        1000000
    } else {
        arg.parse::<usize>().unwrap()
    };
    assert!([10000, 100000, 1000000].contains(&n));
    let base = std::env::current_dir().unwrap().canonicalize().unwrap();
    let root = base.join(format!("galaxy-fixture-{}", std::process::id()));
    if !model {
        fs::create_dir(&root).unwrap();
        for i in 0..n / 1000 {
            let dir = root.join(format!("Каталог-{i}"));
            fs::create_dir(&dir).unwrap();
            for j in 0..1000 {
                fs::write(dir.join(format!("frame-{j}.dat")), []).unwrap();
            }
        }
    }
    let mut idx = Index::new(if model { Path::new("Memory") } else { &root });
    let cpu = sample().0;
    let start = Instant::now();
    if model {
        for i in 0..1000 {
            idx.push(Entry::new(0, format!("Каталог-{i}").into(), true, 0));
        }
        for i in 0..n {
            idx.push(Entry::new(
                1 + i / 1000,
                format!("frame-{}.dat", i % 1000).into(),
                false,
                i as u64,
            ));
        }
    } else {
        walk(&mut idx, &AtomicBool::new(false), |_| {});
    }
    let elapsed = start.elapsed();
    let (end, peak) = sample();
    assert_eq!(idx.stats.files, n);
    assert_eq!(idx.stats.errors, 0);
    let t = Instant::now();
    let v = idx.view(&Query {
        text: "FRAME-99".into(),
        ..Default::default()
    });
    println!(
        "{} files, elapsed {:?}, CPU {:.4}s, peak working set {:.2} MiB, search {:?}, {} matches",
        n,
        elapsed,
        end - cpu,
        peak as f64 / 1048576.,
        t.elapsed(),
        v.total
    );
    if !model {
        assert_eq!(root.parent(), Some(base.as_path()));
        assert_eq!(root.canonicalize().unwrap(), root);
        fs::remove_dir_all(&root).unwrap();
    }
}
