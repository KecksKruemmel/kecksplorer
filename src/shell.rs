use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Condvar, Mutex};

use eframe::egui::{self, ColorImage};
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, GetDIBits, GetObjectW, HBITMAP, HGDIOBJ,
};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::UI::Shell::{
    IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY,
    SIIGBF_RESIZETOFIT,
};
use windows::core::HSTRING;

pub struct Loaded {
    pub key: String,
    pub image: Option<ColorImage>,
}

struct Job {
    key: String,
    path: PathBuf,
    size: i32,
    icon_only: bool,
}

type Queue = Arc<(Mutex<VecDeque<Job>>, Condvar)>;

pub struct Loader {
    queue: Queue,
    rx: Receiver<Loaded>,
    pending: HashSet<String>,
}

impl Loader {
    pub fn new(ctx: egui::Context, threads: usize) -> Loader {
        let queue: Queue = Arc::new((Mutex::new(VecDeque::new()), Condvar::new()));
        let (tx, rx) = channel();
        for _ in 0..threads {
            let queue = queue.clone();
            let tx = tx.clone();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                unsafe {
                    let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
                }
                loop {
                    let job = {
                        let (lock, cvar) = &*queue;
                        let mut q = lock.lock().unwrap_or_else(|e| e.into_inner());
                        loop {
                            if let Some(job) = q.pop_back() {
                                break job;
                            }
                            q = cvar.wait(q).unwrap_or_else(|e| e.into_inner());
                        }
                    };
                    let image = shell_image(&job.path, job.size, job.icon_only);
                    if tx.send(Loaded { key: job.key, image }).is_err() {
                        return;
                    }
                    ctx.request_repaint();
                }
            });
        }
        Loader {
            queue,
            rx,
            pending: HashSet::new(),
        }
    }

    pub fn request(&mut self, key: &str, path: &Path, size: i32, icon_only: bool) {
        if !self.pending.insert(key.to_string()) {
            return;
        }
        let (lock, cvar) = &*self.queue;
        lock.lock().unwrap_or_else(|e| e.into_inner()).push_back(Job {
            key: key.to_string(),
            path: path.to_path_buf(),
            size,
            icon_only,
        });
        cvar.notify_one();
    }

    pub fn poll(&mut self) -> Vec<Loaded> {
        let done: Vec<Loaded> = self.rx.try_iter().collect();
        for d in &done {
            self.pending.remove(&d.key);
        }
        done
    }

    pub fn drop_queued(&mut self) {
        let (lock, _) = &*self.queue;
        let mut q = lock.lock().unwrap_or_else(|e| e.into_inner());
        for job in q.drain(..) {
            self.pending.remove(&job.key);
        }
    }
}

fn shell_image(path: &Path, size: i32, icon_only: bool) -> Option<ColorImage> {
    unsafe {
        let factory: IShellItemImageFactory =
            SHCreateItemFromParsingName(&HSTRING::from(path.to_string_lossy().replace('/', "\\")), None).ok()?;
        let flags = if icon_only {
            SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK
        } else {
            SIIGBF_RESIZETOFIT | SIIGBF_BIGGERSIZEOK
        };
        let bmp = factory.GetImage(SIZE { cx: size, cy: size }, flags).ok()?;
        let image = bitmap_to_image(bmp);
        let _ = DeleteObject(HGDIOBJ(bmp.0));
        image
    }
}

unsafe fn bitmap_to_image(bmp: HBITMAP) -> Option<ColorImage> {
    unsafe {
        let mut bm = BITMAP::default();
        if GetObjectW(
            HGDIOBJ(bmp.0),
            std::mem::size_of::<BITMAP>() as i32,
            Some(&mut bm as *mut BITMAP as *mut _),
        ) == 0
        {
            return None;
        }
        let (w, h) = (bm.bmWidth.max(0) as usize, bm.bmHeight.unsigned_abs() as usize);
        if w == 0 || h == 0 || w > 4096 || h > 4096 {
            return None;
        }
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w as i32,
                biHeight: -(h as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut buf = vec![0u8; w * h * 4];
        let dc = CreateCompatibleDC(None);
        let lines = GetDIBits(
            dc,
            bmp,
            0,
            h as u32,
            Some(buf.as_mut_ptr() as *mut _),
            &mut info,
            DIB_RGB_COLORS,
        );
        let _ = DeleteDC(dc);
        if lines == 0 {
            return None;
        }
        Some(bgra_to_image(w, h, buf))
    }
}

fn bgra_to_image(w: usize, h: usize, mut buf: Vec<u8>) -> ColorImage {
    let has_alpha = buf.chunks_exact(4).any(|p| p[3] != 0);
    for p in buf.chunks_exact_mut(4) {
        p.swap(0, 2);
        if !has_alpha {
            p[3] = 255;
        }
    }
    ColorImage::from_rgba_premultiplied([w, h], &buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bgra_conversion() {
        let img = bgra_to_image(1, 1, vec![10, 20, 30, 0]);
        assert_eq!(img.pixels()[0], egui::Color32::from_rgb(30, 20, 10));
    }

    #[test]
    fn folder_icon_loads() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        let img = shell_image(&std::env::temp_dir(), 48, true).expect("icon");
        assert!(img.resolution()[0] >= 16 && img.resolution()[1] >= 16);
    }
}
