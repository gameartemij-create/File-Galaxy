use file_galaxy::{
    index::*,
    sample,
    scan::{Worker, walk},
};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
    time::Duration,
};

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        static ID: AtomicUsize = AtomicUsize::new(0);
        let base = std::env::current_dir().unwrap().canonicalize().unwrap();
        let p = base.join(format!(
            "galaxy-test-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let base = std::env::current_dir().unwrap().canonicalize().unwrap();
        assert_eq!(self.0.parent(), Some(base.as_path()));
        assert_eq!(self.0.canonicalize().unwrap(), self.0);
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn scan(path: &Path) -> Index {
    let mut index = Index::new(path);
    walk(&mut index, &AtomicBool::new(false), |_| {});
    index
}
#[test]
fn long_paths_unicode_duplicates_and_sizes() {
    let fixture = Fixture::new();
    let mut path = fixture.0.clone();
    for n in 0..15 {
        path = path.join(format!("星雲-Галактика-{n:03}-abcde"));
        fs::create_dir(&path).unwrap();
        fs::write(path.join("Été🌙.txt"), vec![42; n + 1]).unwrap();
    }
    let index = scan(&fixture.0);
    assert_eq!(index.stats.errors, 0);
    assert_eq!(index.stats.files, 15);
    assert_eq!(index.nodes[0].bytes, 120);
    assert_eq!(index.stats.sizes[3], 120);
    let matches = index.view(&Query {
        text: "ÉTÉ🌙".into(),
        ..Default::default()
    });
    assert_eq!(matches.total, 15);
    assert_eq!(matches.rows[0].path, path.join("Été🌙.txt"));
    assert_ne!(matches.rows[1].path, matches.rows[0].path);
}
#[test]
fn cancellation_preserves_partial_index() {
    let fixture = Fixture::new();
    for i in 0..300 {
        fs::write(fixture.0.join(format!("entry{i}")), [1, 2]).unwrap()
    }
    let cancel = AtomicBool::new(false);
    let mut idx = Index::new(&fixture.0);
    walk(&mut idx, &cancel, |_| cancel.store(true, Ordering::Relaxed));
    assert!(idx.stats.cancelled && idx.stats.finished);
    assert!(idx.stats.files > 0 && idx.stats.files < 300);
    assert_eq!(idx.nodes[0].bytes, idx.stats.files as u64 * 2);
}
#[test]
fn invalid_root_reports_error() {
    let fixture = Fixture::new();
    let i = scan(&fixture.0.join("missing"));
    assert_eq!(i.stats.errors, 1);
    assert!(i.stats.samples[0].contains("missing"));
}
#[test]
fn query_worker_serves_results_after_scan() {
    let fixture = Fixture::new();
    fs::write(fixture.0.join("hello.mp4"), [42; 4]).unwrap();
    let worker = Worker::start(Some(fixture.0.clone()), || {});
    let wait = || worker.rx.recv_timeout(Duration::from_secs(5)).unwrap();
    while !wait().stats.finished {}
    worker
        .tx
        .send(Query {
            text: "HeLLo".into(),
            ..Default::default()
        })
        .unwrap();
    let v = wait();
    assert_eq!(v.rows[0].name(), "hello.mp4");
    assert_eq!(v.root_size, 4);
}
#[test]
fn paging_and_locating_are_stable() {
    let mut idx = Index::new(Path::new("memory"));
    for i in 0..10000 {
        idx.push(Entry::new(0, i.to_string().into(), false, i / 2));
    }
    let q = Query {
        locate: Some(2),
        ..Default::default()
    };
    let v = idx.view(&q);
    assert_eq!(v.start, 9984);
    assert_eq!(v.rows.last().unwrap().id, 2);
    assert_eq!(idx.view(&Query::default()).rows[0].item.bytes, 4999);
    assert_eq!(
        idx.view(&Query {
            filter: 1,
            ..Default::default()
        })
        .total,
        0
    );
}
#[test]
fn sample_aggregates_and_filters() {
    let index = sample::galaxy();
    let root = index.view(&Query::default());
    assert_eq!(root.root_size, 241_100_000_000);
    assert_eq!(root.rows[0].name(), "Videos");
    assert_eq!(
        index
            .view(&Query {
                global: true,
                filter: 2,
                ..Default::default()
            })
            .total,
        105
    );
    assert_eq!(
        index
            .view(&Query {
                here: 1,
                ..Default::default()
            })
            .rows[0]
            .item
            .kind,
        0
    );
}
#[test]
#[ignore = "Use tests/windows-fixtures.ps1 for the loop fixture"]
fn junction_fixture_if_supplied() {
    {
        let p = std::env::var_os("GALAXY_JUNCTION_TEST").unwrap();
        let i = scan(Path::new(&p));
        assert_eq!(i.stats.skipped, 1);
        assert_eq!(i.stats.files, 1);
    }
}

#[test]
#[ignore = "Use tests/windows-fixtures.ps1 for the denied fixture"]
fn real_access_denied_preserves_readable_siblings() {
    let p = std::env::var_os("GALAXY_PERMISSION_TEST").unwrap();
    let i = scan(Path::new(&p));
    assert_eq!(i.stats.files, 1);
    assert_eq!(i.stats.errors, 1);
    assert!(i.stats.samples[0].contains("denied"));
    assert!(i.stats.samples[0].contains("os error 5"));
}

#[test]
fn browse_loads_only_opened_folders_and_keeps_real_paths() {
    let f = Fixture::new();
    let sub = f.0.join("Pictures");
    fs::create_dir(&sub).unwrap();
    fs::write(f.0.join("hello.txt"), b"abc").unwrap();
    fs::write(sub.join("фото.jpg"), [0u8; 123]).unwrap();
    let worker = Worker::browse(f.0.clone(), || {});
    let next = || worker.rx.recv_timeout(Duration::from_secs(8)).unwrap();
    let first = next();
    assert!(first.stats.browse && first.stats.finished);
    assert_eq!(first.total, 2);
    assert_eq!(first.root_size, 3);
    assert_eq!(first.stats.files, 1);
    let id = first.rows[0].id;
    assert_eq!(first.rows[0].path, sub);
    let search = Query {
        text: "фото".into(),
        ..Default::default()
    };
    worker.tx.send(search.clone()).unwrap();
    assert_eq!(next().total, 0);
    for _ in 0..2 {
        worker
            .tx
            .send(Query {
                here: id,
                ..Default::default()
            })
            .unwrap();
        let view = next();
        assert_eq!(view.total, 1);
        assert_eq!(view.rows[0].path, sub.join("фото.jpg"));
        assert_eq!(view.rows[0].item.bytes, 123);
        assert_eq!(view.root_size, 126);
        assert_eq!(view.categories[1], 1);
        worker.tx.send(Query::default()).unwrap();
        assert_eq!(next().rows[0].id, id);
    }
    worker.tx.send(search).unwrap();
    assert_eq!(next().total, 1);
    worker
        .tx
        .send(Query {
            global: true,
            ..Default::default()
        })
        .unwrap();
    let largest = next();
    assert_eq!(largest.total, 2);
    assert_eq!(largest.rows[0].item.bytes, 123);
}
