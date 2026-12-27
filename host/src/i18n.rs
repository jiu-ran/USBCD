//! Mehrsprachigkeit: Deutsch, Chinesisch (vereinfacht) oder Englisch – passend zu Windows.

mod zh;

use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    De,
    En,
    Zh,
}

static LANG: OnceLock<Lang> = OnceLock::new();

pub fn current() -> Lang {
    *LANG.get_or_init(detect_lang)
}

#[cfg_attr(not(windows), allow(dead_code))]
pub fn is_chinese() -> bool {
    current() == Lang::Zh
}

#[cfg(windows)]
fn detect_lang() -> Lang {
    // primäre Sprach-ID: 0x07 = Deutsch (de-DE, de-AT, de-CH …), 0x04 = Chinesisch (zh-CN …)
    let lang = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
    match lang & 0x3ff {
        0x07 => Lang::De,
        0x04 => Lang::Zh,
        _ => Lang::En,
    }
}

#[cfg(not(windows))]
fn detect_lang() -> Lang {
    let l = std::env::var("LANG").unwrap_or_default().to_lowercase();
    if l.starts_with("de") {
        Lang::De
    } else if l.starts_with("zh") {
        Lang::Zh
    } else {
        Lang::En
    }
}

/// Text in der Sprache von Windows (Deutsch, Englisch, oder Chinesisch per Nachschlagetabelle).
pub fn tr<'a>(de: &'a str, en: &'a str) -> &'a str {
    match current() {
        Lang::De => de,
        Lang::Zh => zh::translate(en).unwrap_or(en),
        Lang::En => en,
    }
}
