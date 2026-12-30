use crate::index::*;
use std::{
    fs, io,
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender},
    },
    time::{Duration, Instant},
};

fn error(index: &mut Index, path: &Path, err: io::Error) {
    index.stats.errors += 1;
    if index.stats.samples.len() < 12 {
        index
            .stats
            .samples
            .push(format!("{}  ·  {}", path.display(), err))
    }
}
fn reparse(m: &fs::Metadata) -> bool {
    m.file_attributes() & 0x400 != 0
}

pub fn walk(index: &mut Index, cancel: &AtomicBool, mut tick: impl FnMut(&Index)) {
    enumerate(index, cancel, &mut tick, None)
}

fn enumerate(
    index: &mut Index,
    cancel: &AtomicBool,
    mut tick: impl FnMut(&Index),
    one: Option<Id>,
) {
    let start = Instant::now();
    let mut next = start;
    let mut parent = one.unwrap_or(0);
    let mut steps = 0;
    // The growing arena doubles as a breadth-first work queue.
    'outer: while parent < index.nodes.len() {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        if !index.nodes[parent].dir {
            parent += 1;
            continue;
        }
        let path = index.path_of(parent);
        let read = fs::symlink_metadata(&path).and_then(|meta| {
            if reparse(&meta) {
                return Ok(None);
            }
            if parent == 0 {
                index.nodes[0].modified = meta.modified().ok()
            }
            fs::read_dir(&path).map(Some)
        });
        match read {
            Err(e) => error(index, &path, e),
            Ok(None) => index.stats.skipped += 1,
            Ok(Some(list)) => {
                for entry in list {
                    if cancel.load(Ordering::Relaxed) {
                        break 'outer;
                    }
                    match entry {
                        Err(e) => error(index, &path, e),
                        Ok(file) => match file.metadata() {
                            Err(e) => error(index, &file.path(), e),
                            Ok(m) if one.is_some() && m.file_attributes() & 6 != 0 => continue,
                            Ok(m) if reparse(&m) => index.stats.skipped += 1,
                            Ok(m) => {
                                let mut e = Entry::new(
                                    parent,
                                    file.file_name(),
                                    m.is_dir(),
                                    if m.is_file() { m.len() } else { 0 },
                                );
                                e.modified = m.modified().ok();
                                if one.is_some() && m.is_dir() {
                                    e.home_rank = match e
                                        .name
                                        .to_string_lossy()
                                        .to_ascii_lowercase()
                                        .as_str()
                                    {
                                        "videos" => 0,
                                        "pictures" => 1,
                                        "saved games" => 2,
                                        "music" => 3,
                                        "desktop" => 4,
                                        "documents" => 5,
                                        "downloads" => 6,
                                        "onedrive" => 7,
                                        _ => 9,
                                    };
                                }
                                index.push(e);
                            }
                        },
                    }
                    steps += 1;
                    if steps % 128 == 0 && Instant::now() >= next {
                        index.stats.seconds = start.elapsed().as_secs_f32();
                        tick(index);
                        next = Instant::now() + Duration::from_millis(55)
                    }
                }
            }
        }
        if one.is_some() {
            break;
        }
        parent += 1;
        if Instant::now() >= next {
            index.stats.seconds = start.elapsed().as_secs_f32();
            tick(index);
            next = Instant::now() + Duration::from_millis(55)
        }
    }
    if one.is_none() {
        index.classify();
    }
    index.stats.seconds = start.elapsed().as_secs_f32();
    index.stats.finished = true;
    index.stats.cancelled = cancel.load(Ordering::Relaxed);
}

pub struct Worker {
    pub tx: Sender<Query>,
    pub rx: Receiver<View>,
    pub cancel: Arc<AtomicBool>,
    quit: Arc<AtomicBool>,
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.quit.store(true, Ordering::Relaxed);
        self.cancel.store(true, Ordering::Relaxed);
    }
}
impl Worker {
    pub fn start(path: Option<PathBuf>, wake: impl Fn() + Send + 'static) -> Self {
        Self::spawn(path, false, wake)
    }
    pub fn browse(root: PathBuf, wake: impl Fn() + Send + 'static) -> Self {
        Self::spawn(Some(root), true, wake)
    }
    fn spawn(path: Option<PathBuf>, browse: bool, wake: impl Fn() + Send + 'static) -> Self {
        let (tx, cmd) = mpsc::channel::<Query>();
        let (reply, rx) = mpsc::sync_channel(2);
        let quit = Arc::new(AtomicBool::new(false));
        let cancel = Arc::new(AtomicBool::new(false));
        let worker = Self {
            tx,
            rx,
            cancel: cancel.clone(),
            quit: quit.clone(),
        };
        std::thread::spawn(move || {
            // Leave foreground applications and games ahead of metadata work.
            unsafe {
                use windows::Win32::System::Threading::*;
                let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
            }
            let mut q = Query::default();
            let mut refresh = Instant::now();
            let send = |idx: &Index, q: &Query| {
                let ok = reply.send(idx.view(q)).is_ok();
                wake();
                ok
            };
            // Home is a lazy index. Enumerate a single directory only when opened.
            // Retain IDs across navigation, including previously empty folders.
            if browse {
                let mut idx = Index::new(path.as_ref().unwrap());
                idx.stats.browse = true;
                let mut visited = std::collections::HashSet::new();
                loop {
                    if quit.load(Ordering::Relaxed) {
                        break;
                    }
                    if q.here >= idx.nodes.len() {
                        break;
                    }
                    if visited.insert(q.here) {
                        idx.stats.finished = false;
                        enumerate(&mut idx, &cancel, |_| {}, Some(q.here));
                    }
                    if !send(&idx, &q) {
                        break;
                    }
                    let Ok(next) = cmd.recv() else {
                        break;
                    };
                    q = cmd.try_iter().last().unwrap_or(next);
                }
                return;
            }
            let mut index = if let Some(root) = path {
                let mut idx = Index::new(&root);
                walk(&mut idx, &cancel, |idx| {
                    let latest = cmd.try_iter().last();
                    if latest.is_some() || Instant::now() >= refresh {
                        if let Some(new) = latest {
                            q = new
                        }
                        if !quit.load(Ordering::Relaxed) {
                            send(idx, &q);
                        }
                        refresh = Instant::now()
                            + Duration::from_millis(if idx.nodes.len() > 100000 {
                                750
                            } else {
                                240
                            });
                    }
                });
                idx
            } else {
                crate::sample::galaxy()
            };
            index.stats.finished = true;
            if !quit.load(Ordering::Relaxed) {
                send(&index, &q);
            }
            while let Ok(next) = cmd.recv() {
                q = cmd.try_iter().last().unwrap_or(next);
                if !send(&index, &q) {
                    break;
                }
            }
        });
        worker
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn permission_errors_are_counted_and_bounded() {
        let path = Path::new("private");
        let mut index = Index::new(path);
        for _ in 0..100 {
            error(&mut index, path, io::Error::from_raw_os_error(5))
        }
        assert_eq!(index.stats.errors, 100);
        assert_eq!(index.stats.samples.len(), 12);
        assert!(index.stats.samples[0].contains("private"));
    }
}
