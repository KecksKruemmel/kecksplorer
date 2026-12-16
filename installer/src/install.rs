use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};

use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoTaskMemFree, IPersistFile,
};
use windows::Win32::UI::Shell::{
    FOLDERID_Desktop, FOLDERID_Programs, IShellLinkW, KF_FLAG_DEFAULT, SHGetKnownFolderPath,
    ShellLink,
};
use windows::core::{GUID, HSTRING, Interface};
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_WRITE, REG_DWORD, REG_OPTION_NON_VOLATILE, REG_SZ, RegCloseKey,
    RegCreateKeyExW, RegDeleteTreeW, RegSetValueExW,
};
use windows_sys::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Kexplorer";
const MENU_KEYS: [&str; 3] = [
    "Software\\Classes\\Directory\\shell\\Kexplorer",
    "Software\\Classes\\Directory\\Background\\shell\\Kexplorer",
    "Software\\Classes\\Drive\\shell\\Kexplorer",
];

const OLD_KEYS: [&str; 4] = [
    "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Kecksplorer",
    "Software\\Classes\\Directory\\shell\\Kecksplorer",
    "Software\\Classes\\Directory\\Background\\shell\\Kecksplorer",
    "Software\\Classes\\Drive\\shell\\Kecksplorer",
];

fn old_install_dir() -> PathBuf {
    install_dir().with_file_name("Kecksplorer")
}

fn remove_old_exe() -> Result<(), String> {
    let exe = old_install_dir().join("kecksplorer.exe");
    if std::fs::remove_file(&exe).is_err() && exe.exists() {
        return Err("Kecksplorer läuft noch. Bitte schließen und erneut versuchen.".into());
    }
    Ok(())
}

fn remove_old_entries() {
    for folder in [&FOLDERID_Programs, &FOLDERID_Desktop] {
        if let Some(dir) = known_folder(folder) {
            let _ = std::fs::remove_file(dir.join("Kecksplorer.lnk"));
        }
    }
    for key in OLD_KEYS {
        delete_tree(key);
    }
    let _ = std::fs::remove_dir_all(old_install_dir());
}

pub struct Options {
    pub start_menu: bool,
    pub desktop: bool,
    pub context_menu: bool,
    pub launch: bool,
}

pub fn install_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("Programs").join("Kexplorer")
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

pub fn is_installed() -> bool {
    install_dir().join("kexplorer.exe").exists() || old_install_dir().join("kecksplorer.exe").exists()
}

pub fn install(payload: &[u8], opts: &Options) -> Result<PathBuf, String> {
    remove_old_exe()?;
    let dir = install_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("Ordner anlegen fehlgeschlagen: {e}"))?;
    let exe = dir.join("kexplorer.exe");
    let tmp = dir.join("kexplorer.exe.neu");
    std::fs::write(&tmp, payload).map_err(|e| format!("Schreiben fehlgeschlagen: {e}"))?;
    if std::fs::rename(&tmp, &exe).is_err() {
        let _ = std::fs::remove_file(&tmp);
        return Err("Kexplorer läuft noch. Bitte schließen und erneut versuchen.".into());
    }

    let uninstaller = dir.join("uninstall.exe");
    if let Ok(me) = std::env::current_exe()
        && !same_file(&me, &uninstaller)
    {
        std::fs::copy(&me, &uninstaller).map_err(|e| format!("Deinstallation anlegen fehlgeschlagen: {e}"))?;
    }

    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    data_dir();
    crate::explorer::migrate(&exe);
    remove_old_entries();
    let start_lnk = known_folder(&FOLDERID_Programs).map(|p| p.join("Kexplorer.lnk"));
    let desk_lnk = known_folder(&FOLDERID_Desktop).map(|p| p.join("Kexplorer.lnk"));
    if let Some(lnk) = &start_lnk {
        if opts.start_menu {
            shortcut(&exe, &dir, lnk)?;
        } else {
            let _ = std::fs::remove_file(lnk);
        }
    }
    if let Some(lnk) = &desk_lnk {
        if opts.desktop {
            shortcut(&exe, &dir, lnk)?;
        } else {
            let _ = std::fs::remove_file(lnk);
        }
    }

    let exe_s = exe.display().to_string();
    let size_kb = (payload.len() as u32 + 1023) / 1024 * 2;
    set_str(UNINSTALL_KEY, "DisplayName", "Kexplorer");
    set_str(UNINSTALL_KEY, "DisplayVersion", VERSION);
    set_str(UNINSTALL_KEY, "Publisher", "KecksKruemmel");
    set_str(UNINSTALL_KEY, "DisplayIcon", &exe_s);
    set_str(UNINSTALL_KEY, "InstallLocation", &dir.display().to_string());
    set_str(UNINSTALL_KEY, "URLInfoAbout", "https://github.com/KecksKruemmel/kecksplorer");
    set_str(UNINSTALL_KEY, "UninstallString", &format!("\"{}\" --uninstall", uninstaller.display()));
    set_dword(UNINSTALL_KEY, "EstimatedSize", size_kb);
    set_dword(UNINSTALL_KEY, "NoModify", 1);
    set_dword(UNINSTALL_KEY, "NoRepair", 1);

    for key in MENU_KEYS {
        delete_tree(key);
    }
    if opts.context_menu {
        for (key, arg) in MENU_KEYS.iter().zip(["%1", "%V", "%1"]) {
            set_str(key, "", "Mit Kexplorer öffnen");
            set_str(key, "Icon", &exe_s);
            set_str(&format!("{key}\\command"), "", &format!("\"{exe_s}\" \"{arg}\""));
        }
    }
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED as i32, SHCNF_IDLIST, std::ptr::null(), std::ptr::null()) };

    if opts.launch {
        let _ = std::process::Command::new(&exe).spawn();
    }
    Ok(exe)
}

pub fn uninstall(remove_data: bool) -> Result<(), String> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    for folder in [&FOLDERID_Programs, &FOLDERID_Desktop] {
        if let Some(dir) = known_folder(folder) {
            let _ = std::fs::remove_file(dir.join("Kexplorer.lnk"));
        }
    }
    for key in MENU_KEYS {
        delete_tree(key);
    }
    delete_tree(UNINSTALL_KEY);
    crate::explorer::disable();
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED as i32, SHCNF_IDLIST, std::ptr::null(), std::ptr::null()) };

    let dir = install_dir();
    if std::fs::remove_file(dir.join("kexplorer.exe")).is_err() && dir.join("kexplorer.exe").exists() {
        return Err("Kexplorer läuft noch. Bitte schließen und erneut versuchen.".into());
    }
    if remove_data {
        let _ = std::fs::remove_dir_all(data_dir());
    }
    let _ = std::process::Command::new("cmd.exe")
        .raw_arg(format!(
            "/C ping 127.0.0.1 -n 3 > nul & rmdir /S /Q \"{}\"",
            dir.display()
        ))
        .creation_flags(0x0800_0000 | 0x0000_0008)
        .spawn();
    Ok(())
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(x), Ok(y)) => x == y,
        _ => false,
    }
}

fn known_folder(id: &GUID) -> Option<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const _));
        s.map(PathBuf::from)
    }
}

fn shortcut(target: &Path, dir: &Path, lnk: &Path) -> Result<(), String> {
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)
            .map_err(|e| format!("Verknüpfung: {e}"))?;
        let target_h = HSTRING::from(target.as_os_str());
        let _ = link.SetPath(&target_h);
        let _ = link.SetWorkingDirectory(&HSTRING::from(dir.as_os_str()));
        let _ = link.SetDescription(&HSTRING::from("Schneller Datei-Explorer"));
        let _ = link.SetIconLocation(&target_h, 0);
        let file: IPersistFile = link.cast().map_err(|e| format!("Verknüpfung: {e}"))?;
        file.Save(&HSTRING::from(lnk.as_os_str()), true)
            .map_err(|e| format!("Verknüpfung speichern: {e}"))
    }
}

fn wide(s: impl AsRef<OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain(Some(0)).collect()
}

fn with_key(sub: &str, f: impl FnOnce(HKEY)) {
    let mut key: HKEY = std::ptr::null_mut();
    let rc = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            wide(sub).as_ptr(),
            0,
            std::ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            std::ptr::null(),
            &mut key,
            std::ptr::null_mut(),
        )
    };
    if rc == 0 {
        f(key);
        unsafe { RegCloseKey(key) };
    }
}

fn set_str(sub: &str, name: &str, value: &str) {
    let data = wide(value);
    let name_w = wide(name);
    with_key(sub, |key| unsafe {
        RegSetValueExW(
            key,
            if name.is_empty() { std::ptr::null() } else { name_w.as_ptr() },
            0,
            REG_SZ,
            data.as_ptr() as *const u8,
            (data.len() * 2) as u32,
        );
    });
}

fn set_dword(sub: &str, name: &str, value: u32) {
    let name_w = wide(name);
    with_key(sub, |key| unsafe {
        RegSetValueExW(key, name_w.as_ptr(), 0, REG_DWORD, &value as *const u32 as *const u8, 4);
    });
}

fn delete_tree(sub: &str) {
    unsafe {
        RegDeleteTreeW(HKEY_CURRENT_USER, wide(sub).as_ptr());
    }
}
