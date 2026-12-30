use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    time::SystemTime,
};

pub type Id = usize;
pub const PAGE: usize = 256;
pub const TYPES: [&str; 8] = [
    "Video",
    "Images",
    "Audio",
    "Documents",
    "Archives",
    "Code",
    "Apps",
    "Other",
];
pub fn category(name: &str) -> usize {
    let low = name.to_lowercase();
    match low.rsplit('.').next().unwrap_or("") {
        "mov" | "mp4" | "avi" | "mkv" | "webm" | "wmv" | "videos" | "films" => 0,
        "jpg" | "png" | "webp" | "jpeg" | "bmp" | "heic" | "svg" | "gif" | "psd" | "raw"
        | "pictures" | "photos" => 1,
        "mp3" | "aac" | "flac" | "wav" | "ogg" | "m4a" | "music" => 2,
        "pdf" | "docx" | "doc" | "xlsx" | "txt" | "pptx" | "md" | "csv" | "documents" => 3,
        "rar" | "zip" | "7z" | "gz" | "tar" | "iso" | "archives" | "backups" | "downloads" => 4,
        "js" | "ts" | "cpp" | "h" | "cs" | "rs" | "toml" | "html" | "py" | "css" | "json"
        | "projects" | "code" => 5,
        "msi" | "exe" | "dll" | "sys" | "games" | "saved games" | "windows" | "program files"
        | "apps" => 6,
        _ => 7,
    }
}
#[derive(Clone, Debug)]
pub struct Entry {
    pub parent: Id,
    pub name: OsString,
    pub bytes: u64,
    pub kind: usize,
    pub dir: bool,
    pub first: Id,
    pub count: usize,
    pub modified: Option<SystemTime>,
    pub(crate) home_rank: u8,
}
impl Entry {
    pub fn new(parent: Id, name: OsString, dir: bool, bytes: u64) -> Self {
        let kind = category(&name.to_string_lossy());
        Self {
            parent,
            name,
            dir,
            bytes,
            kind,
            first: 0,
            count: 0,
            modified: None,
            home_rank: 10,
        }
    }
    pub fn children(&self) -> std::ops::Range<Id> {
        self.first..self.first + self.count
    }
}
#[derive(Default, Clone)]
pub struct Stats {
    pub browse: bool,
    pub files: usize,
    pub dirs: usize,
    pub skipped: usize,
    pub errors: usize,
    pub samples: Vec<String>,
    pub sizes: [u64; 8],
    pub seconds: f32,
    pub finished: bool,
    pub cancelled: bool,
}
pub struct Index {
    pub path: PathBuf,
    pub nodes: Vec<Entry>,
    pub stats: Stats,
}
impl Index {
    pub fn new(path: &Path) -> Self {
        let name = path.file_name().unwrap_or(path.as_os_str());
        Self {
            path: path.to_owned(),
            nodes: vec![Entry::new(0, name.to_owned(), true, 0)],
            stats: Stats::default(),
        }
    }
    // Directory enumeration is sequential. A parent's immediate children form one slice.
    pub fn push(&mut self, e: Entry) -> Id {
        let id = self.nodes.len();
        let mut p = e.parent;
        let node = &mut self.nodes[p];
        if node.count == 0 {
            node.first = id
        }
        assert_eq!(node.first + node.count, id);
        node.count += 1;
        if e.dir {
            self.stats.dirs += 1
        } else {
            self.stats.files += 1;
            self.stats.sizes[e.kind] += e.bytes;
            loop {
                self.nodes[p].bytes += e.bytes;
                if p == 0 {
                    break;
                }
                p = self.nodes[p].parent;
            }
        }
        self.nodes.push(e);
        id
    }
    // Directory colors inherit the largest classified child's category, bottom up.
    pub fn classify(&mut self) {
        for i in (0..self.nodes.len()).rev() {
            if self.nodes[i].dir && self.nodes[i].kind == 7 {
                if let Some(k) = self.nodes[i]
                    .children()
                    .filter(|&j| self.nodes[j].kind != 7)
                    .max_by_key(|&j| self.nodes[j].bytes)
                {
                    self.nodes[i].kind = self.nodes[k].kind;
                }
            }
        }
    }
    pub fn trail(&self, mut id: Id) -> Vec<Id> {
        let mut ids = vec![id];
        while id != 0 {
            id = self.nodes[id].parent;
            ids.push(id)
        }
        ids.reverse();
        ids
    }
    pub fn path_of(&self, id: Id) -> PathBuf {
        let mut path = self.path.clone();
        if id > 0 {
            for n in self.trail(id).into_iter().skip(1) {
                path.push(&self.nodes[n].name)
            }
        }
        path
    }
    fn row(&self, id: Id) -> Row {
        Row {
            id,
            item: self.nodes[id].clone(),
            path: self.path_of(id),
        }
    }
    pub fn view(&self, q: &Query) -> View {
        let here = &self.nodes[q.here];
        let needle = q.text.trim().to_lowercase();
        let scope = if q.global || !needle.is_empty() {
            1..self.nodes.len()
        } else {
            here.children()
        };
        let mut ids: Vec<_> = scope
            .filter(|&i| {
                let e = &self.nodes[i];
                !(self.stats.browse && q.global && e.dir)
                    && (match q.filter {
                        1 => e.dir,
                        2 => !e.dir,
                        _ => true,
                    })
                    && (needle.is_empty() || {
                        let name = e.name.as_encoded_bytes();
                        if name.is_ascii() && needle.is_ascii() {
                            name.windows(needle.len())
                                .any(|part| part.eq_ignore_ascii_case(needle.as_bytes()))
                        } else {
                            e.name.to_string_lossy().to_lowercase().contains(&needle)
                        }
                    })
            })
            .collect();
        let total = ids.len();
        let mut categories = [0u64; 8];
        if self.stats.browse {
            for &i in &ids {
                categories[self.nodes[i].kind] += 1;
            }
        }
        let cmp = |&a: &Id, &b: &Id| {
            let (a1, b1) = (&self.nodes[a], &self.nodes[b]);
            if self.stats.browse && q.sort == 0 && !q.global {
                let group = a1.home_rank.cmp(&b1.home_rank);
                if !group.is_eq() {
                    return group;
                }
                if a1.dir {
                    return a1.name.cmp(&b1.name);
                }
            }
            let ord = match q.sort {
                1 => a1.name.cmp(&b1.name),
                2 => a1.modified.cmp(&b1.modified),
                _ => a1.bytes.cmp(&b1.bytes),
            };
            (if q.reverse { ord.reverse() } else { ord }).then(a.cmp(&b))
        };
        let mut start = (q.page * PAGE).min(total.saturating_sub(1) / PAGE * PAGE);
        if let Some(target) = q.locate
            && ids.contains(&target)
        {
            start = ids.iter().filter(|v| cmp(v, &target).is_lt()).count() / PAGE * PAGE;
        }
        // Select only the requested page. Even a million hits incur no full sort.
        if start > 0 {
            ids.select_nth_unstable_by(start, cmp);
        }
        let page = &mut ids[start..];
        if page.len() > PAGE {
            page.select_nth_unstable_by(PAGE, cmp);
        }
        let page = &mut page[..PAGE.min(total - start)];
        page.sort_unstable_by(cmp);
        let rows = page.iter().map(|&id| self.row(id)).collect();
        View {
            query: q.clone(),
            stats: self.stats.clone(),
            categories,
            root_size: self.nodes[0].bytes,
            here: self.row(q.here),
            trail: self
                .trail(q.here)
                .into_iter()
                .map(|i| (i, self.nodes[i].name.to_string_lossy().into_owned()))
                .collect(),
            rows,
            total,
            start,
        }
    }
}
impl Default for Query {
    fn default() -> Self {
        Self {
            here: 0,
            global: false,
            text: String::new(),
            sort: 0,
            reverse: true,
            filter: 0,
            page: 0,
            locate: None,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Query {
    pub here: Id,
    pub global: bool,
    pub text: String,
    pub sort: usize,
    pub reverse: bool,
    pub filter: usize,
    pub page: usize,
    pub locate: Option<Id>,
}
#[derive(Clone)]
pub struct Row {
    pub id: Id,
    pub item: Entry,
    pub path: PathBuf,
}
impl Row {
    pub fn name(&self) -> String {
        self.item.name.to_string_lossy().into_owned()
    }
    pub fn kind(&self) -> &str {
        if self.id == 0 {
            "Scan root"
        } else if self.item.dir {
            "Folder"
        } else {
            TYPES[self.item.kind]
        }
    }
}
pub struct View {
    pub query: Query,
    pub categories: [u64; 8],
    pub root_size: u64,
    pub here: Row,
    pub trail: Vec<(Id, String)>,
    pub stats: Stats,
    pub rows: Vec<Row>,
    pub total: usize,
    pub start: usize,
}
