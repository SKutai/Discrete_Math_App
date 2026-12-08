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
//!
//! Progress persistence: WKWebView keeps localStorage for a custom-protocol
//! origin only when it feels like it, so the shell mirrors every `dm-lab.*`
//! localStorage write to `<data dir>/progress.json` over IPC and seeds
//! localStorage from that file at document start. The data dir is
//! `$DM_DATA_DIR`, else `~/Library/Application Support/Discrete Math Lab`.
//! In smoke mode without `DM_DATA_DIR` nothing is persisted (nothing is
//! written outside the project by accident). Smoke hooks:
//! `DM_SMOKE_SET_PROGRESS=<key>` adds that progress key before the app
//! loads; `DM_SMOKE_EXPECT_PROGRESS=<key>` makes the smoke fail unless the
//! progress contains the key.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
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
  var KEY = 'dm-lab.progress.v1';
  var setKey = window.__DM_SET, expectKey = window.__DM_EXPECT;
  function lines() { return (localStorage.getItem(KEY) || '').split('\n').filter(Boolean); }
  if (setKey) {
    var l = lines();
    if (l.indexOf(setKey) < 0) l.push(setKey);
    localStorage.setItem(KEY, l.join('\n'));
  }
  var t0 = Date.now();
  var timer = setInterval(function () {
    var app = document.getElementById('app');
    var sidebar = document.querySelector('[data-testid="sidebar"]');
    var title = document.querySelector('[data-testid="section-title"]');
    var katex = document.querySelectorAll('.katex').length;
    var katexErrors = document.querySelectorAll('.katex-error').length;
    var done = app && sidebar && title && katex > 0;
    if (done && expectKey && lines().indexOf(expectKey) < 0) {
      if (Date.now() - t0 < 5000) return;
      done = false;
      errors.push('expected progress key missing: ' + expectKey);
    }
    if (!done && errors.length === 0 && Date.now() - t0 < 25000) return;
    clearInterval(timer);
    var report = {
      ok: !!done && errors.length === 0,
      title: title ? title.textContent : null,
      sections: document.querySelectorAll('[data-testid="sidebar"] [data-section]').length,
      katex: katex,
      katexErrors: katexErrors,
      progress: lines().length,
      errors: errors,
      ms: Date.now() - t0
    };
    window.ipc.postMessage(JSON.stringify(report));
  }, 100);
})();
"#;

/// Injected at document start when persistence is on: seeds localStorage
/// from the saved file, then reports every `dm-lab.*` write and every `dm-theme` write to the shell
/// (keep in step with `persisted_key`).
const PERSIST_JS: &str = r#"
(function () {
  if (window.top !== window) return;
  var saved = window.__DM_SAVED || {};
  try { for (var k in saved) localStorage.setItem(k, saved[k]); } catch (e) {}
  var orig = Storage.prototype.setItem;
  Storage.prototype.setItem = function (k, v) {
    orig.call(this, k, v);
    if (this === window.localStorage && (String(k).indexOf('dm-lab.') === 0 || String(k) === 'dm-theme')) {
      window.ipc.postMessage(JSON.stringify({ dmStore: [String(k), String(v)] }));
    }
  };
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

/// Where progress is kept: `$DM_DATA_DIR`, else the app support folder.
/// `None` in smoke mode without `DM_DATA_DIR`.
fn data_dir(smoke: bool) -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("DM_DATA_DIR").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(d));
    }
    if smoke {
        return None;
    }
    let home = std::env::var_os("HOME")?;
    Some(Path::new(&home).join("Library/Application Support/Discrete Math Lab"))
}

/// The saved localStorage entries (empty when the file is missing or damaged).
fn load_saved(file: &Path) -> BTreeMap<String, String> {
    std::fs::read_to_string(file)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

/// Writes the entries atomically (temp file, then rename).
fn save(file: &Path, map: &BTreeMap<String, String>) -> std::io::Result<()> {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = file.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(map).unwrap_or_default())?;
    std::fs::rename(&tmp, file)
}

/// Keys mirrored to the data file: progress (`dm-lab.*`) and the theme choice.
fn persisted_key(k: &str) -> bool {
    k.starts_with("dm-lab.") || k == "dm-theme"
}

/// Handles an IPC `{"dmStore":[key,value]}` message; true if it was one.
fn handle_store(msg: &str, file: &Path, state: &Mutex<BTreeMap<String, String>>) -> bool {
    if !msg.starts_with("{\"dmStore\"") {
        return false;
    }
    #[derive(serde::Deserialize)]
    struct Store {
        #[serde(rename = "dmStore")]
        kv: (String, String),
    }
    if let Ok(Store { kv: (k, v) }) = serde_json::from_str(msg) {
        if persisted_key(&k) {
            if let Ok(mut m) = state.lock() {
                m.insert(k, v);
                if let Err(e) = save(file, &m) {
                    eprintln!(
                        "dm-desktop: cannot save progress to {}: {e}",
                        file.display()
                    );
                }
            }
        }
    }
    true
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
        let msg = "no web build found: run `scripts/build-app.sh` (builds the .app), or `trunk build` in crates/dm-web, or set DM_DIST";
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
    let progress_file = data_dir(smoke).map(|d| d.join("progress.json"));
    let state = Mutex::new(progress_file.as_deref().map(load_saved).unwrap_or_default());
    let js_str = |v: Option<String>| serde_json::to_string(&v).unwrap_or_else(|_| "null".into());
    let mut builder = WebViewBuilder::new()
        .with_custom_protocol(SCHEME.into(), move |_id, request| {
            serve(&serve_dir, &request)
        })
        .with_devtools(cfg!(debug_assertions))
        .with_url(start_url);
    if progress_file.is_some() {
        let saved = serde_json::to_string(&*state.lock().unwrap()).unwrap_or("{}".into());
        builder = builder
            .with_initialization_script(format!("window.__DM_SAVED = {saved};"))
            .with_initialization_script(PERSIST_JS);
    }
    if smoke {
        let set = js_str(std::env::var("DM_SMOKE_SET_PROGRESS").ok());
        let expect = js_str(std::env::var("DM_SMOKE_EXPECT_PROGRESS").ok());
        builder = builder.with_initialization_script(format!(
            "window.__DM_SET = {set}; window.__DM_EXPECT = {expect};"
        ));
        builder = builder.with_initialization_script(SMOKE_JS);
    }
    if smoke || progress_file.is_some() {
        builder = builder.with_ipc_handler(move |req: Request<String>| {
            let msg = req.body();
            if let Some(file) = &progress_file {
                if handle_store(msg, file, &state) {
                    return;
                }
            }
            if !smoke || SMOKE_DONE.swap(true, Ordering::SeqCst) {
                return;
            }
            if msg.starts_with("{\"ok\":true") {
                println!("SMOKE_OK {msg}");
                let _ = proxy.send_event(UserEvent::Quit);
            } else {
                println!("SMOKE_FAIL {msg}");
                std::process::exit(1);
            }
        });
    }
    if smoke {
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
    fn store_messages_round_trip() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target")
            .join(format!("dm-desktop-test-{}", std::process::id()));
        let file = dir.join("progress.json");
        let state = Mutex::new(BTreeMap::new());
        assert!(handle_store(
            r#"{"dmStore":["dm-lab.progress.v1","visited:1.3\npuzzle:1.3/a"]}"#,
            &file,
            &state
        ));
        assert!(handle_store(r#"{"dmStore":["other","x"]}"#, &file, &state));
        assert!(handle_store(
            r#"{"dmStore":["dm-theme","dark"]}"#,
            &file,
            &state
        ));
        assert!(!handle_store(r#"{"ok":true}"#, &file, &state));
        let back = load_saved(&file);
        assert_eq!(back.len(), 2);
        assert_eq!(back["dm-theme"], "dark");
        assert_eq!(back["dm-lab.progress.v1"], "visited:1.3\npuzzle:1.3/a");
        assert!(load_saved(&dir.join("missing.json")).is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn resolve_refuses_escapes() {
        let dir = std::env::temp_dir();
        assert!(resolve(&dir, "/../etc/passwd").is_none());
        assert!(resolve(&dir, "/a/../../b").is_none());
        assert!(resolve(&dir, "/definitely-missing-file.xyz").is_none());
    }
}
