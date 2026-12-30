use hiraku_core as core;
use std::{
    ffi::c_void,
    fs::{self, File, OpenOptions},
    io::{self, Read},
    os::windows::{ffi::OsStrExt, fs::OpenOptionsExt, io::AsRawHandle},
    path::{Path, PathBuf},
    ptr::{null, null_mut},
    sync::atomic::{AtomicBool, Ordering},
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, LocalFree},
    Security::{Authorization::ConvertSidToStringSidW, Cryptography::*, *},
    Storage::FileSystem::*,
    System::{Com::*, Threading::*},
};
use zeroize::Zeroizing;
pub mod settings;
pub type Stamp = [u32; 13];
pub type Ask = fn(bool) -> dadba_gui::Answer;
pub fn wide(p: &Path) -> Vec<u16> {
    p.as_os_str().encode_wide().chain(Some(0)).collect()
}
fn path(buf: &[u16]) -> Option<PathBuf> {
    let len = buf.iter().position(|x| *x == 0)?;
    if len == 0 {
        return None;
    }
    Some(String::from_utf16(&buf[..len]).ok()?.into())
}
pub fn local(p: &Path) -> bool {
    let w = wide(p);
    w.len() <= 260
        && p.to_str().is_some()
        && unsafe { core::safe_path(w.as_ptr(), w.len() as u32 - 1) == 1 }
}
pub fn same_path(a: &str, b: &str) -> bool {
    dadba_gui::ordinal(a.trim_end_matches('\\'), b.trim_end_matches('\\'))
}
pub fn hash(data: &[u8]) -> Option<String> {
    let mut bytes = [0u8; 32];
    let rc = unsafe {
        BCryptHash(
            BCRYPT_SHA256_ALG_HANDLE,
            null(),
            0,
            data.as_ptr(),
            data.len().try_into().ok()?,
            bytes.as_mut_ptr(),
            32,
        )
    };
    if rc < 0 {
        return None;
    }
    Some(bytes.iter().map(|v| format!("{v:02x}")).collect())
}
pub fn harden() -> bool {
    unsafe {
        use windows_sys::Win32::System::{
            Diagnostics::Debug::SetErrorMode, LibraryLoader::SetDefaultDllDirectories,
        };
        SetErrorMode(0x8003);
        SetDefaultDllDirectories(0xA00) != 0
    }
}
pub fn decoder() -> Option<File> {
    let p = std::env::current_exe().ok()?.with_file_name("7z.dll");
    if !local(&p) {
        return None;
    }
    let mut f = OpenOptions::new().read(true).share_mode(1).open(p).ok()?;
    if f.metadata().ok()?.len() != 1903104 {
        return None;
    }
    let mut data = vec![];
    f.read_to_end(&mut data).ok()?;
    (hash(&data)? == "aa5c209fe2eb088dc13532fa81b0c8e5d3837343a67688c9e5ff00b640e130d2")
        .then_some(f)
}
fn identity(f: &File) -> Option<Stamp> {
    let mut s = [0u32; 13];
    if unsafe { GetFileInformationByHandle(f.as_raw_handle(), s.as_mut_ptr().cast()) } == 0
        || s[0] & 0x410 != 0
        || s[11] | s[12] == 0
    {
        return None;
    }
    Some(s)
}
pub fn stamp(p: &Path) -> Option<Stamp> {
    let ext = p.extension()?.to_str()?.to_ascii_lowercase();
    if !matches!(&*ext, "zip" | "7z" | "rar") || !local(p) {
        return None;
    }
    initial(p)
}
pub fn initial(p: &Path) -> Option<Stamp> {
    identity(
        &OpenOptions::new()
            .access_mode(0x80)
            .share_mode(7)
            .custom_flags(0x00200000)
            .open(p)
            .ok()?,
    )
}
fn unchanged(x: Stamp, y: Stamp) -> bool {
    (1..13).all(|i| i == 3 || i == 4 || x[i] == y[i])
}
pub fn progress() -> (u64, u64) {
    let mut n = 0;
    (core::extraction_bytes(&mut n), n)
}
fn sid() -> Option<String> {
    unsafe {
        let mut h = null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut h) == 0 {
            return None;
        }
        let mut info = [0usize; 128];
        let mut n = 0;
        let ok = GetTokenInformation(
            h,
            TokenUser,
            info.as_mut_ptr().cast(),
            std::mem::size_of_val(&info) as u32,
            &mut n,
        );
        CloseHandle(h);
        if ok == 0 {
            return None;
        }
        let mut sid = null_mut();
        if ConvertSidToStringSidW((*(info.as_ptr() as *const TOKEN_USER)).User.Sid, &mut sid) == 0 {
            return None;
        }
        let mut len = 0;
        while *sid.add(len) != 0 {
            len += 1
        }
        let val = String::from_utf16(std::slice::from_raw_parts(sid, len)).ok();
        LocalFree(sid.cast());
        val
    }
}
fn bin_receipt(lease: &File, src: &Path, stamp: Stamp) -> Option<()> {
    let mut buf = [0u16; 1024];
    let n = unsafe { GetFinalPathNameByHandleW(lease.as_raw_handle(), buf.as_mut_ptr(), 1024, 0) };
    if n == 0 || n >= 1024 {
        return None;
    }
    let s = String::from_utf16(&buf[..n as usize]).ok()?;
    let moved = Path::new(s.strip_prefix(r"\\?\")?);
    let bin = src.ancestors().last()?.join("$Recycle.Bin").join(sid()?);
    let name = moved.file_name()?.to_str()?;
    if !same_path(moved.parent()?.to_str()?, bin.to_str()?)
        || !name.to_ascii_uppercase().starts_with("$R")
    {
        return None;
    }
    let info = bin.join(format!("$I{}", &name[2..]));
    if !local(moved) || !local(&info) || !info.is_file() || !recyclable(moved, &stamp) {
        return None;
    }
    Some(())
}
fn recyclable(p: &Path, s: &Stamp) -> bool {
    let w = wide(p);
    unsafe { core::can_recycle(w.as_ptr(), w.len() as u32 - 1, s.as_ptr()) == 1 }
}
// Callbacks from 7-Zip can be on a helper thread. A shared lock prevents a
// second job starting before every callback from the current call has returned.
static JOB: std::sync::Mutex<()> = std::sync::Mutex::new(());
static STOP: std::sync::atomic::AtomicPtr<AtomicBool> =
    std::sync::atomic::AtomicPtr::new(null_mut());
extern "system" fn stopped() -> i32 {
    let p = STOP.load(Ordering::Acquire);
    (p.is_null() || unsafe { (*p).load(Ordering::Acquire) }) as i32
}
struct StopGuard;
impl Drop for StopGuard {
    fn drop(&mut self) {
        STOP.store(null_mut(), Ordering::Release)
    }
}
struct Pins(*mut c_void);
impl Drop for Pins {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { core::release(self.0) }
        }
    }
}
#[derive(Default)]
pub struct Outcome {
    pub code: i32,
    pub out: Option<PathBuf>,
    pub stage: Option<PathBuf>,
    pub recycled: bool,
    pub warning: Option<&'static str>,
}
pub struct Request<'a> {
    pub file: &'a Path,
    pub dst: &'a Path,
    pub expected: Option<Stamp>,
    pub recycle: bool,
    pub saved: bool,
    pub cancel: &'a AtomicBool,
    pub ask: Option<Ask>,
}
impl Request<'_> {
    pub fn run(&self) -> Outcome {
        let mut result = Outcome::default();
        result.code = match self.work(&mut result) {
            Ok(n) | Err(n) => n,
        };
        result
    }
    fn work(&self, result: &mut Outcome) -> Result<i32, i32> {
        let _job = JOB.try_lock().map_err(|_| 4)?;
        STOP.store(
            std::ptr::from_ref(self.cancel).cast_mut(),
            Ordering::Release,
        );
        let _stop = StopGuard;
        let current = settings::current().filter(settings::unchanged).ok_or(8)?;
        let src = self.file;
        let err = if self.expected.is_some() { 9 } else { 5 };
        if !local(src) {
            return Err(err);
        }
        if !local(self.dst) {
            return Err(3);
        }
        let pin = OpenOptions::new()
            .read(true)
            .share_mode(1)
            .custom_flags(0x00200000)
            .open(src)
            .map_err(|_| err)?;
        let info = identity(&pin).ok_or(err)?;
        if self.expected.is_some_and(|e| !unchanged(e, info)) {
            return Err(9);
        }
        let consent = self.recycle && current.consent;
        let lease = if consent {
            OpenOptions::new()
                .read(true)
                .share_mode(5)
                .open(src)
                .ok()
                .filter(|l| identity(l) == Some(info))
        } else {
            None
        };
        let a = wide(src);
        let b = wide(self.dst);
        let mut left = 8u64 << 30;
        let mut retry = false;
        let mut keys = current.keys.iter().take(if self.saved { 32 } else { 0 });
        let mut secret: Option<settings::Secret> = None;
        let mut remembered: Option<Zeroizing<String>> = None;
        let mut pins = Pins(null_mut());
        let mut saved_key = None;
        loop {
            if stopped() != 0 {
                return Err(6);
            }
            let now = settings::current().filter(settings::unchanged).ok_or(8)?;
            if saved_key
                .take()
                .is_some_and(|v: &String| !now.keys.contains(v))
            {
                secret = None;
                continue;
            }
            let mut published = [0; 260];
            let mut stage = [0; 260];
            let mut used = 0;
            let code = unsafe {
                core::hiraku40(
                    a.as_ptr(),
                    a.len() as u32 - 1,
                    b.as_ptr(),
                    b.len() as u32 - 1,
                    secret.as_ref().map_or(null(), |s| s.as_ptr()),
                    stopped,
                    left,
                    published.as_mut_ptr(),
                    stage.as_mut_ptr(),
                    &mut used,
                    lease.is_some() as i32,
                    &mut pins.0,
                )
            };
            result.out = path(&published);
            result.stage = path(&stage);
            if code == 0 {
                if let (Some(pw), Some(name)) = (&secret, &remembered) {
                    if stopped() == 0 && !settings::remember(&pw[..pw.len() - 1], name) {
                        result.warning = Some("password_save_failed")
                    }
                }
                break;
            }
            if code != 2 {
                return Ok(code);
            }
            left = left.checked_sub(used).ok_or(3)?;
            secret = None;
            remembered = None;
            for key in keys.by_ref() {
                if !now.keys.contains(key) {
                    continue;
                }
                if let Some(k) = settings::unseal(key) {
                    secret = Some(k);
                    saved_key = Some(key);
                    break;
                }
            }
            if secret.is_none() {
                let Some(ask) = self.ask else { return Ok(2) };
                let (password, save, name) = ask(retry).ok_or(6)?;
                if !(2..=513).contains(&password.len())
                    || password.last() != Some(&0)
                    || password[..password.len() - 1].contains(&0)
                {
                    return Err(6);
                }
                secret = Some(password);
                if save {
                    remembered = Some(name)
                }
                retry = true;
            }
        }
        drop(secret);
        if result.warning.is_some() {
            return Ok(0);
        }
        if self.recycle || settings::MENU.get().is_some() {
            let checked = settings::under_lock(|s| {
                if !settings::unchanged(s) {
                    return Some("verification_failed");
                }
                if !self.recycle {
                    return None;
                }
                if !s.consent || !consent || stopped() != 0 {
                    return Some("recycle_skipped");
                }
                let Some(lease) = lease.as_ref() else {
                    return Some("verification_failed");
                };
                if pins.0.is_null()
                    || !result.out.as_deref().is_some_and(local)
                    || !recyclable(src, &info)
                {
                    return Some("verification_failed");
                }
                let quiet = self.ask.is_none();
                let accepted = unsafe {
                    if CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32) < 0 {
                        return Some("recycle_failed_retained");
                    }
                    let op = if quiet {
                        core::recycle_quiet
                    } else {
                        core::recycle
                    };
                    drop(pin);
                    let rc = if stopped() != 0 || !recyclable(src, &info) {
                        0
                    } else {
                        op(a.as_ptr(), a.len() as u32 - 1, info.as_ptr())
                    };
                    CoUninitialize();
                    rc == 1
                };
                if accepted
                    && matches!(fs::symlink_metadata(src),Err(e) if e.kind()==io::ErrorKind::NotFound)
                    && bin_receipt(lease, src, info).is_some()
                {
                    result.recycled = true;
                    None
                } else if recyclable(src, &info) {
                    Some("recycle_failed_retained")
                } else {
                    Some("recycle_unconfirmed")
                }
            });
            result.warning = checked.unwrap_or(Some("verification_failed"));
        }
        Ok(0)
    }
}
