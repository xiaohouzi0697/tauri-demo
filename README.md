# Tauri HelloWorld Demo

一个使用 Tauri 2、Vue 3、TypeScript 和 Rust 构建的简单桌面应用。窗口内只有一个 `HelloWorld` 按钮，点击后通过 Rust 命令弹出 `HelloWorld!` 原生消息框。

## 环境要求

- Node.js 20.19+（当前项目已使用 Node.js 24 验证）
- Rust 工具链（通过 [rustup](https://rustup.rs/) 安装）
- Windows 上还需要 Microsoft Visual C++ Build Tools 和 WebView2 Runtime

## 安装依赖

```powershell
npm install
```

## 开发运行

```powershell
npm run tauri dev
```

## 构建桌面应用

```powershell
npm run tauri build
```

生成的安装包位于 `src-tauri/target/release/bundle/`。

## 仅构建前端

```powershell
npm run build
```

## 代码结构

- `src/App.vue`：Vue 页面和 HelloWorld 按钮
- `src-tauri/src/lib.rs`：Rust `hello_world` 命令与原生消息框
- `src-tauri/tauri.conf.json`：窗口、构建和打包配置
- `src-tauri/capabilities/default.json`：窗口权限配置
