use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use eframe::egui::{Rect, pos2};

const REPARSE: u32 = 0x400;

pub struct Block {
    pub path: PathBuf,
    pub name: String,
    pub size: u64,
    pub is_dir: bool,
    pub children: Vec<Block>,
}

pub fn scan(dir: &Path, done: &AtomicU64, cancel: &AtomicBool) -> Vec<Block> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let entries: Vec<(PathBuf, bool, u64)> = rd
        .flatten()
        .filter_map(|e| {
            let m = e.metadata().ok()?;
            let is_dir = m.is_dir() && m.file_attributes() & REPARSE == 0;
            Some((e.path(), is_dir, if m.is_dir() { 0 } else { m.len() }))
        })
        .collect();
    let next = Mutex::new(0usize);
    let sizes: Vec<AtomicU64> = entries.iter().map(|(_, _, s)| AtomicU64::new(*s)).collect();
    let kids: Vec<Mutex<Vec<Block>>> = entries.iter().map(|_| Mutex::new(Vec::new())).collect();
    let workers = std::thread::available_parallelism().map_or(2, |n| n.get() / 2).clamp(1, 4);
    std::thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| {
                crate::fsops::background_priority();
                loop {
                    let i = {
                        let mut n = next.lock().unwrap_or_else(|e| e.into_inner());
                        *n += 1;
                        *n - 1
                    };
                    let Some((path, is_dir, _)) = entries.get(i) else { break };
                    if *is_dir {
                        let level = level(path, done, cancel);
                        sizes[i].store(level.iter().map(|b| b.size).sum(), Ordering::Relaxed);
                        *kids[i].lock().unwrap_or_else(|e| e.into_inner()) = level;
                    } else {
                        done.fetch_add(sizes[i].load(Ordering::Relaxed), Ordering::Relaxed);
                    }
                }
            });
        }
    });
    let mut blocks: Vec<Block> = entries
        .into_iter()
        .zip(sizes.into_iter().zip(kids))
        .map(|((path, is_dir, _), (size, kids))| Block {
            name: path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            path,
            size: size.into_inner(),
            is_dir,
            children: kids.into_inner().unwrap_or_else(|e| e.into_inner()),
        })
        .collect();
    blocks.sort_by(|a, b| b.size.cmp(&a.size));
    blocks
}

fn level(dir: &Path, done: &AtomicU64, cancel: &AtomicBool) -> Vec<Block> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut out: Vec<Block> = rd
        .flatten()
        .filter_map(|e| {
            let m = e.metadata().ok()?;
            let path = e.path();
            let (is_dir, size) = if m.is_dir() {
                (true, if m.file_attributes() & REPARSE == 0 { dir_size(&path, done, cancel) } else { 0 })
            } else {
                done.fetch_add(m.len(), Ordering::Relaxed);
                (false, m.len())
            };
            let name = e.file_name().to_string_lossy().into_owned();
            Some(Block { path, name, size, is_dir, children: Vec::new() })
        })
        .collect();
    out.sort_by(|a, b| b.size.cmp(&a.size));
    out
}

pub fn dir_size(dir: &Path, done: &AtomicU64, cancel: &AtomicBool) -> u64 {
    let mut total = 0;
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let Ok(m) = e.metadata() else { continue };
            if m.is_dir() {
                if m.file_attributes() & REPARSE == 0 {
                    stack.push(e.path());
                }
            } else {
                total += m.len();
                done.fetch_add(m.len(), Ordering::Relaxed);
            }
        }
    }
    total
}

pub fn squarify(sizes: &[u64], area: Rect) -> Vec<Rect> {
    let total: f64 = sizes.iter().map(|&s| s as f64).sum();
    let mut out = Vec::with_capacity(sizes.len());
    if total <= 0.0 || area.area() <= 0.0 {
        return vec![Rect::NOTHING; sizes.len()];
    }
    let scale = area.area() as f64 / total;
    let values: Vec<f64> = sizes.iter().map(|&s| s as f64 * scale).collect();
    let mut rect = area;
    let mut i = 0;
    while i < values.len() {
        let short = rect.width().min(rect.height()) as f64;
        let mut end = i + 1;
        while end < values.len() && worst(&values[i..=end], short) <= worst(&values[i..end], short) {
            end += 1;
        }
        let row = &values[i..end];
        let sum: f64 = row.iter().sum();
        if rect.width() >= rect.height() {
            let w = (sum / rect.height() as f64) as f32;
            let mut y = rect.top();
            for v in row {
                let h = (*v / sum) as f32 * rect.height();
                out.push(Rect::from_min_max(pos2(rect.left(), y), pos2(rect.left() + w, y + h)));
                y += h;
            }
            rect = Rect::from_min_max(pos2(rect.left() + w, rect.top()), rect.max);
        } else {
            let h = (sum / rect.width() as f64) as f32;
            let mut x = rect.left();
            for v in row {
                let w = (*v / sum) as f32 * rect.width();
                out.push(Rect::from_min_max(pos2(x, rect.top()), pos2(x + w, rect.top() + h)));
                x += w;
            }
            rect = Rect::from_min_max(pos2(rect.left(), rect.top() + h), rect.max);
        }
        i = end;
    }
    out
}

fn worst(row: &[f64], short: f64) -> f64 {
    let sum: f64 = row.iter().sum();
    let (min, max) = row.iter().fold((f64::MAX, 0.0f64), |(a, b), &v| (a.min(v), b.max(v)));
    if min <= 0.0 {
        return f64::MAX;
    }
    let s2 = sum * sum;
    let w2 = short * short;
    (w2 * max / s2).max(s2 / (w2 * min))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squarify_fills_area_without_overlap() {
        let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(600.0, 400.0));
        let sizes = [600, 600, 400, 400, 200, 200, 100];
        let rects = squarify(&sizes, area);
        let total: f32 = rects.iter().map(|r| r.area()).sum();
        assert!((total - area.area()).abs() < 1.0);
        for (k, a) in rects.iter().enumerate() {
            assert!(area.expand(0.01).contains_rect(*a));
            for b in &rects[k + 1..] {
                assert!(a.intersect(*b).area() < 0.5 || a.intersect(*b).width() <= 0.0 || a.intersect(*b).height() <= 0.0);
            }
        }
        let ratio = rects[0].width().max(rects[0].height()) / rects[0].width().min(rects[0].height());
        assert!(ratio < 3.0);
    }

    #[test]
    fn scan_sums_sizes() {
        let d = std::env::temp_dir().join(format!("kecks-map-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("big/deep")).unwrap();
        std::fs::write(d.join("big/deep/a.bin"), vec![0u8; 3000]).unwrap();
        std::fs::write(d.join("big/b.bin"), vec![0u8; 1000]).unwrap();
        std::fs::write(d.join("small.bin"), vec![0u8; 500]).unwrap();
        let done = AtomicU64::new(0);
        let blocks = scan(&d, &done, &AtomicBool::new(false));
        assert_eq!(blocks[0].name, "big");
        assert_eq!(blocks[0].size, 4000);
        assert_eq!(blocks[1].size, 500);
        assert_eq!(blocks[0].children[0].name, "deep");
        assert_eq!(blocks[0].children[0].size, 3000);
        assert_eq!(done.load(Ordering::Relaxed), 4500);
        let _ = std::fs::remove_dir_all(d);
    }
}
