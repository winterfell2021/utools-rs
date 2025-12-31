# uTools-RS (Tauri)

一个 **超简版 uTools 风格** 的 Tauri demo：中间一个搜索框 + 结果列表，前端通过 `invoke` 调 Rust 命令。

## 开发（本机）

前置：`Node.js`、`pnpm`、`Rust`。

```bash
pnpm install
pnpm tauri dev
```

## 构建（当前平台）

```bash
pnpm install
pnpm build
cargo build --release --manifest-path src-tauri/Cargo.toml
```

- 可执行文件输出：`target/release/utools-rs`（Windows 为 `target\\release\\utools-rs.exe`）

> 备注：本项目在 `src-tauri/tauri.conf.json` 里把 `"bundle.active"` 设成了 `false`，避免打包器依赖（你依然能拿到可直接运行的可执行文件）。

## Windows 直接可运行版本

### 方案 A：在 Windows 本机编译

1. 安装 Rust（MSVC toolchain 推荐）
2. 安装 Node.js + pnpm
3. 在项目根目录执行：

```powershell
pnpm install
pnpm build
cargo build --release --manifest-path src-tauri/Cargo.toml
```

产物位置：`target\\release\\utools-rs.exe`

### 方案 B：GitHub Actions 自动打包（推荐）

仓库里有工作流：`.github/workflows/build-windows.yml`  
在 GitHub 上运行后，会把 exe 和相关产物上传为 Artifact。
