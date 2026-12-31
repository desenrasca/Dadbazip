//! Local settings shared with RC4. No registry calls or plaintext secrets on disk.
use super::*;
use dadba_gui::Language;
use base64::{engine::general_purpose::STANDARD, Engine};
use std::{
    io::Write,
    ptr::{null, null_mut},
    sync::{Mutex, OnceLock},
};
use windows_sys::Win32::{Foundation::*, Storage::FileSystem::ReplaceFileW};
use zeroize::{Zeroize, Zeroizing};
pub type Secret = Zeroizing<Vec<u16>>;
fn crypt(bytes: &mut [u8], protect: bool) -> Option<Zeroizing<Vec<u8>>> {
    if bytes.is_empty() || bytes.len() > 65536 {
        return None;
    }
    unsafe {
        let src = CRYPT_INTEGER_BLOB {
            cbData: bytes.len() as _,
            pbData: bytes.as_mut_ptr(),
        };
        let mut out = CRYPT_INTEGER_BLOB::default();
        let ok = if protect {
            CryptProtectData(
                &src,
                null(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        } else {
            CryptUnprotectData(
                &src,
                null_mut(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        };
        if ok == 0 || out.pbData.is_null() {
            return None;
        }
        let slice = std::slice::from_raw_parts_mut(out.pbData, out.cbData as usize);
        let val = Zeroizing::new(slice.to_vec());
        slice.zeroize();
        LocalFree(out.pbData.cast());
        Some(val)
    }
}
fn seal(value: &[u16]) -> Option<String> {
    let mut bytes = Zeroizing::new(Vec::with_capacity(value.len() * 2));
    for v in value {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    Some(STANDARD.encode(&*crypt(&mut bytes, true)?))
}
pub fn unseal(value: &str) -> Option<Secret> {
    let mut raw = STANDARD.decode(value.split('|').next()?).ok()?;
    let bytes = crypt(&mut raw, false)?;
    if bytes.len() % 2 != 0 || bytes.is_empty() || bytes.len() > 4096 {
        return None;
    }
    let mut data = Zeroizing::new(Vec::with_capacity(bytes.len() / 2 + 1));
    for pair in bytes.chunks_exact(2) {
        let v = u16::from_le_bytes([pair[0], pair[1]]);
        if v == 0 {
            return None;
        }
        data.push(v)
    }
    if char::decode_utf16(data.iter().copied()).any(|c| c.is_err()) {
        return None;
    }
    data.push(0);
    Some(data)
}
pub fn label(entry: &str, i: usize) -> String {
    entry
        .split_once('|')
        .and_then(|(_, name)| unseal(name))
        .and_then(|v| String::from_utf16(&v[..v.len() - 1]).ok())
        .unwrap_or_else(|| format!("{} {}", dadba_gui::tr("保存パスワード", "Password"), i + 1))
}
pub fn digest128(s: &str) -> Option<String> {
    Some(hash(s.as_bytes())?[..32].into())
}
pub fn id(path: &str) -> Option<String> {
    digest128(&format!("Dadbazip/1\n{path}"))
}
#[derive(Clone, PartialEq, Eq)]
pub struct Settings {
    pub language: Language,
    pub open: bool,
    pub bin: bool,
    pub consent: bool,
    well_formed: bool,
    pub paths: Vec<String>,
    pub keys: Vec<String>,
    raw: Option<String>,
}
pub fn split(s: &str) -> (&str, &str) {
    s.split_once('|').unwrap_or((s, ""))
}
impl Settings {
    pub fn epoch(&self) -> Option<String> {
        digest128(&format!(
            "Dadbazip/menu/1\n{}\n{}\n{}\n",
            self.bin as u8,
            self.open as u8,
            self.paths.join("\n")
        ))
    }
    pub fn valid(&self) -> bool {
        if !self.well_formed || self.bin && !self.consent {
            return false;
        }
        if let Some(epoch) = MENU.get() {
            if self.epoch().as_ref() != Some(epoch) {
                return false;
            }
        }
        true
    }
    fn parse(raw: Option<String>) -> Self {
        let mut s = Settings {
            language: Language::System,
            open: true,
            bin: false,
            consent: false,
            well_formed: raw.as_deref().is_none_or(|s| {
                let s = s.strip_prefix('\u{feff}').unwrap_or(s);
                !s.contains('\u{feff}')
                    && !s
                        .replace("\r\n", "\n")
                        .chars()
                        .any(|c| c.is_control() && c != '\n')
            }),
            paths: vec![],
            keys: vec![],
            raw: None,
        };
        let mut approvals = 0;
        for line in raw
            .as_deref()
            .unwrap_or("")
            .trim_start_matches('\u{feff}')
            .lines()
        {
            if line
                .trim_start()
                .get(..7)
                .is_some_and(|v| v.eq_ignore_ascii_case("Recycle"))
            {
                s.well_formed &= matches!(line, "Recycle=0" | "Recycle=1");
                approvals += 1
            }
            match line {
                "Language=en" => s.language = Language::English,
                "Language=ja" => s.language = Language::Japanese,
                _ => {}
            }
            if line == "Open=0" {
                s.open = false
            }
            if line == "Recycle=1" {
                s.bin = true
            }
            if let Some(p) = line.strip_prefix("Path=") {
                s.paths.push(p.to_owned())
            }
            if let Some(k) = line.strip_prefix("Key=") {
                s.keys.push(k.to_owned())
            }
        }
        s.well_formed &= approvals <= 1;
        s.consent = s.well_formed && s.bin && approvals == 1;
        s.raw = raw;
        s
    }
    fn text(&self) -> String {
        let mut s = format!("Open={}\r\nRecycle={}\r\n", self.open as u8, self.bin as u8);
        match self.language {
            Language::Japanese => s.push_str("Language=ja\r\n"),
            Language::English => s.push_str("Language=en\r\n"),
            Language::System => {}
        }
        for p in &self.paths {
            s.push_str(&format!("Path={p}\r\n"))
        }
        for k in &self.keys {
            s.push_str(&format!("Key={k}\r\n"))
        }
        s
    }
    pub fn gui(&self) -> dadba_gui::Config {
        dadba_gui::Config {
            language: self.language,
            open: self.open,
            recycle: self.bin,
            folders: self
                .paths
                .iter()
                .map(|s| {
                    let (p, n) = split(s);
                    (n.into(), p.into())
                })
                .collect(),
            keys: self
                .keys
                .iter()
                .enumerate()
                .map(|(i, k)| label(k, i))
                .collect(),
        }
    }
}
pub static MENU: OnceLock<String> = OnceLock::new();
static BASE: Mutex<Option<Settings>> = Mutex::new(None);
struct Guard(HANDLE);
impl Drop for Guard {
    fn drop(&mut self) {
        unsafe {
            ReleaseMutex(self.0);
            CloseHandle(self.0);
        }
    }
}
fn guard() -> Option<Guard> {
    unsafe {
        let h = CreateMutexW(
            null(),
            0,
            wide(Path::new(r"Global\HirakuTrial26.Config.033")).as_ptr(),
        );
        if h.is_null() {
            return None;
        }
        if !matches!(WaitForSingleObject(h, 5000), WAIT_OBJECT_0 | WAIT_ABANDONED) {
            CloseHandle(h);
            return None;
        }
        Some(Guard(h))
    }
}
fn path() -> Option<PathBuf> {
    Some(
        std::env::current_exe()
            .ok()?
            .with_file_name("Hiraku.settings"),
    )
}
fn read() -> Option<Settings> {
    let file = path()?;
    let mut f = match OpenOptions::new()
        .read(true)
        .share_mode(1)
        .custom_flags(0x00200000)
        .open(&file)
    {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Some(Settings::parse(None)),
        _ => return None,
    };
    if f.metadata().ok()?.len() > 4 * 1024 * 1024 || !local(&file) {
        return None;
    }
    let mut s = String::new();
    f.read_to_string(&mut s).ok()?;
    Some(Settings::parse(Some(s)))
}
pub fn load() -> Option<Settings> {
    let _g = guard()?;
    let s = read()?;
    *BASE.lock().ok()? = Some(s.clone());
    Some(s)
}
pub fn refresh() -> Option<dadba_gui::Config> {
    let _g = guard()?;
    let s = read().filter(Settings::valid)?;
    let cfg = s.gui();
    *BASE.lock().ok()? = Some(s);
    Some(cfg)
}
pub fn snapshot() -> Option<Settings> {
    BASE.lock().ok()?.clone()
}
pub fn current() -> Option<Settings> {
    let _g = guard()?;
    read()
}
pub fn unchanged(s: &Settings) -> bool {
    let Ok(b) = BASE.lock() else { return false };
    b.as_ref()
        .is_some_and(|d| d.paths == s.paths && d.bin == s.bin && d.open == s.open && s.valid())
}
pub fn under_lock<T>(f: impl FnOnce(&Settings) -> T) -> Option<T> {
    let _g = guard()?;
    let s = read()?;
    Some(f(&s))
}
// Compare the exact on-disk snapshot under the shared lock. Never merge stale state.
fn change(f: impl FnOnce(&mut Settings) -> Option<()>) -> Option<()> {
    let _g = guard()?;
    let mut b = BASE.lock().ok()?;
    let mut s = read()?;
    if Some(&s) != b.as_ref() || !s.valid() {
        return None;
    }
    let old = s.raw.clone();
    if old
        .as_deref()
        .unwrap_or("")
        .trim_start_matches('\u{feff}')
        .lines()
        .any(|x| {
            !x.is_empty()
                && !matches!(x, "Language=en" | "Language=ja" | "Open=0" | "Open=1" | "Recycle=0" | "Recycle=1")
                && !x.starts_with("Path=")
                && !x.starts_with("Key=")
        })
    {
        return None;
    }
    f(&mut s)?;
    let text = s.text();
    if text.len() > 4 * 1024 * 1024 {
        return None;
    }
    let cfg = path()?;
    let tmp = cfg.with_extension(format!(
        "settings.{}.{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?
            .as_nanos()
    ));
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .share_mode(0)
        .open(&tmp)
        .ok()?;
    let ready = file
        .write_all(text.as_bytes())
        .and_then(|_| file.sync_all())
        .is_ok();
    drop(file);
    let ok = ready
        && read().is_some_and(|x| x.raw == old)
        && if old.is_some() {
            unsafe {
                ReplaceFileW(
                    wide(&cfg).as_ptr(),
                    wide(&tmp).as_ptr(),
                    null(),
                    0,
                    null(),
                    null(),
                ) != 0
            }
        } else {
            unsafe {
                windows_sys::Win32::Storage::FileSystem::MoveFileW(
                    wide(&tmp).as_ptr(),
                    wide(&cfg).as_ptr(),
                ) != 0
            }
        };
    if !ok {
        // The name may have been replaced. Never delete an unverified temporary path.
        return None;
    }
    *b = Some(Settings::parse(Some(text)));
    Some(())
}
fn writable_folder(p: &Path) -> bool {
    use std::os::windows::fs::MetadataExt;
    local(p)
        && OpenOptions::new()
            .access_mode(5)
            .share_mode(7)
            .custom_flags(0x02200000)
            .open(p)
            .and_then(|f| f.metadata())
            .is_ok_and(|m| m.is_dir() && m.file_attributes() & 0x400 == 0)
}
pub fn save(cfg: &dadba_gui::Config) -> bool {
    change(|s| {
        let mut entries = Vec::new();
        for (n, p) in &cfg.folders {
            let dir = p.to_str()?;
            let name = n.trim();
            if dir.contains(['|', '\r', '\n'])
                || name.chars().any(|c| c.is_control() || c == '|')
                || name.encode_utf16().count() > 128
            {
                return None;
            }
            let line = if name.is_empty() {
                dir.into()
            } else {
                format!("{dir}|{name}")
            };
            if !s.paths.contains(&line) && !writable_folder(p) {
                return None;
            }
            if entries.iter().any(|e: &String| same_path(split(e).0, dir)) {
                return None;
            }
            entries.push(line);
        }
        s.paths = entries;
        s.language = cfg.language;
        s.open = cfg.open;
        s.bin = cfg.recycle;
        Some(())
    })
    .is_some()
}
pub fn forget(i: usize) -> bool {
    change(|s| {
        s.keys.get(i)?;
        s.keys.remove(i);
        Some(())
    })
    .is_some()
}
pub fn remember(pw: &[u16], name: &str) -> bool {
    change(|s| {
        if s.keys.len() >= 32 || pw.is_empty() || pw.len() > 512 || name.encode_utf16().count() > 64
        {
            return None;
        }
        let mut line = seal(pw)?;
        if !name.trim().is_empty() {
            line.push('|');
            line.push_str(&seal(&Zeroizing::new(
                name.trim().encode_utf16().collect::<Vec<_>>(),
            ))?)
        }
        s.keys.push(line);
        Some(())
    })
    .is_some()
}

#[test]
fn language_roundtrip_preserves_protected_entries_and_consent() {
    let old = "Open=0\r\nRecycle=0\r\nPath=C:\\demo|Work\r\nKey=opaque|label\r\n";
    let mut cfg = Settings::parse(Some(old.into()));
    assert_eq!(cfg.language, Language::System);
    let epoch = cfg.epoch();
    for lang in [Language::English, Language::Japanese, Language::System] {
        cfg.language = lang;
        let parsed = Settings::parse(Some(cfg.text()));
        assert_eq!(parsed.language, lang);
        assert_eq!(parsed.epoch(), epoch);
        assert_eq!(parsed.keys, ["opaque|label"]);
        assert!(!parsed.bin && !parsed.consent && !parsed.open);
    }
    assert_eq!(cfg.text(), old);
}
