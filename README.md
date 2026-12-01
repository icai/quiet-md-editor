# quiet-md-editor

Quiet.md 的**块级 Markdown 编辑 / 渲染层**，从桌面应用中剥离出来，做成可嵌入的
[GPUI](https://gpui.rs) 库。当前由 Reminder 使用与维护；上游代码来自
[Quiet.md](https://github.com/s1dashu/quiet-md)（MIT）。

Upstream Quiet.md's block Markdown editing and rendering layer, extracted as an
embeddable GPUI library. Powers the notes editor in Reminder.

## 由 Reminder 驱动

这个编辑器是 [Reminder](https://reminder.w3cub.com/) 的笔记编辑器内核——一款
macOS 原生的提醒与桌面宠物应用：到点了，桌上的猫会走过来提醒你。Reminder 使用
Rust + GPUI 编写，没有 WebView、没有 JavaScript 运行时，数据只留在本地。

想看看它在实际产品里的样子：

- 官网：[https://reminder.w3cub.com/](https://reminder.w3cub.com/)
- App Store：[https://apps.apple.com/app/id6776577400](https://apps.apple.com/app/id6776577400)
- GitHub Releases（macOS 安装包）：[https://github.com/petreminder/reminder/releases](https://github.com/petreminder/reminder/releases)
- 宿主工程：[https://github.com/icai/reminder-gpui](https://github.com/icai/reminder-gpui)

## 能力

- **块级所见即所得**：标题、列表、待办、引用、代码块、分割线、表格、图片、网格、封面
- **数学公式**：KaTeX 排版，字体资源随 crate 一起打包
- **交互**：查找替换、拖拽、选区统计、倒计时、链接、附件、表情选择器、快捷键提示
- **主题**：Notion / Craft / Obsidian / Feishu 四套内置主题，配色 token 可覆盖
- **国际化**：25 种语言包（`src/i18n/*.json`），运行期切换
- **嵌入模式**：`embed` 模块提供 `EditorView`、`ReminderEdit`、`PageWidth` 等接口，
  宿主可以隐藏编辑器自带的标题/封面、接管附件读写与资源路径

## 接入方式

本 crate 是 workspace 成员，依赖由宿主 workspace 统一提供：

```toml
# 宿主 workspace 的 Cargo.toml
[workspace.dependencies]
quiet-md-editor = { path = "crates/quiet-md-editor" }

[patch.crates-io]
# 必须与宿主 gpui-kit 指向同一份带扩展的 gpui-pre，否则会出现两套 GUI 运行时
gpui-pre = { path = "vendor/gpui-pre" }
```

库内部使用 `gpui = { package = "gpui-pre", version = "=0.3.12" }`，上游
`use gpui::…` 无需改动。`fdl_core` 文档引擎与 `anyhow` / `dirs` / `serde` /
`uuid` / `log` 走 workspace 继承，路径和版本以宿主工程为准。移植过程中对
GPUI 的 9 个扩展、资源查找顺序等约束，见 [PORTING.md](PORTING.md)。

最小接入示例：

```rust
quiet_md_editor::embed::init(quiet_md_editor::embed::library_root(data_dir), cx);
quiet_md_editor::embed::set_language(&locale);
quiet_md_editor::embed::set_accent((light.base, light.hover), (dark.base, dark.hover));
```

> 本 crate 没有独立的 `main`；单独 `cargo build` 需要先把它放进一个提供了
> `workspace.dependencies`、`fdl_core` 与 `gpui-pre` patch 的 workspace。
> 参考宿主工程 [reminder-gpui](https://github.com/icai/reminder-gpui)。

## 与上游的关系

上游项目：[Quiet.md](https://github.com/s1dashu/quiet-md) — 一个本地优先的
Markdown 桌面应用，MIT 许可。本仓库只保留它的编辑/渲染层（原 `crates/core`
与 `src/` 的相关模块），剪掉了应用外壳（侧栏、文件夹、搜索、更新、打印等），
并把图标切到 gpui-kit 内置的 Lucide。逐文件的差异与剪枝依据记录在
[PORTING.md](PORTING.md)。文档引擎 `fdl_core` 同样来自上游的 `crates/core`。

## 目录

```
.
├── src/                 编辑器实现（editor/、i18n/、主题、嵌入适配等）
├── assets/              KaTeX 字体与内置主题 CSS（由 build.rs 编进二进制）
├── build.rs             资源打包 + Windows 图标/版本信息
├── PORTING.md           从 Quiet.md 移植的完整记录
└── README.md
```

## 许可

MIT。上游代码版权归 s1dashu，移植与适配部分版权归 icai；详见 [LICENSE](LICENSE)
与上游 [THIRD_PARTY.md](https://github.com/s1dashu/quiet-md/blob/main/THIRD_PARTY.md)。
KaTeX 字体遵循其自带许可证（`assets/fonts/katex/LICENSE`）。
