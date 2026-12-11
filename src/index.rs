use std::io::{BufRead, BufReader, BufWriter, Write};
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};

use crate::fsops::{ATTR_DIRECTORY, ATTR_REPARSE};

const ROOT: u32 = u32::MAX;
const SKIP: [&str; 4] = [
    "$Recycle.Bin",
    "System Volume Information",
    "$WinREAgent",
    "$SysReset",
];

pub struct Entry {
    pub name: Box<str>,
    pub parent: u32,
    pub is_dir: bool,
}

#[derive(Default)]
pub struct Index {
    pub entries: Vec<Entry>,
}

pub struct Hit {
    pub path: PathBuf,
    pub is_dir: bool,
}

impl Index {
    pub fn path(&self, mut i: u32) -> PathBuf {
        let mut parts = Vec::new();
        while i != ROOT {
            let e = &self.entries[i as usize];
            parts.push(&*e.name);
            i = e.parent;
        }
        let mut p = PathBuf::new();
        for part in parts.iter().rev() {
            p.push(part);
        }
        p
    }

    pub fn find(&self, path: &Path) -> Option<u32> {
        let mut parts = path.components().map(|c| c.as_os_str().to_string_lossy().into_owned());
        let mut root = parts.next()?;
        if let Some(rest) = parts.next() {
            if rest == "\\" {
                root.push('\\');
            } else {
                return None;
            }
        }
        let mut cur = self
            .entries
            .iter()
            .position(|e| e.parent == ROOT && e.name.eq_ignore_ascii_case(&root))? as u32;
        for part in parts {
            cur = self
                .entries
                .iter()
                .position(|e| e.parent == cur && e.name.to_lowercase() == part.to_lowercase())?
                as u32;
        }
        Some(cur)
    }

    fn is_inside(&self, mut i: u32, ancestor: u32) -> bool {
        while i != ROOT {
            i = self.entries[i as usize].parent;
            if i == ancestor {
                return true;
            }
        }
        false
    }

    pub fn search(&self, query: &Query, limit: usize) -> (Vec<Hit>, usize) {
        let scope = match &query.scope {
            Some(p) => match self.find(p) {
                Some(id) => Some(id),
                None => return (Vec::new(), 0),
            },
            None => None,
        };
        let threads = std::thread::available_parallelism().map_or(2, |n| n.get().clamp(1, 8));
        let chunk = self.entries.len().div_ceil(threads).max(1);
        let cap = limit * 4;
        let parts: Vec<(Vec<u32>, usize)> = std::thread::scope(|sc| {
            let handles: Vec<_> = self
                .entries
                .chunks(chunk)
                .enumerate()
                .map(|(c, part)| {
                    sc.spawn(move || {
                        let base = c * chunk;
                        let mut found = Vec::new();
                        let mut total = 0;
                        for (k, e) in part.iter().enumerate() {
                            let i = (base + k) as u32;
                            if e.parent != ROOT
                                && query.matches(e)
                                && scope.is_none_or(|s| self.is_inside(i, s))
                            {
                                total += 1;
                                if found.len() < cap {
                                    found.push(i);
                                }
                            }
                        }
                        (found, total)
                    })
                })
                .collect();
            handles.into_iter().filter_map(|h| h.join().ok()).collect()
        });
        let total: usize = parts.iter().map(|p| p.1).sum();
        let mut found: Vec<u32> = parts.into_iter().flat_map(|p| p.0).collect();
        found.truncate(cap);
        let first = query.terms.first().map(String::as_str).unwrap_or("");
        found.sort_by_cached_key(|&i| {
            let e = &self.entries[i as usize];
            let lower = e.name.to_lowercase();
            let rank = if lower == first {
                0
            } else if lower.starts_with(first) {
                1
            } else {
                2
            };
            (rank, !e.is_dir, e.name.len())
        });
        found.truncate(limit);
        let hits = found
            .into_iter()
            .map(|i| Hit {
                path: self.path(i),
                is_dir: self.entries[i as usize].is_dir,
            })
            .collect();
        (hits, total)
    }

    pub fn save(&self, file: &Path) -> std::io::Result<()> {
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = file.with_extension("tmp");
        let mut w = BufWriter::new(std::fs::File::create(&tmp)?);
        for e in &self.entries {
            writeln!(w, "{}\t{}\t{}", e.parent, u8::from(e.is_dir), e.name)?;
        }
        w.flush()?;
        drop(w);
        std::fs::rename(tmp, file)
    }

    pub fn load(file: &Path) -> std::io::Result<Index> {
        let r = BufReader::new(std::fs::File::open(file)?);
        let mut entries = Vec::new();
        for line in r.lines() {
            let line = line?;
            let mut it = line.splitn(3, '\t');
            let (Some(p), Some(d), Some(n)) = (it.next(), it.next(), it.next()) else {
                continue;
            };
            let Ok(parent) = p.parse() else { continue };
            entries.push(Entry {
                name: n.into(),
                parent,
                is_dir: d == "1",
            });
        }
        Ok(Index { entries })
    }
}

pub struct Query {
    pub terms: Vec<String>,
    pub exts: Vec<String>,
    pub only_dirs: bool,
    pub scope: Option<PathBuf>,
}

impl Query {
    pub fn parse(text: &str) -> Query {
        let mut q = Query {
            terms: Vec::new(),
            exts: Vec::new(),
            only_dirs: false,
            scope: None,
        };
        for tok in text.split_whitespace() {
            let lower = tok.to_lowercase();
            if let Some(ext) = lower.strip_prefix("ext:") {
                q.exts
                    .extend(ext.split(',').filter(|e| !e.is_empty()).map(|e| format!(".{}", e.trim_start_matches('.'))));
            } else if lower == "ordner:" || lower == "typ:ordner" {
                q.only_dirs = true;
            } else {
                q.terms.push(lower);
            }
        }
        q
    }

    pub fn is_empty(&self) -> bool {
        self.terms.is_empty() && self.exts.is_empty() && !self.only_dirs
    }

    fn matches(&self, e: &Entry) -> bool {
        if self.only_dirs && !e.is_dir {
            return false;
        }
        if !self.exts.is_empty() && (e.is_dir || !self.exts.iter().any(|x| ends_with_ci(&e.name, x))) {
            return false;
        }
        self.terms.iter().all(|t| contains_ci(&e.name, t))
    }
}

pub fn contains_ci(hay: &str, needle: &str) -> bool {
    if hay.is_ascii() && needle.is_ascii() {
        let (h, n) = (hay.as_bytes(), needle.as_bytes());
        n.is_empty()
            || (n.len() <= h.len()
                && h.windows(n.len())
                    .any(|w| w.iter().zip(n).all(|(a, b)| a.to_ascii_lowercase() == *b)))
    } else {
        hay.to_lowercase().contains(needle)
    }
}

fn ends_with_ci(hay: &str, suffix: &str) -> bool {
    hay.len() >= suffix.len()
        && hay.is_char_boundary(hay.len() - suffix.len())
        && hay[hay.len() - suffix.len()..].eq_ignore_ascii_case(suffix)
}

struct Shared {
    entries: Vec<Entry>,
    stack: Vec<(u32, PathBuf)>,
    active: usize,
}

pub fn build(roots: Vec<PathBuf>, cloud: Vec<PathBuf>, progress: Arc<AtomicUsize>) -> Index {
    let cloud = Arc::new(cloud);
    let mut shared = Shared {
        entries: Vec::new(),
        stack: Vec::new(),
        active: 0,
    };
    for root in roots {
        let id = shared.entries.len() as u32;
        shared.entries.push(Entry {
            name: root.to_string_lossy().into(),
            parent: ROOT,
            is_dir: true,
        });
        shared.stack.push((id, root));
    }
    let state = Arc::new((Mutex::new(shared), Condvar::new()));
    let workers = std::thread::available_parallelism().map_or(2, |n| (n.get() / 2).clamp(1, 4));
    let handles: Vec<_> = (0..workers)
        .map(|_| {
            let state = state.clone();
            let progress = progress.clone();
            let cloud = cloud.clone();
            std::thread::spawn(move || {
                crate::fsops::background_priority();
                worker(&state, &cloud, &progress)
            })
        })
        .collect();
    for h in handles {
        let _ = h.join();
    }
    let shared = Arc::try_unwrap(state)
        .ok()
        .map(|s| s.0.into_inner().unwrap_or_else(|e| e.into_inner()));
    Index {
        entries: shared.map(|s| s.entries).unwrap_or_default(),
    }
}

fn worker(state: &(Mutex<Shared>, Condvar), cloud: &[PathBuf], progress: &AtomicUsize) {
    let (lock, cvar) = state;
    loop {
        let (id, dir) = {
            let mut s = lock.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                if let Some(job) = s.stack.pop() {
                    s.active += 1;
                    break job;
                }
                if s.active == 0 {
                    cvar.notify_all();
                    return;
                }
                s = cvar.wait(s).unwrap_or_else(|e| e.into_inner());
            }
        };

        let mut batch: Vec<(Box<str>, bool, bool)> = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for entry in rd.flatten() {
                let Ok(meta) = entry.metadata() else { continue };
                let attrs = meta.file_attributes();
                let name = entry.file_name().to_string_lossy().into_owned();
                let is_dir = attrs & ATTR_DIRECTORY != 0;
                let linked = attrs & ATTR_REPARSE != 0 && !cloud.iter().any(|c| entry.path().starts_with(c));
                let descend = is_dir && !linked && !SKIP.contains(&name.as_str());
                batch.push((name.into(), is_dir, descend));
            }
        }

        let mut s = lock.lock().unwrap_or_else(|e| e.into_inner());
        let base = s.entries.len() as u32;
        for (k, (name, is_dir, descend)) in batch.into_iter().enumerate() {
            if descend {
                s.stack.push((base + k as u32, dir.join(&*name)));
            }
            s.entries.push(Entry {
                name,
                parent: id,
                is_dir,
            });
        }
        progress.store(s.entries.len(), Ordering::Relaxed);
        s.active -= 1;
        cvar.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Index {
        let e = |name: &str, parent: u32, is_dir: bool| Entry {
            name: name.into(),
            parent,
            is_dir,
        };
        Index {
            entries: vec![
                e("C:\\", ROOT, true),
                e("Projekte", 0, true),
                e("Urlaub Foto.PNG", 1, false),
                e("notiz.txt", 1, false),
                e("Über.md", 1, false),
            ],
        }
    }

    #[test]
    fn search_terms_ext_and_umlaut() {
        let idx = sample();
        let (hits, total) = idx.search(&Query::parse("foto"), 10);
        assert_eq!(total, 1);
        assert_eq!(hits[0].path, PathBuf::from("C:\\Projekte\\Urlaub Foto.PNG"));
        assert_eq!(idx.search(&Query::parse("ext:png"), 10).1, 1);
        assert_eq!(idx.search(&Query::parse("ext:txt,md"), 10).1, 2);
        assert_eq!(idx.search(&Query::parse("über"), 10).1, 1);
        assert_eq!(idx.search(&Query::parse("typ:ordner"), 10).1, 1);
        assert_eq!(idx.search(&Query::parse("foto notiz"), 10).1, 0);
    }

    #[test]
    fn scoped_search() {
        let mut idx = sample();
        idx.entries.push(Entry { name: "Andere".into(), parent: 0, is_dir: true });
        idx.entries.push(Entry { name: "notiz2.txt".into(), parent: 5, is_dir: false });
        let mut q = Query::parse("notiz");
        assert_eq!(idx.search(&q, 10).1, 2);
        q.scope = Some(PathBuf::from("c:\\projekte"));
        let (hits, total) = idx.search(&q, 10);
        assert_eq!(total, 1);
        assert_eq!(hits[0].path, PathBuf::from("C:\\Projekte\\notiz.txt"));
        q.scope = Some(PathBuf::from("C:\\Gibtsnicht"));
        assert_eq!(idx.search(&q, 10).1, 0);
    }

    #[test]
    fn build_save_load_roundtrip() {
        let dir = std::env::temp_dir().join(format!("kecksplorer-test-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("a\\b")).unwrap();
        std::fs::write(dir.join("a\\b\\ziel.txt"), "x").unwrap();
        let idx = build(vec![dir.clone()], Vec::new(), Arc::new(AtomicUsize::new(0)));
        let (hits, _) = idx.search(&Query::parse("ziel"), 5);
        assert_eq!(hits[0].path, dir.join("a\\b\\ziel.txt"));
        let file = dir.join("index.txt");
        idx.save(&file).unwrap();
        let loaded = Index::load(&file).unwrap();
        assert_eq!(loaded.entries.len(), idx.entries.len());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn cloud_links_only_followed_when_allowed() {
        let base = std::env::temp_dir().join(format!("kecksplorer-cloud-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (root, target) = (base.join("root"), base.join("target"));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(&target).unwrap();
        std::fs::write(target.join("wolke.txt"), "x").unwrap();
        let link = root.join("OneDrive");
        let ok = std::process::Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .arg(&link)
            .arg(&target)
            .output()
            .is_ok_and(|o| o.status.success());
        assert!(ok, "mklink /J fehlgeschlagen");
        let count = |cloud: Vec<PathBuf>| build(vec![root.clone()], cloud, Arc::new(AtomicUsize::new(0))).search(&Query::parse("wolke"), 5).1;
        assert_eq!(count(Vec::new()), 0);
        assert_eq!(count(vec![link.clone()]), 1);
        let _ = std::fs::remove_dir(&link);
        let _ = std::fs::remove_dir_all(&base);
    }
}
