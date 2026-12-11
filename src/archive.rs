use std::collections::BTreeMap;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::fsops::Item;

const EXTS: [&str; 11] = ["zip", "7z", "rar", "tar", "gz", "tgz", "bz2", "xz", "tbz2", "txz", "cab"];
const NO_WINDOW: u32 = 0x0800_0000;

pub struct Entry {
    pub name: String,
    pub size: u64,
    pub is_dir: bool,
}

pub fn is_archive(path: &Path) -> bool {
    path.extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .is_some_and(|e| EXTS.contains(&e.as_str()))
}

pub fn split(path: &Path) -> Option<(PathBuf, String)> {
    for a in path.ancestors() {
        if is_archive(a) && a.is_file() {
            let inner = path.strip_prefix(a).ok()?.to_string_lossy().replace('\\', "/");
            return Some((a.to_path_buf(), inner.trim_matches('/').to_string()));
        }
    }
    None
}

fn tar() -> Command {
    let dir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let mut c = Command::new(format!("{dir}\\System32\\tar.exe"));
    c.creation_flags(NO_WINDOW);
    c
}

fn run(cmd: &mut Command) -> Result<Vec<u8>, String> {
    let out = cmd.output().map_err(|e| format!("tar.exe nicht gefunden: {e}"))?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(String::from_utf8_lossy(&out.stderr).lines().next().unwrap_or("Archiv-Fehler").to_string())
    }
}

pub fn list(archive: &Path) -> Result<Vec<Entry>, String> {
    let out = run(tar().arg("-tvf").arg(archive))?;
    Ok(parse_listing(&String::from_utf8_lossy(&out)))
}

pub fn parse_listing(text: &str) -> Vec<Entry> {
    text.lines()
        .filter_map(|line| {
            let mut rest = line;
            let mut fields = Vec::new();
            for _ in 0..8 {
                rest = rest.trim_start();
                let end = rest.find(char::is_whitespace)?;
                fields.push(&rest[..end]);
                rest = &rest[end..];
            }
            let size = fields[4].parse().ok()?;
            let name = rest.trim_start().trim_end_matches(['\r', '\n']);
            let is_dir = fields[0].starts_with('d') || name.ends_with('/');
            let name = name.trim_end_matches('/').to_string();
            (!name.is_empty()).then_some(Entry { name, size, is_dir })
        })
        .collect()
}

pub fn children(archive: &Path, entries: &[Entry], inner: &str) -> Vec<Item> {
    let prefix = if inner.is_empty() { String::new() } else { format!("{inner}/") };
    let mut found: BTreeMap<String, (bool, u64)> = BTreeMap::new();
    for e in entries {
        let Some(rest) = e.name.strip_prefix(&prefix) else { continue };
        if rest.is_empty() {
            continue;
        }
        match rest.split_once('/') {
            Some((dir, _)) => {
                found.entry(dir.to_string()).or_insert((true, 0));
            }
            None => {
                found.insert(rest.to_string(), (e.is_dir, e.size));
            }
        }
    }
    let base = archive.join(inner.replace('/', "\\"));
    found
        .into_iter()
        .map(|(name, (is_dir, size))| Item {
            path: base.join(&name),
            name,
            is_dir,
            size,
            modified: None,
            hidden: false,
            drive: None,
        })
        .collect()
}

pub fn extract(archive: &Path, dest: &Path, members: &[String]) -> Result<(), String> {
    std::fs::create_dir_all(dest).map_err(|e| e.to_string())?;
    run(tar().arg("-xf").arg(archive).arg("-C").arg(dest).args(members)).map(|_| ())
}

pub fn extract_temp(path: &Path) -> Result<PathBuf, String> {
    let (archive, inner) = split(path).ok_or("Kein Archiv")?;
    let mut h: u64 = 1469598103934665603;
    for b in archive.to_string_lossy().bytes() {
        h = (h ^ b as u64).wrapping_mul(1099511628211);
    }
    let dest = std::env::temp_dir().join("Kecksplorer").join(format!("{h:x}"));
    extract(&archive, &dest, &[inner.clone()])?;
    Ok(dest.join(inner.replace('/', "\\")))
}

pub fn create_zip(target: &Path, base: &Path, names: &[String]) -> Result<(), String> {
    run(tar().arg("-a").arg("-c").arg("-f").arg(target).arg("-C").arg(base).args(names)).map(|_| ())
}

pub fn free_name(dir: &Path, stem: &str, ext: &str) -> PathBuf {
    let first = dir.join(format!("{stem}{ext}"));
    if !first.exists() {
        return first;
    }
    (2..).map(|i| dir.join(format!("{stem} ({i}){ext}"))).find(|p| !p.exists()).unwrap_or(first)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listing_and_children() {
        let text = "drwxr-xr-x  0 0      0           0 Dec 11 17:22 Fotos/\n\
                    -rw-rw-rw-  0 0      0        1234 Dec 11 17:22 Fotos/Mein Bild.jpg\n\
                    -rw-rw-rw-  0 0      0          10 Dec 11  2025 Code/src/main.rs\n\
                    -rw-rw-rw-  0 0      0           7 Dec 11 17:22 liesmich.txt\n";
        let entries = parse_listing(text);
        assert_eq!(entries.len(), 4);
        assert_eq!(entries[1].name, "Fotos/Mein Bild.jpg");
        assert_eq!(entries[1].size, 1234);
        let root = children(Path::new("C:\\a.zip"), &entries, "");
        let names: Vec<(&str, bool)> = root.iter().map(|i| (i.name.as_str(), i.is_dir)).collect();
        assert_eq!(names, [("Code", true), ("Fotos", true), ("liesmich.txt", false)]);
        let fotos = children(Path::new("C:\\a.zip"), &entries, "Fotos");
        assert_eq!(fotos[0].path, PathBuf::from("C:\\a.zip\\Fotos\\Mein Bild.jpg"));
    }

    #[test]
    fn zip_roundtrip_with_tar() {
        let d = std::env::temp_dir().join(format!("kecks-zip-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("src/inner")).unwrap();
        std::fs::write(d.join("src/inner/a.txt"), "hallo").unwrap();
        let zip = d.join("test.zip");
        create_zip(&zip, &d.join("src"), &["inner".into()]).unwrap();
        assert!(is_archive(&zip));
        let (a, inner) = split(&zip.join("inner").join("a.txt")).unwrap();
        assert_eq!((a, inner.as_str()), (zip.clone(), "inner/a.txt"));
        let entries = list(&zip).unwrap();
        assert!(entries.iter().any(|e| e.name == "inner/a.txt" && e.size == 5));
        extract(&zip, &d.join("out"), &[]).unwrap();
        assert_eq!(std::fs::read_to_string(d.join("out/inner/a.txt")).unwrap(), "hallo");
        let _ = std::fs::remove_dir_all(d);
    }
}
