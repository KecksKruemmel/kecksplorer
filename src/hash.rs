use std::collections::HashMap;
use std::io::Read;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use windows_sys::Win32::Security::Cryptography::{
    BCRYPT_HASH_HANDLE, BCRYPT_SHA256_ALG_HANDLE, BCryptCreateHash, BCryptDestroyHash, BCryptFinishHash,
    BCryptHashData,
};

const REPARSE: u32 = 0x400;
const PARTIAL: u64 = 64 * 1024;

struct Sha256(BCRYPT_HASH_HANDLE);

impl Sha256 {
    fn new() -> Sha256 {
        let mut h: BCRYPT_HASH_HANDLE = std::ptr::null_mut();
        unsafe { BCryptCreateHash(BCRYPT_SHA256_ALG_HANDLE, &mut h, std::ptr::null_mut(), 0, std::ptr::null(), 0, 0) };
        Sha256(h)
    }

    fn update(&mut self, data: &[u8]) {
        for chunk in data.chunks(u32::MAX as usize) {
            unsafe { BCryptHashData(self.0, chunk.as_ptr(), chunk.len() as u32, 0) };
        }
    }

    fn finish(self) -> String {
        let mut out = [0u8; 32];
        unsafe { BCryptFinishHash(self.0, out.as_mut_ptr(), 32, 0) };
        out.iter().map(|b| format!("{b:02x}")).collect()
    }
}

impl Drop for Sha256 {
    fn drop(&mut self) {
        unsafe { BCryptDestroyHash(self.0) };
    }
}

#[cfg(test)]
pub fn bytes(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    h.finish()
}

pub fn file(path: &Path, limit: Option<u64>, done: &AtomicU64, cancel: &AtomicBool) -> std::io::Result<String> {
    let mut f = std::fs::File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    let mut left = limit.unwrap_or(u64::MAX);
    while left > 0 {
        if cancel.load(Ordering::Relaxed) {
            return Err(std::io::Error::new(std::io::ErrorKind::Interrupted, "Abgebrochen"));
        }
        let want = buf.len().min(left.min(usize::MAX as u64) as usize);
        let n = f.read(&mut buf[..want])?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
        done.fetch_add(n as u64, Ordering::Relaxed);
        left -= n as u64;
    }
    Ok(h.finish())
}

pub struct Dupes {
    pub size: u64,
    pub files: Vec<PathBuf>,
}

pub fn find_duplicates(root: &Path, min_size: u64, scanned: &AtomicU64, cancel: &AtomicBool) -> Vec<Dupes> {
    let mut by_size: HashMap<u64, Vec<PathBuf>> = HashMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(d) = stack.pop() {
        if cancel.load(Ordering::Relaxed) {
            return Vec::new();
        }
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let Ok(m) = e.metadata() else { continue };
            if m.file_attributes() & REPARSE != 0 {
                continue;
            }
            if m.is_dir() {
                stack.push(e.path());
            } else if m.len() >= min_size {
                by_size.entry(m.len()).or_default().push(e.path());
                scanned.fetch_add(1, Ordering::Relaxed);
            }
        }
    }
    let sink = AtomicU64::new(0);
    let mut groups = Vec::new();
    for (size, paths) in by_size.into_iter().filter(|(_, p)| p.len() > 1) {
        let partial = regroup(paths, Some(PARTIAL), &sink, cancel);
        for group in partial {
            let full = if size <= PARTIAL { vec![group] } else { regroup(group, None, &sink, cancel) };
            for mut files in full {
                files.sort();
                groups.push(Dupes { size, files });
            }
        }
        if cancel.load(Ordering::Relaxed) {
            return Vec::new();
        }
    }
    groups.sort_by(|a, b| (b.size * (b.files.len() as u64 - 1)).cmp(&(a.size * (a.files.len() as u64 - 1))));
    groups
}

fn regroup(paths: Vec<PathBuf>, limit: Option<u64>, done: &AtomicU64, cancel: &AtomicBool) -> Vec<Vec<PathBuf>> {
    let mut map: HashMap<String, Vec<PathBuf>> = HashMap::new();
    for p in paths {
        if let Ok(h) = file(&p, limit, done, cancel) {
            map.entry(h).or_default().push(p);
        }
    }
    map.into_values().filter(|g| g.len() > 1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_known_value() {
        assert_eq!(bytes(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[test]
    fn finds_only_real_duplicates() {
        let d = std::env::temp_dir().join(format!("kecks-dupes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("sub")).unwrap();
        let big: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
        let mut other = big.clone();
        *other.last_mut().unwrap() ^= 1;
        std::fs::write(d.join("a.bin"), &big).unwrap();
        std::fs::write(d.join("sub/b.bin"), &big).unwrap();
        std::fs::write(d.join("c.bin"), &other).unwrap();
        std::fs::write(d.join("x.txt"), "gleich").unwrap();
        std::fs::write(d.join("sub/y.txt"), "gleich").unwrap();
        let groups = find_duplicates(&d, 1, &AtomicU64::new(0), &AtomicBool::new(false));
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].size, 200_000);
        assert_eq!(groups[0].files, vec![d.join("a.bin"), d.join("sub").join("b.bin")]);
        assert_eq!(groups[1].files.len(), 2);
        let _ = std::fs::remove_dir_all(d);
    }
}
