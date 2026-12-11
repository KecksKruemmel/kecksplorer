use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::PathBuf;

use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, RegisterClipboardFormatW,
    SetClipboardData,
};
use windows_sys::Win32::System::Memory::{
    GMEM_MOVEABLE, GMEM_ZEROINIT, GlobalAlloc, GlobalLock, GlobalUnlock,
};
use windows_sys::Win32::System::Ole::CF_HDROP;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetActiveWindow;
use windows_sys::Win32::UI::Shell::{DROPFILES, DragQueryFileW};

const DROPEFFECT_COPY: u32 = 1;
const DROPEFFECT_MOVE: u32 = 2;

fn drop_effect_format() -> u32 {
    let name = crate::fsops::wide("Preferred DropEffect");
    unsafe { RegisterClipboardFormatW(name.as_ptr()) }
}

struct Open;

impl Open {
    fn new() -> Option<Open> {
        (unsafe { OpenClipboard(GetActiveWindow()) } != 0).then_some(Open)
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        unsafe { CloseClipboard() };
    }
}

pub fn set_files(paths: &[PathBuf], cut: bool) -> bool {
    if paths.is_empty() {
        return false;
    }
    let mut list: Vec<u16> = Vec::new();
    for p in paths {
        list.extend(p.as_os_str().encode_wide());
        list.push(0);
    }
    list.push(0);

    let Some(_guard) = Open::new() else { return false };
    unsafe {
        EmptyClipboard();
        let header = std::mem::size_of::<DROPFILES>();
        let bytes = header + list.len() * 2;
        let h = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, bytes);
        if h.is_null() {
            return false;
        }
        let p = GlobalLock(h) as *mut u8;
        let df = p as *mut DROPFILES;
        (*df).pFiles = header as u32;
        (*df).fWide = 1;
        std::ptr::copy_nonoverlapping(list.as_ptr() as *const u8, p.add(header), list.len() * 2);
        GlobalUnlock(h);
        if SetClipboardData(CF_HDROP as u32, h).is_null() {
            return false;
        }

        let effect = GlobalAlloc(GMEM_MOVEABLE, 4);
        if !effect.is_null() {
            let e = GlobalLock(effect) as *mut u32;
            *e = if cut { DROPEFFECT_MOVE } else { DROPEFFECT_COPY };
            GlobalUnlock(effect);
            SetClipboardData(drop_effect_format(), effect);
        }
    }
    true
}

pub fn get_files() -> Option<(Vec<PathBuf>, bool)> {
    let _guard = Open::new()?;
    unsafe {
        let h = GetClipboardData(CF_HDROP as u32);
        if h.is_null() {
            return None;
        }
        let count = DragQueryFileW(h, u32::MAX, std::ptr::null_mut(), 0);
        let mut paths = Vec::new();
        for i in 0..count {
            let len = DragQueryFileW(h, i, std::ptr::null_mut(), 0) as usize;
            let mut buf = vec![0u16; len + 1];
            DragQueryFileW(h, i, buf.as_mut_ptr(), buf.len() as u32);
            buf.truncate(len);
            paths.push(PathBuf::from(std::ffi::OsString::from_wide(&buf)));
        }

        let mut cut = false;
        let e = GetClipboardData(drop_effect_format());
        if !e.is_null() {
            let p = GlobalLock(e) as *const u32;
            if !p.is_null() {
                cut = *p & DROPEFFECT_MOVE != 0;
                GlobalUnlock(e);
            }
        }
        (!paths.is_empty()).then_some((paths, cut))
    }
}
