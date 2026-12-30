use std::{
    collections::HashMap,
    ffi::c_void,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    os::windows::{
        ffi::OsStrExt,
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
    },
    path::{Path, PathBuf},
};
mod guard;
// One extraction at a time in the GUI process. Telemetry never controls commit.
use std::sync::atomic::{AtomicU64,Ordering::Relaxed};
static SIZE: AtomicU64=AtomicU64::new(0);
static DONE: AtomicU64=AtomicU64::new(0);
#[no_mangle]
pub extern "system" fn extraction_bytes(total: &mut u64)->u64 {
    *total=SIZE.load(Relaxed);
    DONE.load(Relaxed)
}
type Check = extern "system" fn() -> i32;
#[allow(improper_ctypes)]
extern "C" {
    fn decode(
        dll: *const u16,
        file: *mut c_void,
        format: u8,
        state: *mut State,
        pw: *const u16,
        len: u64,
    ) -> i32;
    fn GetFileInformationByHandle(h: *mut c_void, info: *mut u32) -> i32;
    fn SetFileInformationByHandle(h: *mut c_void, class: u32, data: *const u32, len: u32) -> i32;
    fn MoveFileW(src: *const u16, dst: *const u16) -> i32;
    fn GetDiskFreeSpaceExW(p: *const u16, n: *mut u64, a: *mut u64, b: *mut u64) -> i32;
    fn GetDriveTypeW(p: *const u16) -> u32;
}
fn wide(p: &Path) -> Vec<u16> {
    p.as_os_str().encode_wide().chain(Some(0)).collect()
}
fn string(p: *const u16, n: usize) -> Option<String> {
    if n > 32000 || p.is_null() {
        return None;
    }
    String::from_utf16(unsafe { std::slice::from_raw_parts(p, n) }).ok()
}
fn legal(s: &str) -> bool {
    let head = s.split('.').next().unwrap_or("").trim_end().to_uppercase();
    !s.is_empty()
        && !s.ends_with([' ', '.'])
        && !s
            .chars()
            .any(|c| c.is_control() || "<>:\"/\\|?*".contains(c))
        && !matches!(
            &*head,
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$" | "CLOCK$"
        )
        && !((head.starts_with("COM") || head.starts_with("LPT"))
            && head.chars().count() == 4
            && head.ends_with(|c: char| "0123456789¹²³".contains(c)))
}
fn plain(p: &Path) -> bool {
    p.ancestors().collect::<Vec<_>>().into_iter().rev()
        .all(|a| fs::symlink_metadata(a).is_ok_and(|m| m.file_attributes() & 0x400 == 0))
}
fn occupied(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}
fn local(p: &Path) -> bool {
    let w = wide(p);
    p.is_absolute()
        && w.len() > 3
        && w[1] == 58
        && w[2] == 92
        && unsafe { GetDriveTypeW([w[0], 58, 92, 0].as_ptr()) == 3 }
        && p.components().all(|c| match c {
            std::path::Component::Normal(s) => legal(&s.to_string_lossy()),
            std::path::Component::ParentDir => false,
            _ => true,
        })
        && plain(p)
}
struct Item {
    path: PathBuf,
    dir: bool,
    size: u64,
    done: bool,
}
// Bind cleanup to the created object. A changed or inaccessible entry is
// reported, never recursively deleted by name.
#[derive(PartialEq, Eq, Copy, Clone)]
struct Identity {
    volume: u32,
    index: [u32; 2],
    created: [u32; 2],
    dir: bool,
}
fn identity(f: &File, dir: bool) -> io::Result<Identity> {
    let mut a = [0u32; 13];
    if unsafe { GetFileInformationByHandle(f.as_raw_handle(), a.as_mut_ptr()) } == 0
        || a[0] & 0x400 != 0
        || (a[0] & 16 != 0) != dir
        || (a[11] | a[12]) == 0
        || (!dir && a[10] != 1)
    {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(Identity {
        volume: a[7],
        index: [a[11], a[12]],
        created: [a[1], a[2]],
        dir,
    })
}
fn inspect(p: &Path, delete: bool) -> io::Result<File> {
    if !plain(p) {
        return Err(io::ErrorKind::InvalidData.into());
    }
    OpenOptions::new()
        .access_mode(if delete { 0x10080 } else { 0x80 })
        .share_mode(7)
        .custom_flags(0x02200000)
        .open(p)
}
fn matches_id(p: &Path, id: Identity) -> bool {
    inspect(p, false)
        .and_then(|f| identity(&f, id.dir))
        .is_ok_and(|now| now == id)
}
fn stamp(meta: &fs::Metadata) -> (u64,u64) {
    (meta.len(), meta.last_write_time())
}
fn remove_owned(p: &Path, id: Identity, closed: Option<&(u64,u64)>) -> bool {
    let Ok(f) = inspect(p, true) else {
        return false;
    };
    if !identity(&f, id.dir).is_ok_and(|now| now == id) {
        return false;
    }
    if closed.is_some_and(|expected| !f.metadata().is_ok_and(|m| stamp(&m) == *expected)) {
        return false;
    }
    let flag = 1u32;
    if unsafe { SetFileInformationByHandle(f.as_raw_handle(), 4, &flag, 4) } == 0 {
        return false;
    }
    drop(f);
    matches!(fs::symlink_metadata(p),Err(e) if e.kind()==io::ErrorKind::NotFound)
}
// Create + lease in one operation. CreateDirectoryW followed by CreateFileW
// would let another process substitute its own directory before we learn the
// new identity. Use a single, validated component relative to the pinned
// parent. Do not fall back to path-based creation on failure.
mod lease {
    use super::*;
    use std::{mem::size_of, os::windows::io::FromRawHandle, ptr::null_mut};
    type Handle = *mut c_void;
    #[repr(C)]
    struct UnicodeString { len: u16, capacity: u16, text: *mut u16 }
    #[repr(C)]
    struct Attributes {
        size: u32, root: Handle, name: *mut UnicodeString, flags: u32,
        security: Handle, qos: Handle,
    }
    #[link(name="ntdll")]
    extern "system" {
        fn NtCreateFile(out: *mut Handle, access: u32, object: *mut Attributes,
            iosb: *mut [usize; 2], allocation: *const i64, attrs: u32, share: u32,
            disposition: u32, options: u32, ea: Handle, ea_bytes: u32) -> i32;
        fn RtlNtStatusToDosError(status: i32) -> u32;
    }
    // Existing ancestors allow writers; only deny rename/deletion. The
    // volume root needs no rename protection. Check each component before
    // proceeding to the next and hold through publication and cleanup.
    pub fn destination(dst: &Path) -> io::Result<Vec<File>> {
        let mut locks = vec![];
        for p in dst.ancestors().collect::<Vec<_>>().into_iter().rev() {
            if p.parent().is_none() && p != dst {
                continue;
            }
            let f = OpenOptions::new().access_mode(0x81)
                .share_mode(if p.parent().is_none() { 7 } else { 3 })
                .custom_flags(0x02200000).open(p)?;
            identity(&f, true)?;
            locks.push(f);
        }
        Ok(locks)
    }
    pub enum Child { NewDir, ExistingDir, Data, Zone }
    pub fn child(parent: &File, path: &Path, kind: Child) -> io::Result<File> {
        let name = path.file_name().and_then(|n|n.to_str()).filter(|n|legal(n))
            .ok_or(io::ErrorKind::InvalidInput)?;
        let mut text: Vec<u16> = name.encode_utf16().collect();
        if matches!(kind, Child::Zone) {
            text.extend(":Zone.Identifier".encode_utf16());
        }
        let bytes = u16::try_from(text.len()*2).map_err(|_|io::ErrorKind::InvalidInput)?;
        let mut part = UnicodeString {len: bytes, capacity: bytes, text: text.as_mut_ptr()};
        let mut object = Attributes {
            size: size_of::<Attributes>() as u32, root: parent.as_raw_handle(),
            name: &mut part, flags: 0x40, // OBJ_CASE_INSENSITIVE
            security: null_mut(), qos: null_mut(),
        };
        let mut h = null_mut();
        let mut iosb = [0usize; 2];
        let dir = matches!(kind, Child::NewDir | Child::ExistingDir);
        let existing = matches!(kind, Child::ExistingDir);
        // SYNCHRONIZE | FILE_READ_ATTRIBUTES | (LIST_DIRECTORY or WRITE_DATA).
        // FILE_SHARE_READ denies other writers and delete/rename. Synchronous,
        // OPEN_REPARSE_POINT, DIRECTORY_FILE or NON_DIRECTORY_FILE.
        let status = unsafe {
            NtCreateFile(&mut h, if dir {0x100081} else {0x100082}, &mut object,
                &mut iosb, std::ptr::null(), 0, 1, if existing {1} else {2},
                if dir {0x200021} else {0x200060}, null_mut(), 0)
        };
        if status < 0 {
            return Err(io::Error::from_raw_os_error(unsafe {RtlNtStatusToDosError(status)} as i32));
        }
        if h.is_null() || h as isize == -1 {
            return Err(io::ErrorKind::InvalidData.into());
        }
        // Synchronous opens must be final and report FILE_OPENED/FILE_CREATED.
        let file = unsafe {File::from_raw_handle(h)};
        if status != 0 || iosb[1] != if existing {1} else {2} {
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(file)
    }
}
struct State {
    // Only retain the current branch (stage + at most 48 subdirectories).
    chain: Vec<(PathBuf, File)>,
    closed: HashMap<PathBuf, (u64, u64)>,
    stage: PathBuf,
    owned: HashMap<PathBuf, Identity>,
    order: Vec<PathBuf>,
    written: u64,
    items: Vec<Item>,
    names: HashMap<String, (String, bool, bool)>,
    total: u64,
    limit: u64,
    active: Option<usize>,
    out: Option<File>,
    left: u64,
    zone: Option<Vec<u8>>,
    cancel: Check,
    proof: Option<guard::Proof>,
    err: i32,
}
#[no_mangle]
extern "C" fn stopped(s: &State) -> i32 {
    (s.cancel)()
}
#[no_mangle]
extern "C" fn plan(s: &mut State, p: *const u16, n: u32, dir: i32, size: u64) -> i32 {
    if stopped(s) != 0 {
        return 0;
    }
    s.err = 3;
    let Some(name) = string(p, n as usize) else {
        return 0;
    };
    let name = name.replace('/', "\\");
    if !name.split('\\').all(legal) || name.split('\\').count() > 48 {
        return 0;
    }
    let mut prefix = String::new();
    for part in name.split('\\') {
        if !prefix.is_empty() {
            prefix.push('\\');
        }
        prefix.push_str(part);
        let explicit = prefix == name;
        let is_dir = !explicit || dir != 0;
        let key = prefix.to_uppercase();
        if let Some((old, d, seen)) = s.names.get_mut(&key) {
            if *old != prefix || *d != is_dir || (*seen && explicit) {
                return 0;
            }
            *seen |= explicit;
        } else {
            if s.names.len() >= 50000 {
                return 0;
            }
            s.names.insert(key, (prefix.clone(), is_dir, explicit));
        }
    }
    let path = s.stage.join(name);
    if wide(&path).len() > 241 || size > s.limit - s.total || (dir != 0 && size != 0) {
        return 0;
    }
    s.total += size;
    if dir == 0 {
        s.total += s.zone.as_ref().map_or(0, |z| z.len() as u64);
    }
    if s.total > s.limit {
        return 0;
    }
    s.items.push(Item {
        path,
        dir: dir != 0,
        size,
        done: false,
    });
    s.err = 0;
    1
}
fn open_item(s: &mut State, i: usize) -> io::Result<i32> {
    if i >= s.items.len() || s.active.is_some() || s.items[i].done || stopped(s) != 0 {
        return Ok(0);
    }
    let mut free = 0;
    if unsafe {
        GetDiskFreeSpaceExW(
            wide(&s.stage).as_ptr(),
            &mut free,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    } == 0
        || free < s.total + 16777216
    {
        return Ok(0);
    }
    let it = &s.items[i];
    let dir = if it.dir {
        it.path.as_path()
    } else {
        it.path.parent().unwrap()
    };
    while s.chain.last().is_some_and(|(p,_)| !dir.starts_with(p)) {
        s.chain.pop();
    }
    let (start, _) = s.chain.last().ok_or(io::ErrorKind::InvalidData)?;
    let mut parent = start.clone();
    let tail = dir.strip_prefix(&parent).map_err(|_|io::ErrorKind::InvalidData)?;
    for part in tail.components() {
        parent.push(part);
        let (_, root) = s.chain.last().ok_or(io::ErrorKind::InvalidData)?;
        let folder = if let Some(id) = s.owned.get(&parent) {
            let f = lease::child(root, &parent, lease::Child::ExistingDir)?;
            if identity(&f, true)? != *id {
                return Ok(0);
            }
            f
        } else {
            let f = lease::child(root, &parent, lease::Child::NewDir)?;
            s.owned.insert(parent.clone(), identity(&f, true)?);
            s.order.push(parent.clone());
            f
        };
        s.chain.push((parent.clone(), folder));
    }
    let (_, root) = s.chain.last().ok_or(io::ErrorKind::InvalidData)?;
    if !s.owned.get(dir).is_some_and(|id| matches_id(dir, *id)) {
        return Ok(0);
    }
    s.active = Some(i);
    SIZE.store(s.total+s.written,Relaxed);
    s.left = it.size;
    if it.dir {
        return Ok(2);
    }
    let file = lease::child(root, &it.path, lease::Child::Data)?;
    s.owned.insert(it.path.clone(), identity(&file, false)?);
    s.order.push(it.path.clone());
    if s.proof.as_mut().is_some_and(|a| a.begin().is_err()) {
        s.proof = None;
    }
    s.out = Some(file);
    Ok(1)
}
#[no_mangle]
extern "C" fn begin_item(s: &mut State, i: u32) -> i32 {
    let v = open_item(s, i as usize).unwrap_or(0);
    if v == 0 {
        s.err = 5
    }
    v
}
#[no_mangle]
extern "C" fn push_bytes(s: &mut State, p: *const u8, n: u32) -> i32 {
    if n as u64 > s.left || stopped(s) != 0 || p.is_null() {
        s.err = 3;
        return 0;
    }
    let Some(f) = &mut s.out else { return 0 };
    if f.write_all(unsafe { std::slice::from_raw_parts(p, n as usize) })
        .is_err()
    {
        s.err = 5;
        return 0;
    }
    if s.proof.as_mut().is_some_and(|a| {
        a.write(unsafe { std::slice::from_raw_parts(p, n as usize) })
            .is_err()
    }) {
        s.proof = None;
    }
    s.written += n as u64;
    DONE.store(s.written,Relaxed);
    s.left -= n as u64;
    1
}
fn ads(p: &Path) -> PathBuf {
    let mut a = p.as_os_str().to_owned();
    a.push(":Zone.Identifier");
    a.into()
}
fn finish(s: &mut State) -> io::Result<i32> {
    let Some(i) = s.active.take() else {
        return Ok(0);
    };
    if s.left != 0 || stopped(s) != 0 {
        return Ok(0);
    }
    let it = &mut s.items[i];
    if let Some(f) = s.out.take() {
        f.sync_all()?;
        if s.proof
            .as_mut()
            .is_some_and(|a| a.finish(&it.path).is_err())
        {
            s.proof = None;
        }
        if f.metadata()?.len() != it.size {
            return Ok(0);
        }

        if let Some(z) = &s.zone {
            let (_, root) = s.chain.last().ok_or(io::ErrorKind::InvalidData)?;
            let mut stream = lease::child(root, &it.path, lease::Child::Zone)?;
            if identity(&stream, false)? != s.owned[&it.path] {
                return Ok(0);
            }
            stream.write_all(z)?;
            stream.sync_all()?;
            s.total -= z.len() as u64;
            s.written += z.len() as u64;
        }
        // A last-write timestamp may only become visible after closing
        // the writer. This catches ordinary edits, not timestamp restoration.
        // Protected publication still requires the independent byte proof.
        drop(f);
        let final_meta = fs::symlink_metadata(&it.path)?;
        if final_meta.len() != it.size || final_meta.file_attributes() & 0x410 != 0 {
            return Ok(0);
        }
        s.closed.insert(it.path.clone(), stamp(&final_meta));
    }
    it.done = true;
    s.total -= it.size;
    Ok(1)
}
#[no_mangle]
extern "C" fn finish_item(s: &mut State) -> i32 {
    finish(s).unwrap_or_else(|_| {
        s.err = 5;
        0
    })
}
impl State {
    fn intact(&self) -> io::Result<bool> {
        if self.owned.len() != self.names.len() + 1 {
            return Ok(false);
        }
        let mut count = 0;
        for path in &self.order {
            let id = self.owned[path];
            if !matches_id(path, id) {
                return Ok(false);
            }
            if !id.dir && self.closed.get(path) != Some(&stamp(&fs::symlink_metadata(path)?)) {
                return Ok(false);
            }
            if id.dir {
                for child in fs::read_dir(path)? {
                    count += 1;
                    if !self.owned.contains_key(&child?.path()) {
                        return Ok(false);
                    }
                }
            }
        }
        Ok(count == self.names.len())
    }
    fn cleanup(&mut self) -> bool {
        self.out.take();
        self.chain.clear();
        let mut ok = true;
        for path in self.order.iter().rev() {
            ok &= remove_owned(path, self.owned[path], self.closed.get(path));
        }
        ok
    }
}
fn report(result: &mut [u16], stage: &Path) -> i32 {
    let w = wide(stage);
    result.fill(0);
    result[..w.len()].copy_from_slice(&w);
    7
}
fn run(
    src: &Path,
    dst: &Path,
    pw: *const u16,
    cancel: Check,
    limit: u64,
    result: &mut [u16],
    residual: &mut [u16],
    used: &mut u64,
    protect: bool,
    pins: &mut *mut c_void,
) -> io::Result<i32> {
    if !local(src) || !local(dst) || !src.is_file() || !dst.is_dir() {
        return Ok(3);
    }
    let input = OpenOptions::new()
        .read(true)
        .share_mode(1)
        .custom_flags(0x00200000)
        .open(src)?;
    let len = input.metadata()?.len();
    if len < 8 {
        return Ok(1);
    }
    if len > 16 << 30 {
        return Ok(3);
    }
    let mut sig = [0; 8];
    (&input).read_exact(&mut sig)?;
    let format = match src
        .extension()
        .and_then(|x| x.to_str())
        .unwrap_or("")
        .to_lowercase()
        .as_str()
    {
        "zip" if &sig[..4] == b"PK\x03\x04" => 1,
        "7z" if &sig[..6] == b"7z\xbc\xaf\x27\x1c" => 7,
        "rar" if &sig[..7] == b"Rar!\x1a\x07\x00" => 3,
        "rar" if &sig == b"Rar!\x1a\x07\x01\x00" => 0xcc,
        _ => return Ok(1),
    };
    use std::io::Seek;
    (&input).rewind()?;
    let zone = match File::open(ads(src)) {
        Ok(f) => {
            let mut z = vec![];
            f.take(65537).read_to_end(&mut z)?;
            if z.len() > 65536 {
                return Ok(3);
            }
            Some(z)
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    let stage = dst.join(format!(
        ".hiraku-{:x}-{:x}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    if wide(&stage).len() > 241 {
        return Ok(3);
    }
    let ancestors = lease::destination(dst)?;
    let root = lease::child(ancestors.last().ok_or(io::ErrorKind::InvalidInput)?, &stage, lease::Child::NewDir)?;
    let Ok(id) = identity(&root, true) else {
        return Ok(report(residual, &stage));
    };
    let mut s = State {
        chain: vec![(stage.clone(), root)],
        closed: HashMap::new(),
        stage: stage.clone(),
        owned: HashMap::from([(stage.clone(), id)]),
        written: 0,
        order: vec![stage.clone()],
        items: vec![],
        names: HashMap::new(),
        total: 0,
        limit: limit.min(8 << 30),
        active: None,
        out: None,
        left: 0,
        zone,
        cancel,
        proof: if protect { guard::Proof::new() } else { None },
        err: 0,
    };
    let status = (|| -> io::Result<i32> {
        let dll = std::env::current_exe()?.with_file_name("7z.dll");
        let code = unsafe {
            decode(
                wide(&dll).as_ptr(),
                input.as_raw_handle(),
                format,
                &mut s,
                pw,
                len,
            )
        };
        if cancel() != 0 {
            return Ok(6);
        }
        if s.err != 0 {
            return Ok(s.err);
        }
        if code != 0 {
            return Ok(code);
        }
        if s.items.is_empty()
            || s.total != 0
            || s.active.is_some()
            || s.items.iter().any(|i| !i.done || !plain(&i.path))
        {
            return Ok(1);
        }

        DONE.store(s.written,Relaxed);
        let mut entries = fs::read_dir(&stage)?;
        let first = entries.next().ok_or(io::ErrorKind::InvalidData)??;
        let (from, name) = if entries.next().is_none() && first.file_type()?.is_dir() {
            (first.path(), first.file_name())
        } else {
            (stage.clone(), src.file_stem().unwrap().to_owned())
        };
        let name = name.to_string_lossy();
        if !legal(&name) {
            return Ok(3);
        }
        let max_extra = s
            .order
            .iter()
            .filter(|p| p.starts_with(&from))
            .map(|p| wide(p).len() - wide(&from).len())
            .max()
            .unwrap_or(0);
        for n in 0..1000 {
            let to = dst.join(if n == 0 {
                name.to_string()
            } else {
                format!("{name} ({n})")
            });
            let w = wide(&to);
            if w.len() + max_extra > 241 || w.len() > result.len() || !plain(dst) {
                return Ok(3);
            }
            if cancel() != 0 {
                return Ok(6);
            }
            if occupied(&to)? {
                continue;
            }
            if !s.intact()? || !s.owned.get(&from).is_some_and(|id| matches_id(&from, *id)) {
                return Ok(5);
            }
            if cancel() != 0 {
                return Ok(6);
            }
            // Release our own no-delete handles only at the commit boundary.
            // An external reader denying delete still vetoes the rename.
            s.chain.clear();
            if unsafe { MoveFileW(wide(&from).as_ptr(), w.as_ptr()) } != 0 {
                if let Some(proof) = &s.proof {
                    if let Ok(files) = proof.verify(&s, &from, &to) {
                        *pins = Box::into_raw(Box::new(files)) as *mut c_void;
                    }
                }
                s.order.truncate(usize::from(from != stage));
                result[..w.len()].copy_from_slice(&w);
                return Ok(0);
            }
            if !occupied(&to)? {
                return Ok(5);
            }
        }
        Ok(5)
    })();
    *used = s.written;
    if !s.cleanup() {
        return Ok(report(residual, &stage));
    }
    status
}
#[no_mangle]
pub extern "system" fn core_version() -> i32 {
    600
}
#[no_mangle]
pub unsafe extern "system" fn hiraku40(
    src: *const u16,
    n: u32,
    dst: *const u16,
    m: u32,
    pw: *const u16,
    cancel: Check,
    limit: u64,
    result: *mut u16,
    residual: *mut u16,
    used: *mut u64,
    protect: i32,
    pins: *mut *mut c_void,
) -> i32 {
    *pins = std::ptr::null_mut();
    SIZE.store(0,Relaxed);
    DONE.store(0,Relaxed);
    *used = 0;
    *result = 0;
    *residual = 0;
    let (Some(a), Some(b)) = (string(src, n as usize), string(dst, m as usize)) else {
        return 3;
    };
    run(
        Path::new(&a),
        Path::new(&b),
        pw,
        cancel,
        limit,
        std::slice::from_raw_parts_mut(result, 260),
        std::slice::from_raw_parts_mut(residual, 260),
        &mut *used,
        protect != 0,
        &mut *pins,
    )
    .unwrap_or(5)
}
extern "C" {
    fn same_archive(path: *const u16, original: *const u32) -> i32;
    fn recycle_local(path: *const u16, original: *const u32, quiet: i32) -> i32;
}
#[no_mangle]
pub unsafe extern "system" fn recycle(path: *const u16, n: u32, original: *const u32) -> i32 {
    recycle_impl(path,n,original,0)
}
#[no_mangle]
pub unsafe extern "system" fn recycle_quiet(path: *const u16, n: u32, original: *const u32) -> i32 {
    recycle_impl(path,n,original,1)
}
unsafe fn recycle_impl(path: *const u16, n: u32, original: *const u32, quiet: i32) -> i32 {
    let Some(s) = string(path, n as usize) else {
        return 0;
    };
    let p = Path::new(&s);
    if !local(p)
        || !p.is_file()
        || !matches!(
            p.extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_lowercase()
                .as_str(),
            "zip" | "7z" | "rar"
        )
    {
        return 0;
    }
    recycle_local(wide(p).as_ptr(), original,quiet)
}
#[no_mangle]
pub unsafe extern "system" fn safe_path(path: *const u16, n: u32) -> i32 {
    let Some(s) = string(path, n as usize) else {
        return 0;
    };
    local(Path::new(&s)) as i32
}
#[no_mangle]
pub unsafe extern "system" fn can_recycle(path: *const u16, n: u32, original: *const u32) -> i32 {
    if safe_path(path, n) == 0 {
        return 0;
    }
    same_archive(path, original)
}
