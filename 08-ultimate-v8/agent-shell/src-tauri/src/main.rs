#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, State};

mod agent_backend;

struct ShellState {
    click_through: AtomicBool,
    overlay_visible: AtomicBool,
    geometry_dirty: AtomicBool,
    minimized: AtomicBool,
    overlay_pos: Mutex<Option<PhysicalPosition<i32>>>,
    pos_save_pending: AtomicBool,
}

impl ShellState {
    fn new() -> Self {
        Self {
            click_through: AtomicBool::new(false),
            overlay_visible: AtomicBool::new(false),
            geometry_dirty: AtomicBool::new(true),
            minimized: AtomicBool::new(false),
            overlay_pos: Mutex::new(None),
            pos_save_pending: AtomicBool::new(false),
        }
    }
}

fn set_overlay_visible(app: &AppHandle, visible: bool) {
    if let Some(win) = app.get_webview_window("overlay") {
        if visible {
            // Keep the floating eye strictly square even after the app was
            // minimized/restored with a different work area.
            let _ = win.set_size(tauri::Size::Logical(tauri::LogicalSize::new(380.0, 380.0)));
            if win.show().is_err() { return; }
            app.state::<ShellState>().overlay_visible.store(true, Ordering::SeqCst);
        } else {
            if win.hide().is_err() { return; }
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

fn overlay_pos_path() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("APPDATA") {
        return Some(PathBuf::from(dir).join("uncanny-eye").join("overlay-position.json"));
    }
    if let Some(dir) = std::env::var_os("XDG_CONFIG_HOME") {
        return Some(PathBuf::from(dir).join("uncanny-eye").join("overlay-position.json"));
    }
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config").join("uncanny-eye").join("overlay-position.json"))
}

fn load_overlay_position() -> Option<PhysicalPosition<i32>> {
    let text = std::fs::read_to_string(overlay_pos_path()?).ok()?;
    let value: Value = serde_json::from_str(&text).ok()?;
    let x = value.get("x")?.as_i64()? as i32;
    let y = value.get("y")?.as_i64()? as i32;
    Some(PhysicalPosition::new(x, y))
}

fn save_overlay_position(pos: PhysicalPosition<i32>) {
    let Some(path) = overlay_pos_path() else { return; };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, format!("{{\"x\":{},\"y\":{}}}", pos.x, pos.y));
}

fn schedule_overlay_position_save(app: &AppHandle, pos: PhysicalPosition<i32>) {
    {
        let state = app.state::<ShellState>();
        if let Ok(mut slot) = state.overlay_pos.lock() {
            *slot = Some(pos);
        }
        if state.pos_save_pending.swap(true, Ordering::SeqCst) {
            return;
        }
    }
    let app = app.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_millis(450));
        let state = app.state::<ShellState>();
        let next = {
            let mut slot = state.overlay_pos.lock().ok();
            match slot.as_mut().and_then(|g| g.take()) {
                Some(p) => Some(p),
                None => {
                    state.pos_save_pending.store(false, Ordering::SeqCst);
                    None
                }
            }
        };
        match next {
            Some(p) => save_overlay_position(p),
            None => break,
        }
    });
}

fn place_overlay_bottom_right(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("overlay") {
        let size = win.outer_size().ok();
        if let Some(saved) = load_overlay_position() {
            if let Some(ws) = size {
                let cx = saved.x + ws.width as i32 / 2;
                let cy = saved.y + ws.height as i32 / 2;
                let on_monitor = win
                    .available_monitors()
                    .map(|monitors| {
                        monitors.iter().any(|m| {
                            let mp = m.position();
                            let ms = m.size();
                            cx >= mp.x && cx <= mp.x + ms.width as i32 && cy >= mp.y && cy <= mp.y + ms.height as i32
                        })
                    })
                    .unwrap_or(false);
                if on_monitor {
                    let _ = win.set_position(saved);
                    return;
                }
            }
        }
        if let Ok(Some(mon)) = win.current_monitor() {
            let p = mon.position();
            let s = mon.size();
            if let Some(ws) = size {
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
        let mut last = None;
        loop {
            let mut pt = win_cursor::Point { x: 0, y: 0 };
            let ok = unsafe { win_cursor::GetCursorPos(&mut pt) } != 0;
            // Geometry changes can move the eye under a stationary pointer.
            // Skip all WebView queries and JSON allocation while both are idle.
            let dirty = handle.state::<ShellState>().geometry_dirty.swap(false, Ordering::Relaxed);
            if ok && (dirty || last != Some((pt.x, pt.y))) {
                last = Some((pt.x, pt.y));
                let mut payload = json!({ "x": pt.x, "y": pt.y });
                if let Some(win) = handle.get_webview_window("overlay") {
                    if let (Ok(pos), Ok(size)) = (win.inner_position(), win.inner_size()) {
                        let w = size.width.max(1) as f64;
                        let h = size.height.max(1) as f64;
                        let nx = (((pt.x - pos.x) as f64 / w) * 2.0 - 1.0).clamp(-1.0, 1.0);
                        let ny = (((pt.y - pos.y) as f64 / h) * 2.0 - 1.0).clamp(-1.0, 1.0);
                        payload["nx"] = json!(nx);
                        payload["ny"] = json!(ny);
                    }
                }
                if let Some(win) = handle.get_webview_window("dashboard") {
                    if let (Ok(pos), Ok(size)) = (win.inner_position(), win.inner_size()) {
                        let scale = win.scale_factor().unwrap_or(1.0).max(0.25);
                        let w = size.width.max(1) as f64 / scale;
                        let h = size.height.max(1) as f64 / scale;
                        let lx = pt.x as f64 / scale - pos.x as f64 / scale;
                        let ly = pt.y as f64 / scale - pos.y as f64 / scale;
                        // Window-local CSS pixels so the shell can aim from the
                        // eye's real center toward the global cursor.
                        payload["dashboard"] = json!({ "x": lx, "y": ly, "w": w, "h": h });
                    }
                }
                let _ = handle.emit("cursor-gaze", payload);
            }
            thread::sleep(Duration::from_millis(16));
        }
    });
}

#[cfg(not(windows))]
fn spawn_cursor_tracker(_handle: AppHandle) {}

#[tauri::command]
async fn run_agent_prompt(
    app: AppHandle,
    prompt: String,
    session_id: Option<String>,
    model: Option<String>,
    history: Option<Vec<Value>>,
) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let emitter = app.clone();
        agent_backend::set_progress_sink(Some(Box::new(move |message: &str| {
            let _ = emitter.emit("agent-progress", json!({ "message": message }));
        })));
        let permission_emitter = app.clone();
        agent_backend::set_permission_sink(Some(Box::new(move |payload: &str| {
            if let Ok(value) = serde_json::from_str::<Value>(payload) {
                let _ = permission_emitter.emit("agent-permission", value);
            }
        })));
        let result = agent_backend::run(
            &prompt,
            session_id.as_deref(),
            model.as_deref(),
            history.as_deref().unwrap_or_default(),
        );
        agent_backend::set_permission_sink(None);
        agent_backend::set_progress_sink(None);
        result
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn cancel_agent_prompt() {
    agent_backend::cancel_current();
}

#[tauri::command]
fn respond_agent_permission(id: String, allow: bool) -> bool {
    agent_backend::respond_permission(&id, allow)
}

#[tauri::command]
async fn check_agent_provider(model: Option<String>) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || agent_backend::check_provider(model.as_deref()))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn load_agent_session(session_id: String) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || agent_backend::load_session_history(&session_id))
        .await
        .map_err(|e| e.to_string())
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

fn spawn_schedule_timer(handle: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(10));
        for task in agent_backend::take_due_tasks() {
            let _ = handle.emit(
                "agent-reminder",
                json!({"id": task["id"], "prompt": task["prompt"]}),
            );
        }
    });
}

fn main() {
    tauri::Builder::default()
        .manage(ShellState::new())
        .setup(|app| {
            let handle = app.handle().clone();
            spawn_daemon_if_present();
            spawn_cursor_tracker(handle.clone());
            spawn_schedule_timer(handle.clone());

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
            let state = app.state::<ShellState>();
            if matches!(event, tauri::WindowEvent::Moved(_) | tauri::WindowEvent::Resized(_)
                | tauri::WindowEvent::ScaleFactorChanged { .. } | tauri::WindowEvent::Focused(_)) {
                state.geometry_dirty.store(true, Ordering::Relaxed);
            }
            match window.label() {
                "dashboard" => match event {
                    tauri::WindowEvent::CloseRequested { api, .. } => {
                        api.prevent_close();
                        let _ = window.hide();
                        set_overlay_visible(app, true);
                    }
                    tauri::WindowEvent::Focused(true) => {
                        state.minimized.store(false, Ordering::Relaxed);
                        set_overlay_visible(app, false);
                    }
                    tauri::WindowEvent::Focused(false) | tauri::WindowEvent::Resized(_) => {
                        if let Ok(minimized) = window.is_minimized() {
                            let previous = state.minimized.swap(minimized, Ordering::Relaxed);
                            if previous != minimized && (minimized || window.is_visible().unwrap_or(false)) {
                                set_overlay_visible(app, minimized);
                            }
                        }
                    }
                    _ => {}
                },
                "overlay" => match event {
                    tauri::WindowEvent::Moved(pos) => {
                        schedule_overlay_position_save(app, *pos);
                    }
                    tauri::WindowEvent::CloseRequested { api, .. } => {
                        api.prevent_close();
                        set_overlay_visible(app, false);
                    }
                    _ => {}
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
            run_agent_prompt,
            cancel_agent_prompt,
            respond_agent_permission,
            check_agent_provider,
            load_agent_session
        ])
        .run(tauri::generate_context!())
        .expect("error while running Uncanny Eye shell");
}
