//! 宿主嵌入层。
//!
//! 宿主只需要做两件事：
//!
//! 1. 启动时调用 [`init`]，告诉 quiet-md 自己的数据目录（偏好、附件都在里面）；
//! 2. 用 [`EditorView`] 把一段 Markdown 或一篇 `Document` 包成 `Entity`，
//!    塞进自己的容器里，就像 `gpui-notion` 的 `NotionEditor` 那样。
//!
//! 这一层刻意**不依赖 Reminder**：宿主传路径、传语言、传明暗，quiet-md 不反向
//! 引用宿主，所以 qdiff 之类的其它 app 也能直接用。

use gpui::*;
use std::path::{Path, PathBuf};

use crate::editor::{Editor, EditorEvent};
use crate::model::Document;
use crate::settings::{self, Lang};
use crate::store::Store;
pub use crate::store::PageWidth;

/// 宿主启动时调用一次（创建任何编辑器之前）。
///
/// `root` 是 quiet-md 库的根目录：`preferences.json`、附件（`.assets/`）都放在
/// 它下面。这里用 [`Store::pin_root_dir`]，**不会**改写独立 Quiet.md 应用的
/// `library.json`（那是它自己的库位置）。
pub fn init(root: PathBuf, cx: &mut App) {
    let _ = std::fs::create_dir_all(&root);
    Store::pin_root_dir(root);
    // 嵌入模式：标题 / 封面 / 大页边距由宿主负责，编辑器只画正文。
    settings::set_embedded(true);
    // 上游独立 app 在外壳里注册这些；剪掉外壳后必须由嵌入层补上，
    // 否则退格/删除、方向键、图床解码这些都不生效。
    crate::input::bind_keys(cx);
    crate::editor::keymap::bind_keys(cx);
    crate::editor::image::bind_keys(cx);
    crate::editor::image::init_pictures(cx);
    settings::load();
}

/// 宿主想恢复 quiet-md 的独立页面外观时调用（默认 `init` 已置为嵌入）。
pub fn set_embedded(on: bool) {
    settings::set_embedded(on);
    crate::themes::touch();
}

/// 宿主提供的附件入库函数：`(bytes, ext, name) -> Markdown 相对路径`。
pub type AssetImport =
    dyn Fn(&[u8], &str, Option<&str>) -> Result<String, String> + Send + Sync + 'static;
/// 宿主提供的附件解析函数：Markdown 相对路径 → 本地文件。
pub type AssetResolve = dyn Fn(&str) -> Option<PathBuf> + Send + Sync + 'static;

static ASSET_IMPORT: std::sync::RwLock<Option<std::sync::Arc<AssetImport>>> =
    std::sync::RwLock::new(None);
static ASSET_RESOLVE: std::sync::RwLock<Option<std::sync::Arc<AssetResolve>>> =
    std::sync::RwLock::new(None);

/// 把附件读写接到宿主的统一实现上（Reminder 用 `attachments/`，两个编辑器共用）。
///
/// 设置后 quiet-md 不再往自己的 `.assets` 写图片 / 文件，Markdown 里也只记
/// 宿主给的相对路径（如 `attachments/<hash>.jpg`）。
pub fn set_asset_hooks(import: std::sync::Arc<AssetImport>, resolve: std::sync::Arc<AssetResolve>) {
    *ASSET_IMPORT.write().unwrap_or_else(|e| e.into_inner()) = Some(import);
    *ASSET_RESOLVE.write().unwrap_or_else(|e| e.into_inner()) = Some(resolve);
}

/// 宿主是否接管了附件入库。
pub(crate) fn import_asset(
    bytes: &[u8],
    ext: &str,
    name: Option<&str>,
) -> Option<Result<String, String>> {
    ASSET_IMPORT
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .map(|import| import(bytes, ext, name))
}

/// 宿主是否能解析这个附件路径。
pub(crate) fn resolve_asset(src: &str) -> Option<PathBuf> {
    ASSET_RESOLVE
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .and_then(|resolve| resolve(src))
}

/// 主程序的语言代码（`zh-CN` / `en` / `ja` …）→ quiet-md 的 `Lang`。
pub fn lang_from(code: &str) -> Lang {
    Lang::from_code(code).unwrap_or(Lang::En)
}

/// 跟随宿主切换界面语言（quiet-md 的文案表是编译进去的，切换即生效）。
pub fn set_language(code: &str) {
    settings::show_lang(lang_from(code));
}

/// 跟随宿主的明暗外观；返回是否真的变了（变了要重绘编辑器）。
pub fn set_dark(dark: bool) -> bool {
    let changed = crate::theme::set_dark(dark);
    if changed {
        crate::themes::touch();
    }
    changed
}

/// [`EditorView`] 变化事件。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditorViewEvent {
    /// 文档内容变了（宿主据此标脏 / 落库）。
    Changed,
}

/// 把 quiet-md 的 [`Editor`] 包成一个可以直接 `child()` 进宿主容器的实体。
///
/// 排版、块渲染全在 `Editor` 里；这一层只负责：
/// * 用 Markdown / `Document` 建编辑器；
/// * 转发焦点；
/// * 把 `EditorEvent::Changed` 往上冒泡成 [`EditorViewEvent`]。
pub struct EditorView {
    editor: Entity<Editor>,
    /// 从库里打开的文档 id（`from_markdown` / `from_document` 时为 None）。
    doc_id: Option<String>,
    dirty: bool,
    _subs: Vec<Subscription>,
}

impl EventEmitter<EditorViewEvent> for EditorView {}

impl EditorView {
    /// 从 Markdown 建一个编辑器（任务备注、临时预览都走这条）。
    pub fn from_markdown(
        text: &str,
        title: &str,
        modified: u64,
        page_width: PageWidth,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let doc = crate::markdown::parse_file(text, title, None);
        Self::from_document(doc, modified, page_width, window, cx)
    }

    /// 从已经解析好的 [`Document`] 建编辑器。
    pub fn from_document(
        doc: Document,
        modified: u64,
        page_width: PageWidth,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        // quiet-md 的配色 token 是全局的，这里跟随宿主窗口的明暗同步一次。
        set_dark(matches!(
            window.appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        ));
        let editor = cx.new(|cx| Editor::new(doc, modified, page_width, window, cx));
        let sub = cx.subscribe_in(&editor, window, |this: &mut Self, _, ev: &EditorEvent, _, cx| {
            if matches!(ev, EditorEvent::Changed) {
                this.dirty = true;
                cx.emit(EditorViewEvent::Changed);
            }
        });
        Self {
            editor,
            doc_id: None,
            dirty: false,
            _subs: vec![sub],
        }
    }

    /// 从 quiet-md 库里打开一篇文档（`Store::pin_root_dir` 之后可用）。
    pub fn open(
        doc_id: &str,
        page_width: PageWidth,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<Self> {
        let store = Store::open()?;
        let doc = store.load(doc_id)?;
        let mut view = Self::from_document(doc, 0, page_width, window, cx);
        view.doc_id = Some(doc_id.to_string());
        Ok(view)
    }

    /// 内部编辑器（宿主想调它的公开 API 时用）。
    pub fn editor(&self) -> &Entity<Editor> {
        &self.editor
    }

    /// 从库里打开的文档 id。
    pub fn doc_id(&self) -> Option<&str> {
        self.doc_id.as_deref()
    }

    /// 自上次创建 / 清脏以来是否有编辑。
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// 宿主落库后调用。
    pub fn clear_dirty(&mut self) {
        self.dirty = false;
    }

    /// 当前文档（宿主自己序列化时用）。
    pub fn document(&self, cx: &App) -> Document {
        self.editor.read(cx).core.doc.clone()
    }

    /// 当前文档序列化成 Markdown（宿主落库用）。
    ///
    /// 用 `in_place`：不写 `# 标题`（标题由宿主单独存），图片 / 文件保留原始
    /// src，正好和 `from_markdown` 对称。
    pub fn markdown(&self, cx: &App) -> String {
        let doc = &self.editor.read(cx).core.doc;
        crate::markdown::export(
            doc,
            &crate::markdown::Options {
                in_place: true,
                ..Default::default()
            },
        )
        .text
    }

    /// 把焦点交给正文（新建笔记 / 列表回车时）。
    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.focus_handle(cx).focus(window, cx);
    }

    /// 只读渲染（阅读模式）：看排版、不接受输入。
    pub fn set_read_only(&mut self, read_only: bool, cx: &mut Context<Self>) {
        self.editor.update(cx, |editor, cx| {
            editor.read_only = read_only;
            cx.notify();
        });
    }
}

impl Focusable for EditorView {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.editor.read(cx).focus.clone()
    }
}

impl Render for EditorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // 上游在窗口根每帧调一次：图床（悬空图片重建、缩放变化）靠它续命。
        crate::editor::image::frame_drawn(window, cx);
        div().size_full().child(self.editor.clone())
    }
}

/// 把任意路径转成 quiet-md 可用的库根目录（宿主数据目录下的一层子目录）。
pub fn library_root(data_dir: impl AsRef<Path>) -> PathBuf {
    data_dir.as_ref().join("quiet-md")
}
