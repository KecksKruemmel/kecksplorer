use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex};

use eframe::egui;

pub struct FolderSizes {
    known: HashMap<PathBuf, Option<u64>>,
    queue: Arc<(Mutex<Vec<PathBuf>>, Condvar)>,
    rx: Receiver<(PathBuf, u64)>,
}

impl FolderSizes {
    pub fn new(ctx: egui::Context) -> FolderSizes {
        let queue: Arc<(Mutex<Vec<PathBuf>>, Condvar)> = Arc::default();
        let (tx, rx): (Sender<(PathBuf, u64)>, _) = channel();
        let q = queue.clone();
        std::thread::spawn(move || {
            crate::fsops::background_priority();
            let (lock, cv) = &*q;
            loop {
                let next = {
                    let mut list = lock.lock().unwrap_or_else(|e| e.into_inner());
                    while list.is_empty() {
                        list = cv.wait(list).unwrap_or_else(|e| e.into_inner());
                    }
                    list.pop()
                };
                let Some(dir) = next else { continue };
                let size = crate::treemap::dir_size(&dir, &AtomicU64::new(0), &AtomicBool::new(false));
                if tx.send((dir, size)).is_err() {
                    break;
                }
                ctx.request_repaint();
            }
        });
        FolderSizes { known: HashMap::new(), queue, rx }
    }

    pub fn get(&mut self, dir: &Path) -> Option<u64> {
        while let Ok((p, s)) = self.rx.try_recv() {
            self.known.insert(p, Some(s));
        }
        if let Some(v) = self.known.get(dir) {
            return *v;
        }
        if dir.as_os_str().to_string_lossy().starts_with("\\\\") {
            return None;
        }
        self.known.insert(dir.to_path_buf(), None);
        let (lock, cv) = &*self.queue;
        let mut list = lock.lock().unwrap_or_else(|e| e.into_inner());
        if list.len() > 2000 {
            list.drain(..1000);
        }
        list.push(dir.to_path_buf());
        cv.notify_one();
        None
    }

    pub fn put(&mut self, dir: PathBuf, size: u64) {
        self.known.insert(dir, Some(size));
    }

    pub fn forget_under(&mut self, dir: &Path) {
        self.known.retain(|p, v| v.is_none() || !p.starts_with(dir));
    }
}
