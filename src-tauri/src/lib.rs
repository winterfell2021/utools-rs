#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .invoke_handler(tauri::generate_handler![search, run_action, hide_window])
    .setup(|app| {
      if cfg!(debug_assertions) {
        app.handle().plugin(
          tauri_plugin_log::Builder::default()
            .level(log::LevelFilter::Info)
            .build(),
        )?;
      }
      Ok(())
    })
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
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
  let q = query.trim().to_lowercase();
  let mut items = all_items();

  if q.is_empty() {
    return items;
  }

  items.retain(|it| it.title.to_lowercase().contains(&q));
  items
}

#[tauri::command]
fn run_action(id: String, app: tauri::AppHandle, window: tauri::Window) -> Result<String, String> {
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
  window.hide().map_err(|e| e.to_string())
}
