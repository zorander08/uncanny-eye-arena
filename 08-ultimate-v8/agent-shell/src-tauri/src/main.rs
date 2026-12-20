#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde_json::{json, Value};
use std::path::PathBuf;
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
        Self {
            click_through: AtomicBool::new(false),
            overlay_visible: AtomicBool::new(false),
        }
    }
}

fn set_overlay_visible(app: &AppHandle, visible: bool) {
    if let Some(win) = app.get_webview_window("overlay") {
        if visible {
            let _ = win.show();
            app.state::<ShellState>().overlay_visible.store(true, Ordering::SeqCst);
        } else {
            let _ = win.hide();
            app.state::<ShellState>().overlay_visible.store(false, Ordering::SeqCst);
        }
    }
}

fn show_studio(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("dashboard") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
    set_overlay_visible(app, false);
}

fn toggle_overlay(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("overlay") {
        match win.is_visible() {
            Ok(true) => set_overlay_visible(app, false),
            _ => set_overlay_visible(app, true),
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

#[cfg(windows)]
mod win_cursor {
    #[repr(C)]
    pub struct Point {
        pub x: i32,
        pub y: i32,
    }
    #[link(name = "user32")]
    extern "system" {
        pub fn GetCursorPos(lp_point: *mut Point) -> i32;
    }
}

#[cfg(windows)]
fn spawn_cursor_tracker(handle: AppHandle) {
    use std::thread;
    use std::time::Duration;
    thread::spawn(move || {
        let mut last: (i32, i32) = (i32::MIN, i32::MIN);
        loop {
            let mut pt = win_cursor::Point { x: 0, y: 0 };
            let ok = unsafe { win_cursor::GetCursorPos(&mut pt) } != 0;
            if ok && (pt.x, pt.y) != last {
                last = (pt.x, pt.y);
                if let Some(win) = handle.get_webview_window("overlay") {
                    if let (Ok(pos), Ok(size)) = (win.outer_position(), win.inner_size()) {
                        let w = size.width.max(1) as f64;
                        let h = size.height.max(1) as f64;
                        let nx = (((pt.x - pos.x) as f64 / w) * 2.0 - 1.0).clamp(-1.0, 1.0);
                        let ny = (((pt.y - pos.y) as f64 / h) * 2.0 - 1.0).clamp(-1.0, 1.0);
                        let _ = handle.emit(
                            "cursor-gaze",
                            json!({ "nx": nx, "ny": ny, "x": pt.x, "y": pt.y }),
                        );
                    }
                }
            }
            thread::sleep(Duration::from_millis(16));
        }
    });
}

#[cfg(not(windows))]
fn spawn_cursor_tracker(_handle: AppHandle) {}

fn find_opencode() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("UNCANNY_OPENCODE_BIN") {
        let pb = PathBuf::from(p);
        if pb.exists() {
            return Some(pb);
        }
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        let base = PathBuf::from(appdata).join("rune-opencode.stable").join("cli");
        if let Ok(rd) = std::fs::read_dir(base) {
            for entry in rd.flatten() {
                let p = entry.path().join("opencode-cli.exe");
                if p.exists() {
                    return Some(p);
                }
            }
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let candidates = [
            PathBuf::from(&local).join("Programs").join("@opencode-aidesktop").join("opencode-cli.exe"),
            PathBuf::from(&local).join("Programs").join("@opencode-aidesktop").join("opencode-desktop.exe"),
        ];
        for p in candidates {
            if p.exists() {
                return Some(p);
            }
        }
    }
    for name in ["opencode-cli.exe", "opencode.exe", "opencode"] {
        if let Ok(out) = std::process::Command::new("where").arg(name).output() {
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout);
                if let Some(line) = text.lines().next() {
                    let p = PathBuf::from(line.trim());
                    if p.exists() {
                        return Some(p);
                    }
                }
            }
        }
    }
    None
}

fn run_opencode(prompt: &str, session_id: Option<&str>) -> Result<Value, String> {
    const SYSTEM_PROMPT: &str = include_str!("../../../AGENT_SYSTEM_PROMPT.md");
    let exe = find_opencode().ok_or_else(|| {
        "OpenCode CLI не найден. Установите opencode или задайте UNCANNY_OPENCODE_BIN.".to_string()
    })?;
    let full_prompt = format!("{}\n\n---\n\n{}", SYSTEM_PROMPT.trim(), prompt);
    let mut cmd = std::process::Command::new(&exe);
    cmd.arg("run").arg("--format").arg("default");
    if let Some(sid) = session_id {
        let s = sid.trim();
        if !s.is_empty() && s != "current" && !s.starts_with("s-") {
            cmd.arg("--session").arg(s);
        }
    }
    cmd.arg(&full_prompt);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd
        .output()
        .map_err(|e| format!("Не удалось запустить OpenCode CLI: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if !out.status.success() && stdout.is_empty() {
        return Err(if stderr.is_empty() {
            format!("OpenCode CLI завершился с кодом {}", out.status)
        } else {
            stderr
        });
    }
    Ok(json!({
        "output": stdout,
        "stderr": stderr,
        "session_id": session_id.unwrap_or("current")
    }))
}

#[tauri::command]
async fn run_agent_prompt(prompt: String, session_id: Option<String>) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || run_opencode(&prompt, session_id.as_deref()))
        .await
        .map_err(|e| e.to_string())?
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
            spawn_cursor_tracker(handle.clone());

            let studio_item = MenuItem::with_id(app, "studio", "Открыть агентскую среду", true, None::<&str>)?;
            let toggle_item = MenuItem::with_id(app, "toggle", "Показать / скрыть глаз", true, None::<&str>)?;
            let click_item = MenuItem::with_id(app, "click", "Сквозные клики (click-through)", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Выход", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&studio_item, &toggle_item, &click_item, &quit_item])?;

            let icon = tauri::image::Image::from_bytes(include_bytes!("../icons/icon.png"))
                .expect("valid tray icon");
            TrayIconBuilder::with_id("uncanny-eye-tray")
                .icon(icon)
                .menu(&menu)
                .tooltip("Uncanny Eye - Agent Overlay")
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
            // The dashboard opens on launch; the eye lives inside it, so keep
            // the floating desktop overlay hidden until the dashboard is hidden.
            set_overlay_visible(&handle, false);
            Ok(())
        })
        .on_window_event(|window, event| {
            let app = window.app_handle();
            match window.label() {
                "dashboard" => match event {
                    tauri::WindowEvent::CloseRequested { api, .. } => {
                        api.prevent_close();
                        let _ = window.hide();
                        place_overlay_bottom_right(app);
                        set_overlay_visible(app, true);
                    }
                    tauri::WindowEvent::Focused(true) => {
                        set_overlay_visible(app, false);
                    }
                    tauri::WindowEvent::Focused(false) => {
                        if window.is_minimized().unwrap_or(false) {
                            place_overlay_bottom_right(app);
                            set_overlay_visible(app, true);
                        }
                    }
                    _ => {}
                },
                "overlay" => {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        set_overlay_visible(app, false);
                    }
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_shell_state,
            set_click_through,
            toggle_click_through,
            open_studio,
            toggle_overlay_cmd,
            quit_shell,
            run_agent_prompt
        ])
        .run(tauri::generate_context!())
        .expect("error while running Uncanny Eye shell");
}
