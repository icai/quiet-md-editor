//! quiet-md 的编辑/渲染层（移植版，上游 Quiet.md 0.1.7 / MIT）。
//!
//! 结构与 `crates/gpui-notion` 对齐：只保留「文档编辑器」这一层，宿主外壳
//! （首页、侧栏、文档树、搜索、回收站、设置窗口、更新、打印、原生标题栏）
//! 全部剪掉。剪枝依据：编辑器只依赖下面这些模块 ——
//!
//! * `editor/`：块模型、排版、交互（真正的渲染层）；
//! * `editor_theme` / `themes` / `theme` / `feishu_theme`：排版与配色 token；
//! * `editor_ui` / `ui`：菜单、浮层、提示条等编辑器内小部件；
//! * `settings`：语言与偏好（`text` / `tr` / `english` / `prefs`）；
//! * `i18n`：界面语言包（`src/i18n/*.json`，运行时读，可独立维护）；
//! * `shortcuts`：按键提示（`hint` / `pc_binding`）；
//! * `input`、`highlight`、`clipboard`、`assets`：输入法、代码高亮、剪贴板、图标。
//!
//! 兼容策略：上游 `use gpui::…` 不改 —— Cargo.toml 把 `gpui-pre 0.3.12` 重命名
//! 成 `gpui`，与宿主 `gpui-kit 0.9.1` 共用同一份 GPUI 运行时。
//!
//! 迁移进度与宿主接线见 `PORTING.md`：编译轮、宿主桥接、`EditorView` 已完成，
//! 下一步是把它挂进任务备注 / 笔记窗口做视觉验收。

// 界面语言包是运行期 JSON（`src/i18n/*.json`），由打包脚本拷进
// `Contents/Resources/i18n/editor`；查找顺序见 `i18n.rs`。
#![recursion_limit = "512"]

pub(crate) const APP_ID: &str = "com.s1dashu.quietmd";

// 上游把这几项以 `use` 引到 crate 根，子模块通过 `crate::model` / `crate::store`
// / `crate::time` 等路径访问；bin crate 里 `use` 在 crate 根对整棵树可见，
// 改成 lib 后必须显式 `pub(crate) use` 才能保持同样的解析结果。
// fdl_core 已内联为本 crate 的私有模块；上游源码里的 `crate::model` 等路径
// 由下面的 crate 根 re-export 解析，只有与编辑器 UI 同名的 `editor` 改名为
// `fdl_editor`（上游 5 处引用已同步改写）。
#[allow(dead_code, unused_imports)]
pub(crate) mod fdl_core;
pub(crate) use fdl_core::{
    data_images, docxml, emoji, fdl_editor, lang, markdown, model, palette, paste, store, time,
};

pub mod assets;
pub mod clipboard;

/// 上游的 devtools 是 FDL_SCRIPT 脚本驱动（bin crate 的 feature）。渲染层不需要
/// 脚本化，但 `editor/file.rs`、`editor/render.rs` 会读这几个入口，所以保留
/// 一个恒为空实现的模块，签名与上游一致。
pub mod devtools {
    pub static RENDER_NS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    pub fn scripted() -> bool {
        false
    }
    pub fn start(_: &mut gpui::Window, _: &mut gpui::App) {}
    pub fn take_pick() -> Option<Vec<std::path::PathBuf>> {
        None
    }
}

pub mod editor;
pub mod editor_theme;
pub mod editor_ui;
// 宿主嵌入层：init / EditorView / 语言与明暗跟随。
pub mod embed;
pub mod feishu_theme;
pub mod highlight;
pub mod i18n;
pub mod input;
pub mod settings;
pub mod shortcuts;
pub mod theme;
pub mod themes;
pub mod ui;
