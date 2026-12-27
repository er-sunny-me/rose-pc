#![windows_subsystem = "windows"]

mod api;
mod app;
mod icons;
mod models;
mod orb;
mod theme;
mod views;

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::sync::{Arc, Mutex};

use egui::IconData;
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, BOOL, ERROR_ALREADY_EXISTS, HWND, LPARAM};
use windows_sys::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE,
    DWMWA_WINDOW_CORNER_PREFERENCE,
};
use windows_sys::Win32::System::Threading::{
    CreateMutexW, GetCurrentProcessId, OpenProcess, QueryFullProcessImageNameW,
    PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
    SetForegroundWindow, ShowWindow, SW_RESTORE,
};

use crate::theme::ThemeId;

const ICON_PNG: &[u8] = include_bytes!("../icons/icon-256.png");

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

fn window_title_is_rose(hwnd: HWND) -> bool {
    let mut buf = [0u16; 64];
    let len = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    if len <= 0 {
        return false;
    }
    String::from_utf16_lossy(&buf[..len as usize]) == "Rose"
}

fn process_matches_current_exe(pid: u32) -> bool {
    let Ok(cur_exe) = std::env::current_exe() else {
        return false;
    };
    let Some(cur_name) = cur_exe.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    unsafe {
        let hproc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if hproc.is_null() {
            return false;
        }
        let mut path_buf = vec![0u16; 1024];
        let mut size = path_buf.len() as u32;
        let ok = QueryFullProcessImageNameW(hproc, 0, path_buf.as_mut_ptr(), &mut size);
        CloseHandle(hproc);
        if ok == 0 || size == 0 {
            return false;
        }
        let proc_path = String::from_utf16_lossy(&path_buf[..size as usize]);
        Path::new(&proc_path)
            .file_name()
            .and_then(|n| n.to_str())
            .map(|name| name.eq_ignore_ascii_case(cur_name))
            .unwrap_or(false)
    }
}

struct EnumSearch {
    target_pid: Option<u32>,
    exclude_pid: Option<u32>,
    match_exe_name: bool,
    exact_match: HWND,
    fallback: HWND,
}

unsafe extern "system" fn enum_windows_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = &mut *(lparam as *mut EnumSearch);
    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if let Some(target) = ctx.target_pid {
        if pid != target {
            return 1;
        }
    }
    if let Some(excluded) = ctx.exclude_pid {
        if pid == excluded {
            return 1;
        }
    }
    if !window_title_is_rose(hwnd) {
        if ctx.target_pid.is_some() && ctx.fallback.is_null() && IsWindowVisible(hwnd) != 0 {
            ctx.fallback = hwnd;
        }
        return 1;
    }
    if ctx.match_exe_name && !process_matches_current_exe(pid) {
        return 1;
    }
    ctx.exact_match = hwnd;
    0
}

fn find_own_window() -> HWND {
    let mut search = EnumSearch {
        target_pid: Some(unsafe { GetCurrentProcessId() }),
        exclude_pid: None,
        match_exe_name: false,
        exact_match: std::ptr::null_mut(),
        fallback: std::ptr::null_mut(),
    };
    unsafe {
        EnumWindows(Some(enum_windows_cb), &mut search as *mut _ as LPARAM);
    }
    if !search.exact_match.is_null() {
        search.exact_match
    } else {
        search.fallback
    }
}

fn find_existing_instance_window() -> HWND {
    let mut search = EnumSearch {
        target_pid: None,
        exclude_pid: Some(unsafe { GetCurrentProcessId() }),
        match_exe_name: true,
        exact_match: std::ptr::null_mut(),
        fallback: std::ptr::null_mut(),
    };
    unsafe {
        EnumWindows(Some(enum_windows_cb), &mut search as *mut _ as LPARAM);
    }
    search.exact_match
}

fn ensure_single_instance() -> bool {
    let name = to_wide("Local\\RosePureRustGuiMutex");
    unsafe {
        let handle = CreateMutexW(std::ptr::null(), 1, name.as_ptr());
        if handle.is_null() {
            return true;
        }
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let hwnd = find_existing_instance_window();
            if !hwnd.is_null() {
                if IsIconic(hwnd) != 0 {
                    ShowWindow(hwnd, SW_RESTORE);
                }
                SetForegroundWindow(hwnd);
            }
            return false;
        }
        true
    }
}

fn rgb_to_colorref(r: u8, g: u8, b: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

pub fn bring_to_front() {
    let hwnd = find_own_window();
    unsafe {
        if !hwnd.is_null() {
            if IsIconic(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
            }
            SetForegroundWindow(hwnd);
        }
    }
}

pub fn sync_native_titlebar(theme: ThemeId) {
    let hwnd = find_own_window();
    if hwnd.is_null() {
        return;
    }
    let p = theme.palette();
    let is_dark: i32 = if theme.is_dark() { 1 } else { 0 };
    let cap_color = rgb_to_colorref(p.caption_rgb.0, p.caption_rgb.1, p.caption_rgb.2);
    let txt_color = rgb_to_colorref(p.caption_txt_rgb.0, p.caption_txt_rgb.1, p.caption_txt_rgb.2);
    let rounded: i32 = 2; // DWMWCP_ROUND
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            &is_dark as *const _ as _,
            std::mem::size_of::<i32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_CAPTION_COLOR as u32,
            &cap_color as *const _ as _,
            std::mem::size_of::<u32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_TEXT_COLOR as u32,
            &txt_color as *const _ as _,
            std::mem::size_of::<u32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            &rounded as *const _ as _,
            std::mem::size_of::<i32>() as u32,
        );
    }
}

fn load_icon() -> IconData {
    let img = image::load_from_memory(ICON_PNG)
        .expect("embedded icon must decode")
        .into_rgba8();
    let (width, height) = img.dimensions();
    IconData {
        rgba: img.into_raw(),
        width,
        height,
    }
}

fn main() -> eframe::Result<()> {
    if !ensure_single_instance() {
        return Ok(());
    }

    let spawned_backend = Arc::new(Mutex::new(None));
    let viewport = egui::ViewportBuilder::default()
        .with_title("Rose")
        .with_inner_size([1240.0, 780.0])
        .with_min_inner_size([380.0, 560.0])
        .with_icon(load_icon());

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Rose",
        options,
        Box::new(move |cc| Ok(Box::new(app::RoseApp::new(cc, spawned_backend)))),
    )
}
