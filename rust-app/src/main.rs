#![windows_subsystem = "windows"]

mod api;
mod app;
mod icons;
mod models;
mod orb;
mod theme;
mod views;

use std::sync::{Arc, Mutex};

use egui::IconData;
use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
use windows_sys::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE,
    DWMWA_WINDOW_CORNER_PREFERENCE,
};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, IsIconic, SetForegroundWindow, ShowWindow, SW_RESTORE,
};

use crate::theme::ThemeId;

const ICON_PNG: &[u8] = include_bytes!("../icons/icon-256.png");

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn ensure_single_instance() -> bool {
    let name = to_wide("Local\\RosePureRustGuiMutex");
    unsafe {
        let handle = CreateMutexW(std::ptr::null(), 1, name.as_ptr());
        if handle.is_null() {
            return true;
        }
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let title = to_wide("Rose");
            let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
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
    let title = to_wide("Rose");
    unsafe {
        let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
        if !hwnd.is_null() {
            if IsIconic(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
            }
            SetForegroundWindow(hwnd);
        }
    }
}

pub fn sync_native_titlebar(theme: ThemeId) {
    let title = to_wide("Rose");
    let hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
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
