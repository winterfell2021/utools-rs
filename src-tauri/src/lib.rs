use std::{
  fs::OpenOptions,
  path::PathBuf,
  sync::{Once, OnceLock},
  time::{SystemTime, UNIX_EPOCH},
};

use tauri::Manager;

static LOG_PATH: OnceLock<PathBuf> = OnceLock::new();
static LOG_INIT: Once = Once::new();

fn compute_log_path() -> PathBuf {
  let from_exe = std::env::current_exe()
    .ok()
    .and_then(|p| p.parent().map(|dir| dir.join("run.log")));
  if let Some(p) = from_exe {
    return p;
  }

  std::env::current_dir()
    .unwrap_or_else(|_| PathBuf::from("."))
    .join("run.log")
}

fn log_path() -> &'static PathBuf {
  LOG_PATH.get_or_init(compute_log_path)
}

fn ts() -> String {
  let d = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .unwrap_or_default();
  format!("{}.{:03}", d.as_secs(), d.subsec_millis())
}

fn level_from_env() -> log::LevelFilter {
  match std::env::var("UTOOLS_RS_LOG")
    .ok()
    .unwrap_or_default()
    .to_lowercase()
    .as_str()
  {
    "off" => log::LevelFilter::Off,
    "error" => log::LevelFilter::Error,
    "warn" => log::LevelFilter::Warn,
    "info" => log::LevelFilter::Info,
    "debug" => log::LevelFilter::Debug,
    "trace" => log::LevelFilter::Trace,
    _ => {
      if cfg!(debug_assertions) {
        log::LevelFilter::Debug
      } else {
        log::LevelFilter::Info
      }
    }
  }
}

fn init_logging() {
  LOG_INIT.call_once(|| {
    let path = log_path().clone();
    let level = level_from_env();

    let file = OpenOptions::new().create(true).append(true).open(&path);
    let dispatch = fern::Dispatch::new().format(|out, message, record| {
      out.finish(format_args!(
        "[{}][{}][{}] {}",
        ts(),
        record.level(),
        record.target(),
        message
      ))
    });

    match file {
      Ok(file) => {
        let _ = dispatch.level(level).chain(file).apply();
      }
      Err(err) => {
        let _ = dispatch.level(level).chain(std::io::stderr()).apply();
        eprintln!("failed to open log file at {}: {err}", path.display());
      }
    }

    std::panic::set_hook(Box::new(|info| {
      log::error!("panic: {info}");
    }));

    log::info!("===============================");
    log::info!("uTools-RS starting v{}", env!("CARGO_PKG_VERSION"));
    log::info!("log file: {}", path.display());
    log::info!("current_exe: {:?}", std::env::current_exe().ok());
    log::info!("current_dir: {:?}", std::env::current_dir().ok());
    log::info!("UTOOLS_RS_LOG: {:?}", std::env::var("UTOOLS_RS_LOG").ok());
    log::info!("===============================");
  });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  init_logging();
  log::info!("tauri::Builder::run() begin");

  let res = tauri::Builder::default()
    .invoke_handler(tauri::generate_handler![
      search,
      run_action,
      hide_window,
      frontend_log,
      get_log_path
    ])
    .setup(|app| {
      log::info!("setup() begin");
      log::info!("app name: {}", app.package_info().name);
      log::info!("app version: {}", app.package_info().version);

      if let Some(window) = app.get_webview_window("main") {
        log::info!("main window found: {}", window.label());
      } else {
        log::warn!("main window not found (label=main)");
      }

      Ok(())
    })
    .on_page_load(|window, payload| {
      log::info!(
        "page load: window={} url={}",
        window.label(),
        payload.url()
      );
    })
    .on_window_event(|window, event| {
      log::debug!("window event: {} {:?}", window.label(), event);
    })
    .run(tauri::generate_context!());

  match res {
    Ok(_) => log::info!("tauri::Builder::run() end"),
    Err(err) => log::error!("tauri::Builder::run() error: {err}"),
  }
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct SearchItem {
  id: String,
  title: String,
  subtitle: Option<String>,
  kind: SearchKind,
}

#[derive(Debug, Clone, Copy, serde::Serialize)]
#[serde(rename_all = "lowercase")]
enum SearchKind {
  Action,
  Link,
  Command,
}

fn all_items() -> Vec<SearchItem> {
  vec![
    SearchItem {
      id: "home".into(),
      title: "项目主页".into(),
      subtitle: Some("（示例）打开链接/文档".into()),
      kind: SearchKind::Link,
    },
    SearchItem {
      id: "about".into(),
      title: "关于 uTools-RS".into(),
      subtitle: Some("一个超简版 uTools 风格 Tauri demo".into()),
      kind: SearchKind::Action,
    },
    SearchItem {
      id: "hello".into(),
      title: "Hello (Rust command)".into(),
      subtitle: Some("演示前端 invoke Rust".into()),
      kind: SearchKind::Command,
    },
    SearchItem {
      id: "settings".into(),
      title: "设置".into(),
      subtitle: Some("（未实现）".into()),
      kind: SearchKind::Action,
    },
    SearchItem {
      id: "quit".into(),
      title: "退出".into(),
      subtitle: Some("关闭应用".into()),
      kind: SearchKind::Action,
    },
  ]
}

#[tauri::command]
fn search(query: String) -> Vec<SearchItem> {
  log::info!("search(query={:?})", query);
  let q = query.trim().to_lowercase();
  let mut items = all_items();

  if q.is_empty() {
    return items;
  }

  items.retain(|it| it.title.to_lowercase().contains(&q));
  log::info!("search result count: {}", items.len());
  items
}

#[tauri::command]
fn run_action(id: String, app: tauri::AppHandle, window: tauri::Window) -> Result<String, String> {
  log::info!("run_action(id={:?})", id);
  match id.as_str() {
    "home" => Ok("这里可以接入 opener 插件来打开 URL（先占位）".into()),
    "about" => Ok("uTools-RS: uTools-ish UI + Rust invoke ✅".into()),
    "hello" => Ok("来自 Rust：叮！命令执行成功。".into()),
    "settings" => Ok("设置：还没开始写（正在施工）".into()),
    "quit" => {
      app.exit(0);
      Ok("bye".into())
    }
    "hide" => {
      window.hide().map_err(|e| e.to_string())?;
      Ok("已隐藏窗口".into())
    }
    _ => Ok(format!("未定义动作：{id}")),
  }
}

#[tauri::command]
fn hide_window(window: tauri::Window) -> Result<(), String> {
  log::info!("hide_window()");
  window.hide().map_err(|e| e.to_string())
}

#[tauri::command]
fn get_log_path() -> String {
  log_path().display().to_string()
}

#[tauri::command]
fn frontend_log(level: String, message: String) {
  match level.to_lowercase().as_str() {
    "trace" => log::trace!("[frontend] {message}"),
    "debug" => log::debug!("[frontend] {message}"),
    "warn" | "warning" => log::warn!("[frontend] {message}"),
    "error" => log::error!("[frontend] {message}"),
    _ => log::info!("[frontend] {message}"),
  }
}
