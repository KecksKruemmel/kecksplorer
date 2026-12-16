use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::MetadataExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use windows_sys::Win32::Foundation::{FILETIME, SYSTEMTIME};
use windows_sys::Win32::Storage::FileSystem::{
    GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentThread, SetThreadPriority, THREAD_MODE_BACKGROUND_BEGIN,
};
use windows_sys::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetActiveWindow;
use windows_sys::Win32::UI::Shell::{
    FO_COPY, FO_DELETE, FO_MOVE, FOF_ALLOWUNDO, FOF_RENAMEONCOLLISION, SHFILEOPSTRUCTW,
    SHFileOperationW, SHOP_FILEPATH, SHObjectProperties, ShellExecuteW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

pub const ATTR_HIDDEN: u32 = 0x2;
pub const ATTR_SYSTEM: u32 = 0x4;
pub const ATTR_DIRECTORY: u32 = 0x10;
pub const ATTR_REPARSE: u32 = 0x400;
pub const DRIVE_REMOVABLE: u32 = 2;
pub const DRIVE_FIXED: u32 = 3;
pub const DRIVE_REMOTE: u32 = 4;

#[derive(Clone)]
pub struct DriveInfo {
    pub label: String,
    pub total: u64,
    pub free: u64,
}

#[derive(Clone)]
pub struct Item {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub size: u64,
    pub modified: Option<SystemTime>,
    pub hidden: bool,
    pub drive: Option<DriveInfo>,
}

pub fn list_dir(dir: &Path) -> std::io::Result<Vec<Item>> {
    let mut items = Vec::new();
    for entry in std::fs::read_dir(dir)?.flatten() {
        let Ok(meta) = entry.metadata() else { continue };
        let attrs = meta.file_attributes();
        let is_dir = attrs & ATTR_DIRECTORY != 0;
        items.push(Item {
            name: entry.file_name().to_string_lossy().into_owned(),
            path: entry.path(),
            is_dir,
            size: if is_dir { 0 } else { meta.len() },
            modified: meta.modified().ok(),
            hidden: attrs & (ATTR_HIDDEN | ATTR_SYSTEM) != 0,
            drive: None,
        });
    }
    Ok(items)
}

pub fn drives() -> Vec<(PathBuf, u32)> {
    let mask = unsafe { GetLogicalDrives() };
    (0..26u8)
        .filter(|i| mask & (1 << i) != 0)
        .map(|i| {
            let root = format!("{}:\\", (b'A' + i) as char);
            let kind = unsafe { GetDriveTypeW(wide(&root).as_ptr()) };
            (PathBuf::from(root), kind)
        })
        .collect()
}

pub fn onedrive_roots() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    for var in ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"] {
        if let Some(p) = std::env::var_os(var).map(PathBuf::from)
            && p.is_dir()
            && !out.contains(&p)
        {
            out.push(p);
        }
    }
    out
}

pub fn drive_items() -> Vec<Item> {
    drives()
        .into_iter()
        .map(|(path, kind)| {
            let info = drive_info(&path, kind);
            Item {
                name: path.display().to_string(),
                path,
                is_dir: true,
                size: 0,
                modified: None,
                hidden: false,
                drive: Some(info),
            }
        })
        .collect()
}

fn drive_info(root: &Path, kind: u32) -> DriveInfo {
    let w = wide(root);
    let mut label = [0u16; 261];
    let (mut avail, mut total, mut free) = (0u64, 0u64, 0u64);
    unsafe {
        GetVolumeInformationW(
            w.as_ptr(),
            label.as_mut_ptr(),
            label.len() as u32,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            0,
        );
        GetDiskFreeSpaceExW(w.as_ptr(), &mut avail, &mut total, &mut free);
    }
    let end = label.iter().position(|&c| c == 0).unwrap_or(0);
    let mut label = String::from_utf16_lossy(&label[..end]);
    if label.is_empty() {
        label = match kind {
            DRIVE_FIXED => "Lokaler Datenträger",
            DRIVE_REMOTE => "Netzlaufwerk",
            DRIVE_REMOVABLE => "Wechseldatenträger",
            _ => "Laufwerk",
        }
        .into();
    }
    DriveInfo {
        label,
        total,
        free: avail,
    }
}

pub fn wide(s: impl AsRef<OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain(Some(0)).collect()
}

fn multi_wide(paths: &[PathBuf]) -> Vec<u16> {
    let mut out: Vec<u16> = Vec::new();
    for p in paths {
        out.extend(p.as_os_str().encode_wide());
        out.push(0);
    }
    out.push(0);
    out
}

fn shell_execute(path: &Path, verb: &str) {
    let file = wide(path);
    let verb = wide(verb);
    unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        );
    }
}

pub fn open(path: &Path) {
    shell_execute(path, "open");
}

pub fn open_with(path: &Path) {
    shell_execute(path, "openas");
}

pub fn properties(path: &Path) {
    let w = wide(path);
    unsafe {
        SHObjectProperties(GetActiveWindow(), SHOP_FILEPATH as u32, w.as_ptr(), std::ptr::null());
    }
}

pub fn show_in_system_explorer(path: &Path) {
    let _ = std::process::Command::new("explorer.exe")
        .raw_arg(format!("/select,\"{}\"", path.display()))
        .spawn();
}

pub fn open_terminal(dir: &Path) {
    let _ = std::process::Command::new("powershell.exe")
        .arg("-NoExit")
        .current_dir(dir)
        .creation_flags(0x0000_0010)
        .spawn();
}

fn file_op(func: u32, from: &[PathBuf], to: Option<&Path>, flags: u32) -> bool {
    if from.is_empty() {
        return false;
    }
    let from = multi_wide(from);
    let to = to.map(|t| multi_wide(&[t.to_path_buf()]));
    let mut op: SHFILEOPSTRUCTW = unsafe { std::mem::zeroed() };
    op.hwnd = unsafe { GetActiveWindow() };
    op.wFunc = func;
    op.pFrom = from.as_ptr();
    op.pTo = to.as_ref().map_or(std::ptr::null(), |t| t.as_ptr());
    op.fFlags = flags as u16;
    let rc = unsafe { SHFileOperationW(&mut op) };
    rc == 0 && op.fAnyOperationsAborted == 0
}

pub fn recycle(paths: &[PathBuf]) -> bool {
    file_op(FO_DELETE, paths, None, FOF_ALLOWUNDO as u32)
}

pub fn transfer(paths: &[PathBuf], dest: &Path, cut: bool) -> bool {
    let same_dir = paths.iter().all(|p| p.parent() == Some(dest));
    if cut && same_dir {
        return true;
    }
    let mut flags = FOF_ALLOWUNDO as u32;
    if same_dir {
        flags |= FOF_RENAMEONCOLLISION as u32;
    }
    file_op(if cut { FO_MOVE } else { FO_COPY }, paths, Some(dest), flags)
}

pub fn background_priority() {
    unsafe {
        SetThreadPriority(GetCurrentThread(), THREAD_MODE_BACKGROUND_BEGIN);
    }
}

pub fn new_folder(dir: &Path) -> std::io::Result<PathBuf> {
    let mut candidate = dir.join("Neuer Ordner");
    let mut n = 2;
    while candidate.exists() {
        candidate = dir.join(format!("Neuer Ordner ({n})"));
        n += 1;
    }
    std::fs::create_dir(&candidate)?;
    Ok(candidate)
}

pub fn rename(path: &Path, new_name: &str) -> std::io::Result<PathBuf> {
    let new_name = new_name.trim();
    if new_name.is_empty() || new_name.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|']) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Ungültiger Name",
        ));
    }
    let target = path.with_file_name(new_name);
    if target.exists() && !target.as_os_str().eq_ignore_ascii_case(path.as_os_str()) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "Name existiert bereits",
        ));
    }
    std::fs::rename(path, &target)?;
    Ok(target)
}

pub fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = bytes as f64;
    let mut u = 0;
    while v >= 1024.0 && u < UNITS.len() - 1 {
        v /= 1024.0;
        u += 1;
    }
    if u == 0 {
        format!("{bytes} B")
    } else {
        format!("{v:.1} {}", UNITS[u]).replace('.', ",")
    }
}

pub fn format_time(t: SystemTime) -> String {
    let Ok(d) = t.duration_since(UNIX_EPOCH) else {
        return String::new();
    };
    let ticks = (d.as_secs() + 11_644_473_600) * 10_000_000 + u64::from(d.subsec_nanos() / 100);
    let ft = FILETIME {
        dwLowDateTime: ticks as u32,
        dwHighDateTime: (ticks >> 32) as u32,
    };
    let mut utc: SYSTEMTIME = unsafe { std::mem::zeroed() };
    let mut local: SYSTEMTIME = unsafe { std::mem::zeroed() };
    unsafe {
        if FileTimeToSystemTime(&ft, &mut utc) == 0
            || SystemTimeToTzSpecificLocalTime(std::ptr::null(), &utc, &mut local) == 0
        {
            return String::new();
        }
    }
    format!(
        "{:02}.{:02}.{} {:02}:{:02}",
        local.wDay, local.wMonth, local.wYear, local.wHour, local.wMinute
    )
}

pub fn iso_date(t: SystemTime) -> String {
    let s = format_time(t);
    match (s.get(0..2), s.get(3..5), s.get(6..10)) {
        (Some(d), Some(m), Some(y)) => format!("{y}-{m}-{d}"),
        _ => String::new(),
    }
}

pub fn extension(name: &str) -> String {
    Path::new(name)
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

pub fn type_label(item: &Item) -> String {
    if item.drive.is_some() {
        return "Laufwerk".into();
    }
    if item.is_dir {
        return "Ordner".into();
    }
    match extension(&item.name) {
        e if e.is_empty() => "Datei".into(),
        e => e.to_uppercase(),
    }
}

pub fn is_text(name: &str) -> bool {
    matches!(
        extension(name).as_str(),
        "txt" | "md" | "log" | "json" | "toml" | "yaml" | "yml" | "ini" | "cfg" | "conf" | "xml"
            | "csv" | "rs" | "py" | "js" | "ts" | "tsx" | "jsx" | "lua" | "luau" | "java" | "kt"
            | "c" | "h" | "cpp" | "hpp" | "cs" | "go" | "sh" | "ps1" | "bat" | "cmd" | "html"
            | "css" | "scss" | "sql" | "gitignore" | "env" | "properties" | "gradle" | "mcmeta"
    )
}

pub fn read_text_preview(path: &Path, max_bytes: usize, max_lines: usize) -> Option<String> {
    use std::io::Read;
    let mut buf = Vec::with_capacity(max_bytes);
    std::fs::File::open(path)
        .ok()?
        .take(max_bytes as u64)
        .read_to_end(&mut buf)
        .ok()?;
    if buf.contains(&0) {
        return None;
    }
    let text = String::from_utf8_lossy(&buf);
    Some(text.lines().take(max_lines).collect::<Vec<_>>().join("\n"))
}

pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let dir = base.join("Kexplorer");
    let old = base.join("Kecksplorer");
    if !dir.exists() && old.exists() && std::fs::rename(&old, &dir).is_err() {
        return old;
    }
    dir
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        assert_eq!(format_size(512), "512 B");
        assert_eq!(format_size(1536), "1,5 KB");
        assert_eq!(format_size(5 * 1024 * 1024 * 1024), "5,0 GB");
    }

    #[test]
    fn rename_rejects_bad_names() {
        let p = Path::new("C:\\nope\\a.txt");
        assert!(rename(p, "a/b").is_err());
        assert!(rename(p, "  ").is_err());
    }

    #[test]
    fn text_detection() {
        assert!(is_text("main.RS"));
        assert!(!is_text("bild.png"));
        assert_eq!(extension("Archiv.TAR.GZ"), "gz");
    }

    #[test]
    fn copy_into_folder() {
        let base = std::env::temp_dir().join(format!("kexplorer-op-{}", std::process::id()));
        let (src, dst) = (base.join("src"), base.join("dst"));
        std::fs::create_dir_all(&src).unwrap();
        std::fs::create_dir_all(&dst).unwrap();
        std::fs::write(src.join("a.txt"), "hallo").unwrap();
        assert!(transfer(&[src.join("a.txt")], &dst, false));
        assert_eq!(std::fs::read_to_string(dst.join("a.txt")).unwrap(), "hallo");
        assert!(transfer(&[dst.join("a.txt")], &dst, false));
        assert_eq!(std::fs::read_dir(&dst).unwrap().count(), 2);
        assert!(transfer(&[src.join("a.txt")], &base, true));
        assert!(!src.join("a.txt").exists() && base.join("a.txt").exists());
        std::fs::remove_dir_all(&base).unwrap();
    }
}
