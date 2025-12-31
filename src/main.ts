import { invoke } from "@tauri-apps/api/core";
import "./style.css";

type SearchItem = {
  id: string;
  title: string;
  subtitle?: string | null;
  kind: "action" | "link" | "command";
};

function safeBackendLog(level: string, message: string) {
  void invoke("frontend_log", { level, message }).catch(() => {
    // ignore (backend might not be ready yet)
  });
}

safeBackendLog("info", `frontend boot: href=${window.location.href}`);
window.addEventListener("error", (ev) => {
  const msg = (ev as ErrorEvent).message ?? "unknown";
  const file = (ev as ErrorEvent).filename ?? "";
  const line = (ev as ErrorEvent).lineno ?? 0;
  const col = (ev as ErrorEvent).colno ?? 0;
  safeBackendLog("error", `window.error: ${msg} @ ${file}:${line}:${col}`);
});
window.addEventListener("unhandledrejection", (ev) => {
  const reason = (ev as PromiseRejectionEvent).reason;
  safeBackendLog("error", `unhandledrejection: ${String(reason)}`);
});

const app = document.querySelector<HTMLDivElement>("#app");
if (!app) throw new Error("#app not found");
safeBackendLog("info", "#app found");

app.innerHTML = `
  <div class="window">
    <div class="drag-bar" data-tauri-drag-region>
      <div class="drag-spacer" data-tauri-drag-region></div>
      <button id="close" class="icon-btn" aria-label="close">×</button>
    </div>
    <div class="search">
      <input id="q" class="search-input" placeholder="输入以搜索..." autocomplete="off" />
      <div class="hint">Enter 运行 · ↑↓ 选择 · Esc 关闭</div>
    </div>
    <ul id="list" class="list" aria-label="results"></ul>
    <div id="status" class="status"></div>
  </div>
`;
safeBackendLog("info", "UI template injected");

const input = document.querySelector<HTMLInputElement>("#q");
const list = document.querySelector<HTMLUListElement>("#list");
const status = document.querySelector<HTMLDivElement>("#status");
const closeBtn = document.querySelector<HTMLButtonElement>("#close");
if (!input || !list || !status) throw new Error("UI nodes not found");
if (!closeBtn) throw new Error("close button not found");
safeBackendLog("info", "UI nodes ready");

let items: SearchItem[] = [];
let activeIndex = 0;
let lastQuery = "";

function render() {
  list.innerHTML = "";
  if (items.length === 0) {
    const empty = document.createElement("li");
    empty.className = "empty";
    empty.textContent = lastQuery ? "没有匹配结果" : "输入关键字开始搜索";
    list.appendChild(empty);
    return;
  }

  items.forEach((it, idx) => {
    const li = document.createElement("li");
    li.className = "item";
    if (idx === activeIndex) li.classList.add("active");

    const title = document.createElement("div");
    title.className = "title";
    title.textContent = it.title;

    const meta = document.createElement("div");
    meta.className = "meta";
    const left = document.createElement("span");
    left.className = "kind";
    left.textContent = it.kind;
    const right = document.createElement("span");
    right.className = "subtitle";
    right.textContent = it.subtitle ?? "";
    meta.appendChild(left);
    meta.appendChild(right);

    li.appendChild(title);
    li.appendChild(meta);

    li.addEventListener("mousemove", () => {
      activeIndex = idx;
      highlight();
    });
    li.addEventListener("click", () => runActive());

    list.appendChild(li);
  });
}

function highlight() {
  const nodes = list.querySelectorAll<HTMLLIElement>(".item");
  nodes.forEach((n, i) => n.classList.toggle("active", i === activeIndex));
}

function clampActive() {
  if (items.length === 0) {
    activeIndex = 0;
    return;
  }
  activeIndex = Math.max(0, Math.min(activeIndex, items.length - 1));
}

async function doSearch(query: string) {
  lastQuery = query;
  try {
    status.textContent = "";
    const result = await invoke<SearchItem[]>("search", { query });
    items = result;
    clampActive();
    render();
  } catch (e) {
    safeBackendLog("error", `doSearch failed: ${String(e)}`);
    status.textContent = `搜索失败：${String(e)}`;
  }
}

async function runActive() {
  const it = items[activeIndex];
  if (!it) return;
  try {
    status.textContent = "";
    const msg = await invoke<string>("run_action", { id: it.id });
    status.textContent = msg;
  } catch (e) {
    safeBackendLog("error", `runActive failed: ${String(e)}`);
    status.textContent = `运行失败：${String(e)}`;
  }
}

let searchTimer: number | undefined;
function scheduleSearch(query: string) {
  if (searchTimer) window.clearTimeout(searchTimer);
  searchTimer = window.setTimeout(() => doSearch(query), 60);
}

input.addEventListener("input", () => scheduleSearch(input.value.trim()));
input.addEventListener("keydown", (ev) => {
  if (ev.key === "ArrowDown") {
    ev.preventDefault();
    activeIndex += 1;
    clampActive();
    highlight();
    return;
  }
  if (ev.key === "ArrowUp") {
    ev.preventDefault();
    activeIndex -= 1;
    clampActive();
    highlight();
    return;
  }
  if (ev.key === "Enter") {
    ev.preventDefault();
    void runActive();
    return;
  }
  if (ev.key === "Escape") {
    ev.preventDefault();
    void invoke("hide_window");
  }
});

closeBtn.addEventListener("click", () => void invoke("hide_window"));

// Initial focus + initial results
input.focus();
void doSearch("");
safeBackendLog("info", "init done");
