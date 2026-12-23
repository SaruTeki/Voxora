//! Floating subtitle windows (Tauri multi-window) and placement/game mode logic.

#![cfg(target_os = "windows")]

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use serde_json::{json, Map, Value};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::{save_config, AppState, STYLE_KEYS};

const CHANNELS: [&str; 2] = ["discord", "microphone"];

pub fn channel_from_label(label: &str) -> Option<&'static str> {
    match label {
        "overlay-discord" => Some("discord"),
        "overlay-microphone" => Some("microphone"),
        _ => None,
    }
}

fn label(channel: &str) -> String {
    format!("overlay-{channel}")
}

fn geometry_key(channel: &str) -> &'static str {
    if channel == "microphone" { "mic_geometry" } else { "overlay_geometry" }
}

fn config_key(channel: &str, key: &str) -> String {
    if channel == "microphone" { format!("mic_{key}") } else { key.to_string() }
}

fn tr(state: &AppState, config: &Map<String, Value>, text: &str) -> String {
    state.tr(config, text)
}

pub fn parse_geometry(geometry: &str) -> Option<(i32, i32, i32, i32)> {
    let text = geometry.trim();
    let (size, rest) = text.split_once('+')?;
    let (width, height) = size.split_once('x')?;
    let (x, y) = rest.split_once('+')?;
    let width: i32 = width.parse().ok()?;
    let height: i32 = height.parse().ok()?;
    let x: i32 = x.parse().ok()?;
    let y: i32 = y.parse().ok()?;
    Some((width, height, x, y))
}

pub fn work_area() -> (i32, i32, i32, i32) {
    use windows::Win32::Foundation::RECT;
    use windows::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPI_GETWORKAREA};
    let mut rect = RECT::default();
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut rect as *mut _ as *mut std::ffi::c_void),
            Default::default(),
        )
        .is_ok()
    };
    if ok && rect.right > rect.left && rect.bottom > rect.top {
        (rect.left, rect.top, rect.right, rect.bottom)
    } else {
        (0, 0, 1920, 1080)
    }
}

pub fn side_geometry(channel: &str, work: (i32, i32, i32, i32)) -> String {
    let (left, top, right, bottom) = work;
    let screen_width = right - left;
    let screen_height = bottom - top;
    let margin = (screen_width as f64 * 0.015) as i32;
    let margin = margin.clamp(12, 32);
    let width = (screen_width as f64 * 0.27) as i32;
    let width = width.clamp(360, 560).min(((screen_width - 3 * margin) / 2).max(280));
    let height = (screen_height as f64 * 0.55) as i32;
    let height = height.clamp(260, 660).min((screen_height - 2 * margin).max(180));
    let y = top + ((screen_height - height) as f64 * 0.34).max(margin as f64) as i32;
    let x = if channel == "discord" {
        left + margin
    } else {
        right - margin - width
    };
    format!("{width}x{height}+{x}+{y}")
}

pub fn valid_geometry(geometry: &str) -> bool {
    let Some((width, height, x, y)) = parse_geometry(geometry) else { return false };
    if width < 300 || height < 150 || x <= -10000 || y <= -10000 {
        return false;
    }
    let (left, top, right, bottom) = work_area();
    let overlap_w = (x + width).min(right) - x.max(left);
    let overlap_h = (y + height).min(bottom) - y.max(top);
    overlap_w >= 80 && overlap_h >= 50
}

fn is_editing(state: &AppState) -> bool {
    let mut edit = state.overlay_edit_until.lock().unwrap();
    if let Some(until) = *edit {
        if Instant::now() >= until {
            *edit = None;
            return false;
        }
        return true;
    }
    false
}

fn editing_remaining(state: &AppState) -> i64 {
    let mut edit = state.overlay_edit_until.lock().unwrap();
    if let Some(until) = *edit {
        let now = Instant::now();
        if now < until {
            return (until - now).as_secs_f64().ceil() as i64;
        }
        *edit = None;
    }
    0
}

fn set_editing(state: &AppState, until: Option<Instant>) {
    *state.overlay_edit_until.lock().unwrap() = until;
}

fn window(app: &AppHandle, channel: &str) -> Option<WebviewWindow> {
    app.get_webview_window(&label(channel))
}

fn apply_native_mode(window: &WebviewWindow, click: bool, editing: bool) {
    let _ = window.set_always_on_top(true);
    if click {
        let _ = window.set_ignore_cursor_events(true);
        let _ = window.set_focusable(false);
        let _ = window.set_skip_taskbar(true);
    } else {
        let _ = window.set_ignore_cursor_events(false);
        let _ = window.set_focusable(true);
        let _ = window.set_skip_taskbar(false);
    }
    if editing {
        let _ = window.set_focusable(true);
        let _ = window.set_ignore_cursor_events(false);
    }
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::WindowsAndMessaging::{
            GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
            WS_EX_TRANSPARENT,
        };
        if let Ok(hwnd) = window.hwnd() {
            unsafe {
                let mut style = GetWindowLongPtrW(HWND(hwnd.0), GWL_EXSTYLE);
                if click {
                    style |= WS_EX_TRANSPARENT.0 as isize | WS_EX_NOACTIVATE.0 as isize | WS_EX_TOOLWINDOW.0 as isize;
                } else {
                    style &= !(WS_EX_TRANSPARENT.0 as isize | WS_EX_NOACTIVATE.0 as isize);
                }
                SetWindowLongPtrW(HWND(hwnd.0), GWL_EXSTYLE, style);
            }
        }
    }
}

pub fn apply_overlay_alpha(window: &WebviewWindow, opacity: f64) {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::Foundation::{COLORREF, HWND};
        use windows::Win32::UI::WindowsAndMessaging::{
            GetWindowLongPtrW, SetLayeredWindowAttributes, SetWindowLongPtrW, GWL_EXSTYLE,
            LWA_ALPHA, WS_EX_LAYERED,
        };
        if let Ok(hwnd) = window.hwnd() {
            unsafe {
                let hwnd = HWND(hwnd.0);
                let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | WS_EX_LAYERED.0 as isize);
                let alpha = (opacity.clamp(0.05, 1.0) * 255.0).round() as u8;
                let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), alpha, LWA_ALPHA);
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (window, opacity);
    }
}

fn apply_open_style(app: &AppHandle, state: &AppState, channel: &str) {
    let Some(window) = window(app, channel) else { return };
    let config = state.config.lock().unwrap().clone();
    let key = config_key(channel, "opacity");
    let opacity = config.get(&key).and_then(Value::as_f64).unwrap_or(0.9);
    apply_overlay_alpha(&window, opacity);
}

fn create_overlay(app: &AppHandle, state: &AppState, channel: &str, editing: bool) -> Result<bool, String> {
    let mut geometry_written = false;
    let (config, title, geometry, click, frameless, opacity) = {
        let mut config = state.config.lock().unwrap();
        let key = geometry_key(channel);
        let current = config.get(key).and_then(Value::as_str).unwrap_or("").to_string();
        let geometry = if valid_geometry(&current) {
            current
        } else {
            let fallback = side_geometry(channel, work_area());
            config.insert(key.to_string(), json!(fallback));
            geometry_written = true;
            fallback
        };
        let snapshot = config.clone();
        let click = snapshot.get(&config_key(channel, "click_through")).and_then(Value::as_bool).unwrap_or(true) && !editing;
        let borderless = snapshot.get(&config_key(channel, "borderless")).and_then(Value::as_bool).unwrap_or(false);
        let frameless = if click { true } else if editing { false } else { borderless };
        let title_base = if channel == "microphone" { "Ma voix" } else { "Ce que j’entends" };
        let title = format!(
            "Voxora — {}{}",
            tr(state, &snapshot, title_base),
            if editing { format!(" · {}", tr(state, &snapshot, "Placement")) } else { String::new() }
        );
        let opacity = snapshot
            .get(&config_key(channel, "opacity"))
            .and_then(Value::as_f64)
            .unwrap_or(0.9);
        (snapshot, title, geometry, click, frameless, opacity)
    };
    let _ = config;
    if geometry_written {
        let snapshot = state.config.lock().unwrap().clone();
        let _ = save_config(&state.data_dir, &snapshot);
    }
    let (width, height, x, y) = parse_geometry(&geometry).ok_or_else(|| "Position des sous-titres invalide.".to_string())?;
    let width = width.max(300);
    let height = height.max(150);
    let window_label = label(channel);
    if let Some(existing) = app.get_webview_window(&window_label) {
        let _ = existing.destroy();
        // `destroy` is dispatched to the main thread; wait until the label is free
        // before building the replacement window.
        for _ in 0..200 {
            if app.get_webview_window(&window_label).is_none() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        if app.get_webview_window(&window_label).is_some() {
            return Err("Fermeture de l’ancienne fenêtre de sous-titres impossible.".into());
        }
    }
    let script = format!("window.__VOXORA_CHANNEL = {};", json!(channel));
    let mut builder = WebviewWindowBuilder::new(app, &window_label, WebviewUrl::App("overlay.html".into()))
        .title(title)
        .inner_size(width as f64, height as f64)
        .min_inner_size(300.0, 150.0)
        .position(x as f64, y as f64)
        .decorations(!frameless)
        .always_on_top(true)
        .resizable(editing)
        .skip_taskbar(click)
        .focused(editing)
        .shadow(!frameless)
        .visible(false)
        .initialization_script(script);
    if editing {
        builder = builder.background_color(tauri::window::Color(21, 24, 33, 255));
    }
    let created = builder.build().map_err(|error| format!("Ouverture des sous-titres impossible : {error}"))?;
    let _ = created.show();
    apply_native_mode(&created, click, editing);
    apply_overlay_alpha(&created, opacity);
    Ok(true)
}

fn save_geometry(app: &AppHandle, state: &AppState, channel: &str) -> bool {
    let Some(window) = window(app, channel) else { return false };
    let (Ok(position), Ok(size), Ok(scale)) = (
        window.outer_position(),
        // Save the client size (not the frame): a decorated placement window adds
        // borders and a title bar that must not make the frameless panel grow.
        window.inner_size(),
        window.scale_factor(),
    ) else {
        return false;
    };
    let scale = if scale > 0.0 { scale } else { 1.0 };
    let width = (size.width as f64 / scale).round() as i32;
    let height = (size.height as f64 / scale).round() as i32;
    let x = (position.x as f64 / scale).round() as i32;
    let y = (position.y as f64 / scale).round() as i32;
    let geometry = format!("{width}x{height}+{x}+{y}");
    if !valid_geometry(&geometry) {
        return false;
    }
    let mut config = state.config.lock().unwrap();
    config.insert(geometry_key(channel).to_string(), json!(geometry));
    true
}

fn ensure_game_layout(state: &AppState, reset: bool) {
    let work = work_area();
    let mut changed = false;
    let mut config = state.config.lock().unwrap();
    let has_layout = config.get("game_layout").and_then(Value::as_bool).unwrap_or(false);
    if reset || !has_layout {
        for channel in CHANNELS {
            config.insert(geometry_key(channel).to_string(), json!(side_geometry(channel, work)));
        }
        config.insert("game_layout".into(), json!(true));
        changed = true;
    } else {
        for channel in CHANNELS {
            let key = geometry_key(channel);
            let current = config.get(key).and_then(Value::as_str).unwrap_or("").to_string();
            if !valid_geometry(&current) {
                config.insert(key.to_string(), json!(side_geometry(channel, work)));
                changed = true;
            }
        }
    }
    if changed {
        let snapshot = config.clone();
        drop(config);
        let _ = save_config(&state.data_dir, &snapshot);
        state.revision.fetch_add(1, Ordering::SeqCst);
    }
}

fn destroy_overlay(app: &AppHandle, channel: &str) {
    if let Some(window) = window(app, channel) {
        let _ = window.destroy();
    }
}

fn open_game_overlays_impl(app: &AppHandle, state: &AppState) -> Result<bool, String> {
    for channel in CHANNELS {
        let editing = is_editing(state);
        if let Some(window) = window(app, channel) {
            let _ = window.show();
            apply_open_style(app, state, channel);
        } else {
            create_overlay(app, state, channel, editing)?;
        }
    }
    Ok(true)
}

fn reopen_positioned(app: &AppHandle, state: &AppState) {
    for channel in CHANNELS {
        if window(app, channel).is_some() {
            save_geometry(app, state, channel);
            destroy_overlay(app, channel);
            let _ = create_overlay(app, state, channel, false);
        }
    }
    {
        let config = state.config.lock().unwrap().clone();
        let _ = save_config(&state.data_dir, &config);
    }
    state.revision.fetch_add(1, Ordering::SeqCst);
}

pub fn handle_show(app: &AppHandle, state: &AppState, args: &[Value]) -> Result<bool, String> {
    let channel = args.first().and_then(Value::as_str).unwrap_or("");
    if !CHANNELS.contains(&channel) {
        return Ok(false);
    }
    if let Some(window) = window(app, channel) {
        let _ = window.show();
        apply_open_style(app, state, channel);
        return Ok(true);
    }
    let editing = is_editing(state);
    create_overlay(app, state, channel, editing)
}

pub fn handle_game_mode(app: &AppHandle, state: &AppState) -> Result<Value, String> {
    {
        let mut config = state.config.lock().unwrap();
        for channel in CHANNELS {
            config.insert(config_key(channel, "click_through"), json!(true));
        }
        config.insert("game_overlay_auto".into(), json!(true));
        let snapshot = config.clone();
        drop(config);
        save_config(&state.data_dir, &snapshot)?;
    }
    set_editing(state, None);
    ensure_game_layout(state, false);
    open_game_overlays_impl(app, state)?;
    state.revision.fetch_add(1, Ordering::SeqCst);
    Ok(state.bootstrap())
}

pub fn handle_reset_game_layout(app: &AppHandle, state: &AppState) -> Result<Value, String> {
    {
        let mut config = state.config.lock().unwrap();
        config.insert("game_overlay_auto".into(), json!(true));
        let snapshot = config.clone();
        drop(config);
        save_config(&state.data_dir, &snapshot)?;
    }
    set_editing(state, None);
    ensure_game_layout(state, true);
    for channel in CHANNELS {
        destroy_overlay(app, channel);
    }
    open_game_overlays_impl(app, state)?;
    state.revision.fetch_add(1, Ordering::SeqCst);
    Ok(state.bootstrap())
}

pub fn handle_position(app: &AppHandle, state: &AppState, args: &[Value]) -> Result<Value, String> {
    let seconds = args
        .first()
        .and_then(|value| value.as_f64().or_else(|| value.as_str().and_then(|s| s.parse().ok())))
        .unwrap_or(20.0)
        .clamp(5.0, 120.0);
    let work = work_area();
    {
        let mut config = state.config.lock().unwrap();
        config.insert("game_layout".into(), json!(true));
        for channel in CHANNELS {
            let key = geometry_key(channel);
            let current = config.get(key).and_then(Value::as_str).unwrap_or("").to_string();
            if !valid_geometry(&current) {
                config.insert(key.to_string(), json!(side_geometry(channel, work)));
            }
        }
        let snapshot = config.clone();
        drop(config);
        save_config(&state.data_dir, &snapshot)?;
    }
    for channel in CHANNELS {
        save_geometry(app, state, channel);
        destroy_overlay(app, channel);
    }
    let deadline = Instant::now() + Duration::from_secs_f64(seconds);
    set_editing(state, Some(deadline));
    for channel in CHANNELS {
        create_overlay(app, state, channel, true)?;
    }
    state.revision.fetch_add(1, Ordering::SeqCst);
    let generation = state.overlay_timer.fetch_add(1, Ordering::SeqCst) + 1;
    let app_handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs_f64(seconds));
        let state = app_handle.state::<AppState>();
        if state.overlay_timer.load(Ordering::SeqCst) == generation && is_editing(&state) {
            finish_position_impl(&app_handle, &state);
        }
    });
    Ok(state.bootstrap())
}

pub fn handle_save_positions(app: &AppHandle, state: &AppState) -> Result<Value, String> {
    let editing = is_editing(state);
    for channel in CHANNELS {
        save_geometry(app, state, channel);
    }
    {
        let mut config = state.config.lock().unwrap();
        config.insert("game_layout".into(), json!(true));
        let snapshot = config.clone();
        drop(config);
        save_config(&state.data_dir, &snapshot)?;
    }
    state.revision.fetch_add(1, Ordering::SeqCst);
    if editing {
        set_editing(state, None);
        reopen_positioned(app, state);
    }
    Ok(state.bootstrap())
}

fn finish_position_impl(app: &AppHandle, state: &AppState) {
    set_editing(state, None);
    reopen_positioned(app, state);
}

pub fn handle_finish_position(app: &AppHandle, state: &AppState) -> Result<Value, String> {
    state.overlay_timer.fetch_add(1, Ordering::SeqCst);
    if is_editing(state) {
        for channel in CHANNELS {
            save_geometry(app, state, channel);
        }
    }
    finish_position_impl(app, state);
    Ok(state.bootstrap())
}

pub fn handle_close_overlays(app: &AppHandle, state: &AppState) -> Result<Value, String> {
    state.overlay_timer.fetch_add(1, Ordering::SeqCst);
    set_editing(state, None);
    for channel in CHANNELS {
        save_geometry(app, state, channel);
        destroy_overlay(app, channel);
    }
    {
        let config = state.config.lock().unwrap().clone();
        save_config(&state.data_dir, &config)?;
    }
    state.revision.fetch_add(1, Ordering::SeqCst);
    Ok(state.bootstrap())
}

pub fn handle_state(state: &AppState, args: &[Value]) -> Result<Value, String> {
    let channel = args.first().and_then(Value::as_str).unwrap_or("discord");
    if !CHANNELS.contains(&channel) {
        return Ok(Value::Null);
    }
    let config = state.config.lock().unwrap().clone();
    let (items, active, status, source_code) = state.engine.overlay_data(channel, &config);
    let mut style = Map::new();
    for key in STYLE_KEYS {
        let name = config_key(channel, key);
        if let Some(value) = config.get(&name) {
            style.insert((*key).to_string(), value.clone());
        }
    }
    let editing = is_editing(state);
    let remaining = if editing { editing_remaining(state) } else { 0 };
    let target_label = config.get(&config_key(channel, "target")).and_then(Value::as_str).unwrap_or("Français");
    let target_code = crate::code_for_label(target_label);
    let item_last = items.last().cloned();
    let source = item_last
        .as_ref()
        .and_then(|item| item.get("source").and_then(Value::as_str))
        .map(str::to_string)
        .or_else(|| source_code.or_else(|| {
            let prefix = if channel == "microphone" { "mic_" } else { "" };
            config.get(&format!("{prefix}source")).and_then(Value::as_str).map(crate::code_for_label).map(str::to_string)
        }))
        .unwrap_or_default();
    let status_text = tr(state, &config, &status);
    let title_key = if channel == "microphone" { "Ma voix" } else { "Ce que j’entends" };
    Ok(json!({
        "items": items,
        "style": style,
        "active": active,
        "editing": editing,
        "remaining": remaining.max(0),
        "labels": {
            "title": tr(state, &config, title_key),
            "active": tr(state, &config, "En écoute"),
            "idle": tr(state, &config, "Arrêté"),
            "waiting": tr(state, &config, "Les traductions apparaîtront ici"),
            "idle_wait": status_text,
            "edit": tr(state, &config, "Placement"),
            "edit_hint": tr(state, &config, "Déplacez et redimensionnez cette fenêtre"),
        },
        "pair": {"source": source.to_uppercase(), "target": target_code.to_uppercase()},
        "status": status_text,
    }))
}

pub fn handle_drag(window: &WebviewWindow) -> Result<bool, String> {
    let _ = window.start_dragging();
    Ok(true)
}

/// Apply native opacity after a style change; recreate the window only when its frame
/// mode changes.
pub fn on_setting_changed(app: &AppHandle, state: &AppState, key: &str) {
    for channel in CHANNELS {
        let prefix = if channel == "microphone" { "mic_" } else { "" };
        let local = key.strip_prefix(prefix).unwrap_or(key);
        if window(app, channel).is_none() {
            continue;
        }
        if prefix.is_empty() && key.starts_with("mic_") {
            continue;
        }
        if local == "click_through" || local == "borderless" {
            let editing = is_editing(state);
            destroy_overlay(app, channel);
            let _ = create_overlay(app, state, channel, editing);
        } else if local == "opacity" {
            apply_open_style(app, state, channel);
        }
    }
}

/// Prepare the side layout without opening or restyling windows.
pub fn ensure_layout(state: &AppState, reset: bool) {
    ensure_game_layout(state, reset);
}

/// Open both subtitles with the current settings (no style change).
pub fn open_game_overlays(app: &AppHandle, state: &AppState) -> Result<bool, String> {
    open_game_overlays_impl(app, state)
}

pub fn close_all_windows(app: &AppHandle, state: &AppState) {
    state.overlay_timer.fetch_add(1, Ordering::SeqCst);
    set_editing(state, None);
    for channel in CHANNELS {
        save_geometry(app, state, channel);
        destroy_overlay(app, channel);
    }
    let config = state.config.lock().unwrap().clone();
    let _ = save_config(&state.data_dir, &config);
}

pub fn remember_on_close(app: &AppHandle, state: &AppState, window_label: &str) {
    if let Some(channel) = channel_from_label(window_label) {
        save_geometry(app, state, channel);
        let config = state.config.lock().unwrap().clone();
        let _ = save_config(&state.data_dir, &config);
    }
}

