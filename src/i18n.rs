//! 界面语言包。
//!
//! 与宿主（Reminder 的 `i18n/`）同一套约定：翻译放在二进制外面，一份语言一个
//! JSON 文件，运行时读。键是源码里的**中文串**（`tr("中文", "English")` 的 zh
//! 那半），值是译文；缺键时调用方回落到英文。
//!
//! 为什么键是中文：上游 Quiet.md 的文案表就是这么写的，两千多条译文已经按这个
//! 键对好了；换成点号键等于重翻一遍，收益只是好看。JSON 让语言包可以脱离二进制
//! 单独维护，这已经达到目的。
//!
//! 查找顺序（靠前的优先）：
//! 1. `QUIET_MD_I18N_DIR` 环境变量（测试 / 临时语言包）
//! 2. `<.app>/Contents/Resources/i18n/quiet-md`（打包后；`scripts/bundle.sh` /
//!    `packaging/macos/build-rust.sh` / `scripts/watch-dev.sh` 会拷进去）
//! 3. 仓库里的 `crates/quiet-md-editor/src/i18n`（`cargo run` / 开发树）
//! 4. 编进二进制的同一份 JSON（兜底：裸二进制、语言包缺失时仍然有译文）
//!
//! 放到 `quiet-md/` 二级目录而不是和主 i18n 混放，是为了两边各自升级、互不覆盖：
//! 主 i18n 的文件名是 `<locale>.json`，键是 `nav.today` 这种点号键，和这里的
//! 中文键不冲突，但文件同名，合并会互相盖掉。
use crate::settings::Lang;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::OnceLock;

/// `Lang` 对应的文件名（不含扩展名）；中文是键本身，英文在调用处。
fn code(lang: Lang) -> Option<&'static str> {
    match lang {
        Lang::Ja => Some("ja"),
        Lang::Ko => Some("ko"),
        Lang::Es => Some("es"),
        Lang::Zh | Lang::En => None,
    }
}

/// 编进二进制的那一份：语言包目录全都不可读时兜底。
fn embedded(lang: Lang) -> Option<&'static str> {
    match lang {
        Lang::Ja => Some(include_str!("i18n/ja.json")),
        Lang::Ko => Some(include_str!("i18n/ko.json")),
        Lang::Es => Some(include_str!("i18n/es.json")),
        Lang::Zh | Lang::En => None,
    }
}

/// 可能存放语言包的目录，靠前的优先。
fn catalogue_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(dir) = std::env::var_os("QUIET_MD_I18N_DIR") {
        dirs.push(PathBuf::from(dir));
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(contents) = exe.parent().and_then(|p| p.parent())
    {
        dirs.push(contents.join("Resources/i18n/quiet-md"));
    }
    dirs.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/i18n"));
    dirs
}

/// 一段字符串只留一份 `'static`：表很小（每语言几百条），读一次就够。
fn intern(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn parse(text: &str) -> HashMap<&'static str, &'static str> {
    let Ok(serde_json::Value::Object(map)) = serde_json::from_str::<serde_json::Value>(text) else {
        log::warn!("quiet-md i18n: 语言包不是 JSON 对象，忽略");
        return HashMap::new();
    };
    map.into_iter()
        .filter_map(|(k, v)| v.as_str().map(|v| (intern(k), intern(v.to_string()))))
        .collect()
}

fn load(lang: Lang) -> HashMap<&'static str, &'static str> {
    let Some(code) = code(lang) else { return HashMap::new() };
    let file = format!("{code}.json");
    for dir in catalogue_dirs() {
        let path = dir.join(&file);
        if let Ok(text) = std::fs::read_to_string(&path) {
            let table = parse(&text);
            if !table.is_empty() {
                log::info!("quiet-md i18n: {} 来自 {}", code, path.display());
                return table;
            }
        }
    }
    embedded(lang).map(parse).unwrap_or_default()
}

fn table(lang: Lang) -> &'static HashMap<&'static str, &'static str> {
    static JA: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    static KO: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    static ES: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    match lang {
        Lang::Ja => JA.get_or_init(|| load(lang)),
        Lang::Ko => KO.get_or_init(|| load(lang)),
        Lang::Es => ES.get_or_init(|| load(lang)),
        Lang::Zh | Lang::En => {
            static EMPTY: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
            EMPTY.get_or_init(HashMap::new)
        }
    }
}

fn strings(lang: Lang) -> impl Iterator<Item = (&'static str, &'static str)> {
    table(lang).iter().map(|(k, v)| (*k, *v))
}

/// `lang` 里 `zh` 的译文；没有就 `None`（调用方回落到英文）。
pub fn get(lang: Lang, zh: &str) -> Option<&'static str> {
    table(lang).get(zh).copied()
}

/// `text` was formatted from the Chinese `template`: read its values back
/// out and put them into `lang`'s version of the template. A translation
/// names a placeholder as the template does — `{n}`, or `{}` / `{0}` `{1}` …
/// for the unnamed ones in order; format specs only apply in the template.
pub fn refill(lang: Lang, template: &str, text: &str) -> Option<String> {
    let target = get(lang, template)?;
    fill(target, &read_back(template, text)?)
}

/// `refill` against every template of `lang` (core diagnostics arrive already formatted).
pub fn refill_any(lang: Lang, text: &str) -> Option<String> {
    strings(lang)
        .filter(|(zh, _)| zh.contains('{'))
        .find_map(|(zh, _)| refill(lang, zh, text))
}

#[derive(Debug, PartialEq)]
enum Piece {
    Lit(String),
    Arg(String),
}

/// A `format!` string as literal runs and placeholder keys: the name, or the
/// position of an unnamed one.
fn pieces(template: &str) -> Option<Vec<Piece>> {
    let (mut out, mut lit, mut next) = (Vec::new(), String::new(), 0);
    let mut chars = template.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
                lit.push('{');
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
                lit.push('}');
            }
            '{' => {
                let mut inner = String::new();
                loop {
                    match chars.next()? {
                        '}' => break,
                        c => inner.push(c),
                    }
                }
                let name = inner.split(':').next().unwrap_or("").trim();
                let key = if name.is_empty() {
                    next += 1;
                    (next - 1).to_string()
                } else {
                    name.to_string()
                };
                if !lit.is_empty() {
                    out.push(Piece::Lit(std::mem::take(&mut lit)));
                }
                out.push(Piece::Arg(key));
            }
            c => lit.push(c),
        }
    }
    if !lit.is_empty() {
        out.push(Piece::Lit(lit));
    }
    Some(out)
}

fn read_back(template: &str, text: &str) -> Option<HashMap<String, String>> {
    let pieces = pieces(template)?;
    let (mut values, mut rest, mut i) = (HashMap::new(), text, 0);
    while i < pieces.len() {
        match &pieces[i] {
            Piece::Lit(s) => rest = rest.strip_prefix(s.as_str())?,
            Piece::Arg(key) => {
                let value = match pieces.get(i + 1) {
                    None => std::mem::take(&mut rest),
                    // The last literal is matched from the end, so a value may contain it.
                    Some(Piece::Lit(s)) if i + 2 == pieces.len() => {
                        let v = rest.strip_suffix(s.as_str())?;
                        rest = "";
                        v
                    }
                    Some(Piece::Lit(s)) => {
                        let (v, next) = rest.split_once(s.as_str())?;
                        rest = next;
                        v
                    }
                    Some(Piece::Arg(_)) => return None,
                };
                if values
                    .insert(key.clone(), value.to_string())
                    .is_some_and(|old| old != value)
                {
                    return None;
                }
                i += 1;
            }
        }
        i += 1;
    }
    rest.is_empty().then_some(values)
}

fn fill(target: &str, values: &HashMap<String, String>) -> Option<String> {
    pieces(target)?
        .into_iter()
        .map(|p| match p {
            Piece::Lit(s) => Some(s),
            Piece::Arg(key) => values.get(&key).cloned(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_are_read_back_into_the_translation() {
        let values = read_back("{vy}年 {vm}月", "2026年 11月").unwrap();
        assert_eq!(fill("{vy}년 {vm}월", &values).as_deref(), Some("2026년 11월"));
        let values = read_back("无法清理过期回收站文档 {}：{}", "无法清理过期回收站文档 笔记：甲.xml：Permission denied").unwrap();
        assert_eq!(fill("{1} — {0}", &values).as_deref(), Some("甲.xml：Permission denied — 笔记"), "middle literals split at their first match");
        let values = read_back("已删除「{}」", "已删除「a」b」").unwrap();
        assert_eq!(values["0"], "a」b", "the last literal is matched from the end");
        assert_eq!(read_back("{h:02}:{mi:02}", "09:05").unwrap()["mi"], "05");
        assert!(read_back("{a}{b}", "12").is_none(), "adjacent placeholders are ambiguous");
        assert!(read_back("已选 {n} 项", "Selected: 3").is_none());
        assert!(fill("{missing}", &values).is_none());
        assert_eq!(pieces("{{x}} {}").unwrap(), vec![Piece::Lit("{x} ".into()), Piece::Arg("0".into())]);
    }

    /// A placeholder the Chinese template doesn't have would make the
    /// translation fall back to English every time.
    #[test]
    fn translations_only_use_their_templates_placeholders() {
        for lang in Lang::ALL {
            for (zh, tr) in strings(lang) {
                let keys = |s: &str| -> Vec<String> { pieces(s).unwrap_or_else(|| panic!("bad template {s:?}")).into_iter().filter_map(|p| match p { Piece::Arg(k) => Some(k), Piece::Lit(_) => None }).collect() };
                let have = keys(zh);
                for key in keys(tr) {
                    assert!(have.contains(&key), "{lang:?} {tr:?} uses {{{key}}}, which {zh:?} lacks");
                }
            }
        }
    }

    /// 每个语言包都得能读出来（磁盘文件或编进二进制的那份）。
    #[test]
    fn language_packs_load() {
        for lang in [Lang::Ja, Lang::Ko, Lang::Es] {
            assert!(!table(lang).is_empty(), "{lang:?} 语言包为空");
            assert!(get(lang, "设置…").is_some(), "{lang:?} 缺少「设置…」");
        }
    }
}
