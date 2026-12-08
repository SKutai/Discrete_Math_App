//! Discrete Math Lab desktop shell: a native window (tao + wry WebView)
//! showing the Trunk build of `crates/dm-web` through the custom protocol
//! `dm://localhost/`.
//!
//! The web build is read from disk at runtime (so `cargo test` never needs
//! it), from the first of:
//! 1. `$DM_DIST`;
//! 2. `<executable>/../Resources/dist` (inside the `.app` bundle);
//! 3. `crates/dm-web/dist` of this checkout (development).
//!
//! `DM_SMOKE=1`: open the window, wait until the app has rendered the §1.3
//! lesson with typeset math, print one line `SMOKE_OK {...}` or
//! `SMOKE_FAIL {...}` and exit 0 / 1 (timeout 30 s).
//! `DM_DEV_URL=http://127.0.0.1:8110/`: load a `trunk serve` instead.

use std::borrow::Cow;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use muda::{Menu, PredefinedMenuItem, Submenu};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::WindowBuilder;
use wry::http::header::CONTENT_TYPE;
use wry::http::{Request, Response, StatusCode};
use wry::WebViewBuilder;

const TITLE: &str = "Discrete Math Lab";
const SCHEME: &str = "dm";
const START_URL: &str = "dm://localhost/index.html";
const SMOKE_URL: &str = "dm://localhost/index.html#/s/1.3";
const SMOKE_TIMEOUT: Duration = Duration::from_secs(30);

/// Injected at document start in smoke mode. Polls until the shell, the
/// section title and typeset math are present, then reports through IPC.
const SMOKE_JS: &str = r#"
(function () {
  if (window.top !== window || window.__dmSmoke) return;
  window.__dmSmoke = true;
  var errors = [];
  window.addEventListener('error', function (e) { errors.push(String(e.message || e)); });
  window.addEventListener('unhandledrejection', function (e) { errors.push('rejection: ' + String(e.reason)); });
  var t0 = Date.now();
  var timer = setInterval(function () {
    var app = document.getElementById('app');
    var sidebar = document.querySelector('[data-testid="sidebar"]');
    var title = document.querySelector('[data-testid="section-title"]');
    var katex = document.querySelectorAll('.katex').length;
    var katexErrors = document.querySelectorAll('.katex-error').length;
    var done = app && sidebar && title && katex > 0;
    if (!done && errors.length === 0 && Date.now() - t0 < 25000) return;
    clearInterval(timer);
    var report = {
      ok: !!done && errors.length === 0,
      title: title ? title.textContent : null,
      sections: document.querySelectorAll('[data-testid="sidebar"] [data-section]').length,
      katex: katex,
      katexErrors: katexErrors,
      errors: errors,
      ms: Date.now() - t0
    };
    window.ipc.postMessage(JSON.stringify(report));
  }, 100);
})();
"#;

static SMOKE_DONE: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Copy)]
enum UserEvent {
    Quit,
}

fn mime_for(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "wasm" => "application/wasm",
        "css" => "text/css; charset=utf-8",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "ico" => "image/x-icon",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

/// The directory holding the web build, if one with an index.html exists.
fn find_dist() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(d) = std::env::var("DM_DIST") {
        candidates.push(PathBuf::from(d));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(macos) = exe.parent() {
            candidates.push(macos.join("../Resources/dist"));
        }
    }
    candidates.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("../dm-web/dist"));
    candidates
        .into_iter()
        .find(|d| d.join("index.html").is_file())
}

/// Maps a request path to a file under `dist`, refusing `..` and absolute parts.
fn resolve(dist: &Path, raw: &str) -> Option<PathBuf> {
    let rel = Path::new(raw.trim_start_matches('/'));
    if rel.components().any(|c| !matches!(c, Component::Normal(_))) {
        return None;
    }
    let path = dist.join(rel);
    path.is_file().then_some(path)
}

/// `dm://localhost/<path>` -> file in dist; unknown paths fall back to index.html.
fn serve(dist: &Path, request: &Request<Vec<u8>>) -> Response<Cow<'static, [u8]>> {
    let raw = request.uri().path();
    let path = resolve(dist, raw).unwrap_or_else(|| dist.join("index.html"));
    let mime = mime_for(&path.to_string_lossy());
    match std::fs::read(&path) {
        Ok(bytes) => Response::builder()
            .status(StatusCode::OK)
            .header(CONTENT_TYPE, mime)
            .body(Cow::Owned(bytes)),
        Err(_) => Response::builder()
            .status(StatusCode::NOT_FOUND)
            .header(CONTENT_TYPE, "text/plain")
            .body(Cow::Borrowed(&b"not found"[..])),
    }
    .unwrap_or_else(|_| Response::new(Cow::Borrowed(&b""[..])))
}

/// Without a menu bar a macOS app has no Cmd+Q and no Cmd+C / Cmd+V in the WebView.
fn build_menu() -> muda::Result<Menu> {
    let menu = Menu::new();
    let app_menu = Submenu::with_items(
        TITLE,
        true,
        &[
            &PredefinedMenuItem::about(None, None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::hide(None),
            &PredefinedMenuItem::hide_others(None),
            &PredefinedMenuItem::show_all(None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::quit(None),
        ],
    )?;
    let edit_menu = Submenu::with_items(
        "Edit",
        true,
        &[
            &PredefinedMenuItem::undo(None),
            &PredefinedMenuItem::redo(None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::cut(None),
            &PredefinedMenuItem::copy(None),
            &PredefinedMenuItem::paste(None),
            &PredefinedMenuItem::select_all(None),
        ],
    )?;
    let window_menu = Submenu::with_items(
        "Window",
        true,
        &[
            &PredefinedMenuItem::minimize(None),
            &PredefinedMenuItem::zoom(None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::close_window(None),
        ],
    )?;
    menu.append_items(&[&app_menu, &edit_menu, &window_menu])?;
    #[cfg(target_os = "macos")]
    {
        menu.init_for_nsapp();
        window_menu.set_as_windows_menu_for_nsapp();
    }
    Ok(menu)
}

fn main() {
    let smoke = std::env::var("DM_SMOKE").is_ok_and(|v| v == "1");
    let dev_url = std::env::var("DM_DEV_URL").ok();
    let dist = find_dist();
    if dist.is_none() && dev_url.is_none() {
        let msg = "no web build found: run `trunk build` in crates/dm-web (or set DM_DIST)";
        if smoke {
            println!("SMOKE_FAIL {{\"error\": \"{msg}\"}}");
        } else {
            eprintln!("dm-desktop: {msg}");
        }
        std::process::exit(1);
    }
    let start_url =
        dev_url.unwrap_or_else(|| if smoke { SMOKE_URL } else { START_URL }.to_string());

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let window = match WindowBuilder::new()
        .with_title(TITLE)
        .with_inner_size(LogicalSize::new(1280.0, 820.0))
        .build(&event_loop)
    {
        Ok(w) => w,
        Err(e) => {
            println!("SMOKE_FAIL {{\"error\": \"window: {e}\"}}");
            std::process::exit(1);
        }
    };
    let menu = build_menu().ok();

    let serve_dir = dist.clone().unwrap_or_default();
    let mut builder = WebViewBuilder::new()
        .with_custom_protocol(SCHEME.into(), move |_id, request| {
            serve(&serve_dir, &request)
        })
        .with_devtools(cfg!(debug_assertions))
        .with_url(start_url);
    if smoke {
        builder = builder
            .with_initialization_script(SMOKE_JS)
            .with_ipc_handler(move |req: Request<String>| {
                if SMOKE_DONE.swap(true, Ordering::SeqCst) {
                    return;
                }
                let msg = req.body();
                if msg.starts_with("{\"ok\":true") {
                    println!("SMOKE_OK {msg}");
                    let _ = proxy.send_event(UserEvent::Quit);
                } else {
                    println!("SMOKE_FAIL {msg}");
                    std::process::exit(1);
                }
            });
        // Watchdog independent of the event loop.
        std::thread::spawn(|| {
            std::thread::sleep(SMOKE_TIMEOUT);
            if !SMOKE_DONE.load(Ordering::SeqCst) {
                println!("SMOKE_FAIL {{\"error\": \"timeout\"}}");
                std::process::exit(1);
            }
        });
    }
    let webview = match builder.build(&window) {
        Ok(w) => w,
        Err(e) => {
            println!("SMOKE_FAIL {{\"error\": \"webview: {e}\"}}");
            std::process::exit(1);
        }
    };

    event_loop.run(move |event, _, control_flow| {
        let _keep_alive = (&menu, &webview);
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            }
            | Event::UserEvent(UserEvent::Quit) => *control_flow = ControlFlow::Exit,
            _ => {}
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mime_types() {
        assert_eq!(mime_for("a/b.wasm"), "application/wasm");
        assert_eq!(mime_for("index.html"), "text/html; charset=utf-8");
        assert_eq!(mime_for("x"), "application/octet-stream");
    }

    #[test]
    fn resolve_refuses_escapes() {
        let dir = std::env::temp_dir();
        assert!(resolve(&dir, "/../etc/passwd").is_none());
        assert!(resolve(&dir, "/a/../../b").is_none());
        assert!(resolve(&dir, "/definitely-missing-file.xyz").is_none());
    }
}
