//! A single UI thread dispatches Win32 messages. Only the extraction worker
//! invokes the engine; passwords are requested synchronously by channel.
use std::{
    cell::RefCell,
    ffi::OsString,
    os::windows::ffi::OsStringExt,
    path::{Path, PathBuf},
    ptr::{null, null_mut},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{Dwm::*, Gdi::*},
    System::{Com::CoTaskMemFree, LibraryLoader::GetModuleHandleW, Ole::*},
    UI::{
        Controls::{Dialogs::*, *},
        HiDpi::*,
        Input::KeyboardAndMouse::*,
        Shell::*,
        WindowsAndMessaging::*,
    },
};
use zeroize::Zeroizing;
#[link(name = "kernel32")]
extern "system" {
    fn CompareStringOrdinal(a: *const u16, n: i32, b: *const u16, m: i32, ignore: i32) -> i32;
}
pub fn ordinal(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    let (a, b) = (
        a.encode_utf16().collect::<Vec<_>>(),
        b.encode_utf16().collect::<Vec<_>>(),
    );
    unsafe { CompareStringOrdinal(a.as_ptr(), a.len() as i32, b.as_ptr(), b.len() as i32, 1) == 2 }
}
pub type OpenInput = (PathBuf, Stamp);
pub enum Mode {
    Normal,
    Pending(Vec<OpenInput>),
    Quick(Vec<OpenInput>, Option<PathBuf>),
}
#[derive(Clone)]
pub struct Config {
    pub language: Language,
    pub folders: Vec<(String, PathBuf)>,
    pub open: bool,
    pub recycle: bool,
    pub keys: Vec<String>,
}
pub type Answer = Option<(Zeroizing<Vec<u16>>, bool, Zeroizing<String>)>;
pub type Stamp = [u32; 13];
pub struct Outcome {
    pub code: i32,
    pub output: Option<PathBuf>,
    pub message: String,
}
pub struct Hooks {
    pub stamp: fn(&Path) -> Option<Stamp>,
    pub extract:
        fn(&Path, Option<&Path>, Option<Stamp>, bool, &AtomicBool, fn(bool) -> Answer) -> Outcome,
    pub progress: fn() -> (u64, u64),
    pub save: fn(&Config) -> bool,
    pub forget: fn(usize) -> bool,
    pub reveal: fn(&[PathBuf]),
    pub refresh: fn() -> Option<Config>,
    pub is_current: fn() -> bool,
    pub reload: fn() -> Option<Config>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language { System, Japanese, English }

#[link(name = "kernel32")]
extern "system" { fn GetUserDefaultUILanguage() -> u16; }

impl Language {
    fn resolve(self, lang: u16) -> bool {
        match self {
            Self::System => lang & 0x3ff != 0x11,
            Self::Japanese => false,
            Self::English => true,
        }
    }
}

static ENGLISH: std::sync::OnceLock<AtomicBool> = std::sync::OnceLock::new();
fn active_language() -> &'static AtomicBool {
    ENGLISH.get_or_init(|| AtomicBool::new(Language::System.resolve(unsafe { GetUserDefaultUILanguage() })))
}
pub fn set_language(lang: Language) {
    active_language().store(lang.resolve(unsafe { GetUserDefaultUILanguage() }), Ordering::Relaxed);
}
pub fn english() -> bool { active_language().load(Ordering::Relaxed) }
pub fn tr(ja: &'static str, en: &'static str) -> &'static str {
    if english() { en } else { ja }
}

#[test]
fn language_follows_windows_or_override() {
    assert!(!Language::System.resolve(0x0411));
    assert!(Language::System.resolve(0x0409));
    assert!(Language::System.resolve(0x040c));
    assert!(!Language::Japanese.resolve(0x0409));
    assert!(Language::English.resolve(0x0411));
}
macro_rules! localized {
    ($ja:literal, $en:literal, $($args:tt)*) => {
        if english() { format!($en, $($args)*) } else { format!($ja, $($args)*) }
    };
}
mod ui;
use ui::*;
pub fn alert(s: &str) {
    unsafe { warn(null_mut(), s) }
}
pub fn pick(folders: &[(String, PathBuf)]) -> Option<usize> {
    unsafe { choose_target(folders) }
}
pub fn run(mode: Mode, cfg: Config, hooks: Hooks) -> i32 {
    unsafe { main_loop(mode, cfg, hooks) }
}
