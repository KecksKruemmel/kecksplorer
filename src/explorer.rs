use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ, RRF_RT_REG_SZ,
    RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegDeleteValueW, RegGetValueW, RegOpenKeyExW,
    RegSetValueExW,
};
use windows_sys::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};

const VERB: &str = "kexplorer.open";
const OLD_VERB: &str = "kecksplorer.open";
const SHELLS: [&str; 2] = ["Software\\Classes\\Directory\\shell", "Software\\Classes\\Drive\\shell"];
const WIN_E: &str = "Software\\Classes\\CLSID\\{52205fd8-5dfb-447d-801a-d0b52f2e83e1}";

pub fn is_enabled() -> bool {
    get_str(SHELLS[0], "").as_deref() == Some(VERB)
}

pub fn enable(exe: &Path) {
    let exe = exe.display().to_string();
    for shell in SHELLS {
        let verb = format!("{shell}\\{VERB}");
        set_str(&verb, "", "Mit Kexplorer öffnen");
        set_str(&verb, "Icon", &exe);
        set_str(&format!("{verb}\\command"), "", &format!("\"{exe}\" \"%1\""));
        set_str(shell, "", VERB);
    }
    let cmd = format!("{WIN_E}\\shell\\opennewwindow\\command");
    set_str(&cmd, "", &format!("\"{exe}\""));
    set_str(&cmd, "DelegateExecute", "");
    notify();
}

pub fn disable() {
    for shell in SHELLS {
        if get_str(shell, "").as_deref() == Some(VERB) {
            delete_value(shell, "");
        }
        delete_tree(&format!("{shell}\\{VERB}"));
    }
    delete_tree(WIN_E);
    notify();
}

pub fn migrate(exe: &Path) {
    let was = get_str(SHELLS[0], "").as_deref() == Some(OLD_VERB);
    for shell in SHELLS {
        delete_tree(&format!("{shell}\\{OLD_VERB}"));
    }
    if was {
        enable(exe);
    }
}

fn notify() {
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED as i32, SHCNF_IDLIST, std::ptr::null(), std::ptr::null()) };
}

fn wide(s: impl AsRef<OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain(Some(0)).collect()
}

fn name_ptr(name: &[u16]) -> *const u16 {
    if name.len() <= 1 { std::ptr::null() } else { name.as_ptr() }
}

fn get_str(sub: &str, name: &str) -> Option<String> {
    let (sub_w, name_w) = (wide(sub), wide(name));
    let mut buf = [0u16; 1024];
    let mut len = (buf.len() * 2) as u32;
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            sub_w.as_ptr(),
            name_ptr(&name_w),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buf.as_mut_ptr() as *mut _,
            &mut len,
        )
    };
    if rc != 0 {
        return None;
    }
    let n = (len as usize / 2).saturating_sub(1);
    Some(String::from_utf16_lossy(&buf[..n]))
}

fn set_str(sub: &str, name: &str, value: &str) {
    let (sub_w, name_w, data) = (wide(sub), wide(name), wide(value));
    let mut key: HKEY = std::ptr::null_mut();
    unsafe {
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            sub_w.as_ptr(),
            0,
            std::ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            std::ptr::null(),
            &mut key,
            std::ptr::null_mut(),
        ) == 0
        {
            RegSetValueExW(key, name_ptr(&name_w), 0, REG_SZ, data.as_ptr() as *const u8, (data.len() * 2) as u32);
            RegCloseKey(key);
        }
    }
}

fn delete_value(sub: &str, name: &str) {
    let (sub_w, name_w) = (wide(sub), wide(name));
    let mut key: HKEY = std::ptr::null_mut();
    unsafe {
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub_w.as_ptr(), 0, KEY_READ | KEY_WRITE, &mut key) == 0 {
            RegDeleteValueW(key, name_ptr(&name_w));
            RegCloseKey(key);
        }
    }
}

fn delete_tree(sub: &str) {
    unsafe {
        RegDeleteTreeW(HKEY_CURRENT_USER, wide(sub).as_ptr());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn enable_and_disable_roundtrip() {
        assert!(!is_enabled());
        enable(Path::new("C:\\Test\\kexplorer.exe"));
        assert!(is_enabled());
        assert_eq!(get_str(&format!("{}\\{VERB}\\command", SHELLS[1]), "").as_deref(), Some("\"C:\\Test\\kexplorer.exe\" \"%1\""));
        assert_eq!(get_str(&format!("{WIN_E}\\shell\\opennewwindow\\command"), "DelegateExecute").as_deref(), Some(""));
        disable();
        assert!(!is_enabled());
        assert!(get_str(&format!("{WIN_E}\\shell\\opennewwindow\\command"), "").is_none());
        assert!(get_str(&format!("{}\\{VERB}\\command", SHELLS[0]), "").is_none());
    }
}
