//! KZ-Luncher v2.0 — Native Rust Desktop App (tao + wry WebView2 + embedded frontend).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(all(windows, target_env = "gnu"))]
mod webview2_loader;

use kz_luncher::api::{LauncherApi, UiEvent};
use kz_luncher::shell::open_url;
use rust_embed::Embed;
use serde::Deserialize;
use serde_json::Value;
use std::borrow::Cow;
use std::sync::Arc;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::WindowBuilder;
use wry::http::{header::CONTENT_TYPE, Response, StatusCode};
use wry::{DragDropEvent, WebViewBuilder};

#[derive(Embed)]
#[folder = "../frontend/"]
struct FrontendAssets;

#[derive(Debug, Deserialize)]
struct IpcCall {
    id: u64,
    method: String,
    #[serde(default)]
    args: Vec<Value>,
}

/// Universal bridge injected into WebView2 before app.js loads, providing 100% pywebview.api parity
/// plus native frameless titlebar drag & double-click maximize support.
const BRIDGE_INIT_JS: &str = r#"
(function() {
  if (window.pywebview) return;
  const pending = new Map();
  let seq = 1;

  window.__kzResolve = function(id, ok, payload) {
    const entry = pending.get(id);
    if (!entry) return;
    pending.delete(id);
    if (ok) {
      entry.resolve(payload);
    } else {
      entry.reject(new Error(typeof payload === 'string' ? payload : String(payload)));
    }
  };

  const apiProxy = new Proxy({}, {
    get(_target, prop) {
      if (typeof prop !== 'string') return undefined;
      return (...args) => new Promise((resolve, reject) => {
        const id = seq++;
        pending.set(id, { resolve, reject });
        window.ipc.postMessage(JSON.stringify({ id, method: prop, args }));
      });
    }
  });

  window.pywebview = { api: apiProxy };

  document.addEventListener('DOMContentLoaded', () => {
    document.addEventListener('mousedown', (e) => {
      if (e.button !== 0) return;
      const region = e.target && e.target.closest && e.target.closest('.pywebview-drag-region');
      if (!region) return;
      if (e.target.closest('button, input, select, textarea, a, [role="button"], .no-drag')) return;
      if (e.detail === 2) {
        window.pywebview.api.toggle_maximize();
      } else {
        window.pywebview.api.__drag_window();
      }
    });
    setTimeout(() => {
      window.dispatchEvent(new Event('pywebviewready'));
    }, 0);
  });
})();
"#;

/// True for pages served by the launcher itself (the embedded frontend).
fn is_app_url(url: &str) -> bool {
    url.starts_with("http://kz.localhost/") || url.starts_with("kz://localhost/")
}

fn mime_for_path(path: &str) -> &'static str {
    let low = path.to_ascii_lowercase();
    if low.ends_with(".html") || low.ends_with(".htm") {
        "text/html; charset=utf-8"
    } else if low.ends_with(".css") {
        "text/css; charset=utf-8"
    } else if low.ends_with(".js") || low.ends_with(".mjs") {
        "application/javascript; charset=utf-8"
    } else if low.ends_with(".json") {
        "application/json; charset=utf-8"
    } else if low.ends_with(".png") {
        "image/png"
    } else if low.ends_with(".jpg") || low.ends_with(".jpeg") {
        "image/jpeg"
    } else if low.ends_with(".webp") {
        "image/webp"
    } else if low.ends_with(".svg") {
        "image/svg+xml"
    } else if low.ends_with(".ico") {
        "image/x-icon"
    } else if low.ends_with(".woff2") {
        "font/woff2"
    } else {
        "application/octet-stream"
    }
}

fn parse_cli_args() -> (String, bool, Option<std::path::PathBuf>) {
    let mut args = std::env::args().skip(1);
    let mut launch_id = String::new();
    let mut self_check = false;
    let mut mrpack_file = None;
    while let Some(arg) = args.next() {
        if arg == "--launch" {
            if let Some(val) = args.next() {
                launch_id = val;
            }
        } else if let Some(val) = arg.strip_prefix("--launch=") {
            launch_id = val.to_string();
        } else if arg == "--version" || arg == "--self-check" {
            self_check = true;
        } else if arg.to_ascii_lowercase().ends_with(".mrpack") {
            let p = std::path::PathBuf::from(&arg);
            if p.is_file() {
                mrpack_file = Some(p);
            }
        }
    }
    (launch_id, self_check, mrpack_file)
}

#[cfg(windows)]
fn set_windows_app_id() {
    use windows_sys::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
    let wide: Vec<u16> = "kz.luncher.desktop.2\0".encode_utf16().collect();
    unsafe {
        let _ = SetCurrentProcessExplicitAppUserModelID(wide.as_ptr());
    }
}

#[cfg(windows)]
fn apply_windows11_dwm(window: &tao::window::Window) {
    use tao::platform::windows::WindowExtWindows;
    use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
    let hwnd = window.hwnd() as _;
    unsafe {
        // DWMWA_USE_IMMERSIVE_DARK_MODE = 20 (native dark titlebar on Windows 10/11)
        let dark: i32 = 1;
        let _ = DwmSetWindowAttribute(
            hwnd,
            20,
            &dark as *const i32 as *const _,
            std::mem::size_of::<i32>() as u32,
        );
        // DWMWA_WINDOW_CORNER_PREFERENCE = 33, DWMWCP_ROUND = 2 (Windows 11 rounded corners)
        let round: i32 = 2;
        let _ = DwmSetWindowAttribute(
            hwnd,
            33,
            &round as *const i32 as *const _,
            std::mem::size_of::<i32>() as u32,
        );
    }
}

#[cfg(windows)]
fn apply_embedded_window_icon(window: &tao::window::Window) {
    use tao::platform::windows::WindowExtWindows;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        LoadImageW, SendMessageW, IMAGE_ICON, LR_LOADFROMFILE, WM_SETICON,
    };
    let Some(ico_file) = FrontendAssets::get("assets/icon.ico") else {
        return;
    };
    let tmp_ico = std::env::temp_dir().join("kz_luncher_icon_v2.ico");
    let _ = std::fs::write(&tmp_ico, ico_file.data.as_ref());
    let wide: Vec<u16> = tmp_ico
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let hwnd = window.hwnd() as _;
    unsafe {
        let h_big = LoadImageW(std::ptr::null_mut(), wide.as_ptr(), IMAGE_ICON, 48, 48, LR_LOADFROMFILE);
        let h_small = LoadImageW(std::ptr::null_mut(), wide.as_ptr(), IMAGE_ICON, 16, 16, LR_LOADFROMFILE);
        if !h_big.is_null() {
            SendMessageW(hwnd, WM_SETICON, 1, h_big as isize);
        }
        if !h_small.is_null() {
            SendMessageW(hwnd, WM_SETICON, 0, h_small as isize);
        }
    }
}

fn main() {
    let (auto_launch, self_check, initial_mrpack) = parse_cli_args();
    if self_check {
        let sink = Arc::new(|_ev: UiEvent| {});
        let api = LauncherApi::new(None, String::new(), sink);
        let state = api.dispatch("get_initial_state", &[]).expect("get_initial_state failed");
        let inst_count = state["instances"].as_array().map(|a| a.len()).unwrap_or(0);
        let acc_name = state["active_account"]["username"].as_str().unwrap_or("?");
        let theme = state["settings"]["theme"].as_str().unwrap_or("?");
        println!(
            "KZ-Luncher v{} (Native Rust + WebView2, {} embedded frontend assets, companion JAR {} bytes, {} instance(s), account={}, theme={})",
            kz_luncher::updater::APP_VERSION,
            FrontendAssets::iter().count(),
            kz_luncher::companion::BUNDLED_COMPANION_JAR_BYTES.len(),
            inst_count,
            acc_name,
            theme,
        );
        return;
    }

    #[cfg(windows)]
    set_windows_app_id();

    let event_loop = EventLoopBuilder::<UiEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let sink_proxy = proxy.clone();
    let event_sink = Arc::new(move |ev: UiEvent| {
        let _ = sink_proxy.send_event(ev);
    });

    let api = LauncherApi::new(None, auto_launch, event_sink);
    if let Some(mrpack_path) = initial_mrpack {
        let api_mr = Arc::clone(&api);
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(1200));
            api_mr.import_dropped_paths(vec![mrpack_path], None);
        });
    }
    let native_frame = api.config.lock().unwrap().settings.native_window_frame;

    let window = WindowBuilder::new()
        .with_title("KZ-Luncher")
        .with_inner_size(LogicalSize::new(1260.0, 780.0))
        .with_min_inner_size(LogicalSize::new(1020.0, 650.0))
        .with_decorations(native_frame)
        .with_resizable(true)
        .build(&event_loop)
        .expect("Impossible de créer la fenêtre KZ-Luncher");

    #[cfg(windows)]
    {
        apply_embedded_window_icon(&window);
        apply_windows11_dwm(&window);
    }

    let api_ipc = Arc::clone(&api);
    let api_drop = Arc::clone(&api);
    let proxy_ipc = proxy.clone();

    let start_url = if cfg!(windows) {
        "http://kz.localhost/index.html"
    } else {
        "kz://localhost/index.html"
    };

    let webview = WebViewBuilder::new()
        .with_background_color((12, 13, 16, 255))
        .with_initialization_script(BRIDGE_INIT_JS)
        .with_custom_protocol("kz".to_string(), move |_webview_id, request| {
            let raw_path = request.uri().path().trim_start_matches('/');
            let asset_path = if raw_path.is_empty() {
                "index.html"
            } else {
                raw_path
            };
            match FrontendAssets::get(asset_path) {
                Some(file) => Response::builder()
                    .status(StatusCode::OK)
                    .header(CONTENT_TYPE, mime_for_path(asset_path))
                    .body(Cow::Owned(file.data.into_owned()))
                    .unwrap(),
                None => Response::builder()
                    .status(StatusCode::NOT_FOUND)
                    .header(CONTENT_TYPE, "text/plain; charset=utf-8")
                    .body(Cow::Borrowed(b"404 Not Found" as &[u8]))
                    .unwrap(),
            }
        })
        // The window only ever shows the embedded interface: a web page loaded in it would
        // receive the launcher API. Links go to the system browser instead.
        .with_navigation_handler(|url| {
            let inside = is_app_url(&url);
            if !inside {
                open_url(&url);
            }
            inside
        })
        .with_new_window_req_handler(|url| {
            open_url(&url);
            false
        })
        .with_ipc_handler(move |req| {
            if !is_app_url(&req.uri().to_string()) {
                return;
            }
            let body = req.body().clone();
            let Ok(call) = serde_json::from_str::<IpcCall>(&body) else {
                return;
            };
            let api_worker = Arc::clone(&api_ipc);
            let proxy_worker = proxy_ipc.clone();
            std::thread::spawn(move || {
                let (ok, payload_json) = match api_worker.dispatch(&call.method, &call.args) {
                    Ok(val) => (
                        true,
                        serde_json::to_string(&val).unwrap_or_else(|_| "null".to_string()),
                    ),
                    Err(err) => (
                        false,
                        serde_json::to_string(&err).unwrap_or_else(|_| "\"Erreur\"".to_string()),
                    ),
                };
                let js = format!(
                    "window.__kzResolve && window.__kzResolve({}, {}, {});",
                    call.id, ok, payload_json
                );
                let _ = proxy_worker.send_event(UiEvent::EvalJs(js));
            });
        })
        .with_drag_drop_handler(move |ev| {
            match ev {
                DragDropEvent::Enter { paths, .. } => {
                    api_drop.emit(
                        "drag_hover",
                        serde_json::json!({ "active": true, "count": paths.len() }),
                    );
                }
                DragDropEvent::Leave => {
                    api_drop.emit("drag_hover", serde_json::json!({ "active": false, "count": 0 }));
                }
                DragDropEvent::Drop { paths, .. } => {
                    api_drop.emit("drag_hover", serde_json::json!({ "active": false, "count": 0 }));
                    let api_worker = Arc::clone(&api_drop);
                    std::thread::spawn(move || {
                        let target = api_worker.drop_target();
                        api_worker.import_dropped_paths(paths, target);
                    });
                }
                _ => {}
            }
            true
        })
        .with_url(start_url)
        .build(&window)
        .expect("Impossible d'initialiser Edge WebView2");

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                api.discord.close();
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(ui_ev) => match ui_ev {
                UiEvent::EvalJs(script) => {
                    let _ = webview.evaluate_script(&script);
                }
                UiEvent::Minimize => {
                    window.set_minimized(true);
                }
                UiEvent::SetMaximized(max) => {
                    window.set_maximized(max);
                }
                UiEvent::DragWindow => {
                    let _ = window.drag_window();
                }
                UiEvent::Close => {
                    api.discord.close();
                    *control_flow = ControlFlow::Exit;
                }
            },
            _ => {}
        }
    });
}
