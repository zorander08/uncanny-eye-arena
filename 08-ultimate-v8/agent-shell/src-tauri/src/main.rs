#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, State};

struct ShellState {
    click_through: AtomicBool,
    overlay_visible: AtomicBool,
}

impl ShellState {
    fn new() -> Self {
        Self { click_through: AtomicBool::new(false), overlay_visible: AtomicBool::new(true) }
    }
}

fn show_studio(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("dashboard") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

fn toggle_overlay(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("overlay") {
        match win.is_visible() {
            Ok(true) => {
                let _ = win.hide();
                app.state::<ShellState>().overlay_visible.store(false, Ordering::SeqCst);
            }
            _ => {
                let _ = win.show();
                let _ = win.set_focus();
                app.state::<ShellState>().overlay_visible.store(true, Ordering::SeqCst);
            }
        }
    }
}

fn apply_click_through(app: &AppHandle, enabled: bool) {
    app.state::<ShellState>().click_through.store(enabled, Ordering::SeqCst);
    if let Some(win) = app.get_webview_window("overlay") {
        let _ = win.set_ignore_cursor_events(enabled);
    }
    let _ = app.emit("click-through", json!({ "enabled": enabled }));
}

fn spawn_daemon_if_present() {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let daemon = dir.join("eye-daemon.exe");
            if daemon.exists() {
                let mut cmd = std::process::Command::new(daemon);
                #[cfg(windows)]
                {
                    use std::os::windows::process::CommandExt;
                    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
                    cmd.creation_flags(CREATE_NO_WINDOW);
                }
                let _ = cmd.spawn();
            }
        }
    }
}

fn place_overlay_bottom_right(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("overlay") {
        if let Ok(Some(mon)) = win.current_monitor() {
            let p = mon.position();
            let s = mon.size();
            if let Ok(ws) = win.outer_size() {
                let x = p.x + s.width as i32 - ws.width as i32 - 32;
                let y = p.y + s.height as i32 - ws.height as i32 - 80;
                let _ = win.set_position(PhysicalPosition::new(x, y));
            }
        }
    }
}

#[tauri::command]
fn get_shell_state(state: State<ShellState>) -> Value {
    json!({
        "click_through": state.click_through.load(Ordering::SeqCst),
        "overlay_visible": state.overlay_visible.load(Ordering::SeqCst)
    })
}

#[tauri::command]
fn set_click_through(app: AppHandle, enabled: bool) -> bool {
    apply_click_through(&app, enabled);
    enabled
}

#[tauri::command]
fn toggle_click_through(app: AppHandle) -> bool {
    let next = !app.state::<ShellState>().click_through.load(Ordering::SeqCst);
    apply_click_through(&app, next);
    next
}

#[tauri::command]
fn open_studio(app: AppHandle) {
    show_studio(&app);
}

#[tauri::command]
fn toggle_overlay_cmd(app: AppHandle) {
    toggle_overlay(&app);
}

#[tauri::command]
fn quit_shell(app: AppHandle) {
    app.exit(0);
}

fn main() {
    tauri::Builder::default()
        .manage(ShellState::new())
        .setup(|app| {
            let handle = app.handle().clone();
            spawn_daemon_if_present();

            let studio_item = MenuItem::with_id(app, "studio", "Открыть Studio", true, None::<&str>)?;
            let toggle_item = MenuItem::with_id(app, "toggle", "Показать / скрыть глаз", true, None::<&str>)?;
            let click_item = MenuItem::with_id(app, "click", "Сквозные клики (click-through)", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Выход", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&studio_item, &toggle_item, &click_item, &quit_item])?;

            let icon = tauri::image::Image::from_bytes(include_bytes!("../icons/icon.png"))
                .expect("valid tray icon");
            TrayIconBuilder::with_id("uncanny-eye-tray")
                .icon(icon)
                .menu(&menu)
                .tooltip("Uncanny Eye — Agent Overlay")
                .on_menu_event(move |app, event| match event.id.as_ref() {
                    "studio" => show_studio(app),
                    "toggle" => toggle_overlay(app),
                    "click" => {
                        let next = !app.state::<ShellState>().click_through.load(Ordering::SeqCst);
                        apply_click_through(app, next);
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;

            place_overlay_bottom_right(&handle);
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "overlay" || window.label() == "dashboard" {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_shell_state,
            set_click_through,
            toggle_click_through,
            open_studio,
            toggle_overlay_cmd,
            quit_shell
        ])
        .run(tauri::generate_context!())
        .expect("error while running Uncanny Eye shell");
}
