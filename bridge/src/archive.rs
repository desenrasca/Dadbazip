//! Minimal 7-Zip 26.07 COM ABI. Interfaces are borrowed through Close + Release,
//! and are not retained across calls. The DLL and its exports are process-local.
use std::{
    ffi::c_void,
    mem::offset_of,
    ptr::{addr_of, null, null_mut},
    sync::{
        atomic::{AtomicBool, AtomicI32, Ordering::Relaxed},
        Mutex, OnceLock,
    },
};
use windows::Win32::{
    Foundation::{
        SysAllocString, E_ABORT, E_FAIL, E_NOINTERFACE, E_OUTOFMEMORY, E_POINTER, HANDLE, S_OK,
    },
    Storage::FileSystem::{
        SetFilePointerEx, FILE_ATTRIBUTE_REPARSE_POINT, SET_FILE_POINTER_MOVE_METHOD,
    },
    System::{
        Com::StructuredStorage::{PropVariantClear, PROPVARIANT},
        LibraryLoader::{
            GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR,
            LOAD_LIBRARY_SEARCH_SYSTEM32,
        },
        Variant::{VT_BOOL, VT_BSTR, VT_EMPTY, VT_UI4, VT_UI8},
    },
};
use windows_core::{s, IUnknown, Interface, GUID, HRESULT, PCWSTR};
type Raw = *mut c_void;
extern "C" {
    fn plan(state: Raw, path: *const u16, n: u32, dir: i32, size: u64) -> i32;
    fn begin_item(state: Raw, index: u32) -> i32;
    fn push_bytes(state: Raw, data: *const u8, len: u32) -> i32;
    fn finish_item(state: Raw) -> i32;
    fn stopped(state: Raw) -> i32;
}
// The decoder's byte buffer is not initially readable. Don't construct a Rust slice over it.
#[link(name = "kernel32")]
extern "system" {
    fn ReadFile(file: Raw, buf: Raw, n: u32, got: *mut u32, overlapped: Raw) -> i32;
}

const fn iid(group: u8, sub: u8) -> GUID {
    GUID {
        data1: 0x23170f69,
        data2: 0x40c1,
        data3: 0x278a,
        data4: [0, 0, 0, group, 0, sub, 0, 0],
    }
}
type This = *const Face;
#[repr(C)]
struct Face {
    table: *const c_void,
    offset: usize,
}
impl Face {
    fn new<T: 'static>(vt: &'static T, offset: usize) -> Self {
        Self {
            table: std::ptr::from_ref(vt).cast(),
            offset,
        }
    }
}
#[repr(C)]
struct Base {
    query: unsafe extern "system" fn(This, *const GUID, *mut This) -> HRESULT,
    add_ref: unsafe extern "system" fn(This) -> u32,
    release: unsafe extern "system" fn(This) -> u32,
}
const BASE: Base = Base {
    query,
    add_ref,
    release,
};

#[repr(C)]
struct Input {
    base: Base,
    read: unsafe extern "system" fn(This, Raw, u32, *mut u32) -> HRESULT,
    seek: unsafe extern "system" fn(This, i64, u32, *mut u64) -> HRESULT,
}
#[repr(C)]
struct Output {
    base: Base,
    write: unsafe extern "system" fn(This, *const u8, u32, *mut u32) -> HRESULT,
}
#[repr(C)]
struct Password {
    base: Base,
    password: unsafe extern "system" fn(This, *mut *const u16) -> HRESULT,
}
#[repr(C)]
struct Open {
    base: Base,
    total: unsafe extern "system" fn(This, *const u64, *const u64) -> HRESULT,
    progress: unsafe extern "system" fn(This, *const u64, *const u64) -> HRESULT,
}
#[repr(C)]
struct Extract {
    base: Base,
    total: unsafe extern "system" fn(This, u64) -> HRESULT,
    progress: unsafe extern "system" fn(This, *const u64) -> HRESULT,
    stream: unsafe extern "system" fn(This, u32, *mut This, i32) -> HRESULT,
    prepare: unsafe extern "system" fn(This, i32) -> HRESULT,
    result: unsafe extern "system" fn(This, i32) -> HRESULT,
}

static INPUT: Input = Input {
    base: BASE,
    read,
    seek,
};
static OUTPUT: Output = Output { base: BASE, write };
static PASSWORD: Password = Password {
    base: BASE,
    password,
};
static OPEN: Open = Open {
    base: BASE,
    total: opening,
    progress: opening,
};
static EXTRACT: Extract = Extract {
    base: BASE,
    total,
    progress,
    stream,
    prepare,
    result,
};

#[repr(C)]
struct Streams {
    input: Face,
    output: Face,
    password: Face,
    open: Face,
    extract: Face,
    file: Raw,
    state: Raw,
    pw: *const u16,
    requested: AtomicBool,
    operation: AtomicI32,
    // 7-Zip progress may arrive from another thread while output is being written.
    gate: Mutex<()>,
}
impl Streams {
    fn new(file: Raw, state: Raw, pw: *const u16) -> Self {
        Self {
            input: Face::new(&INPUT, offset_of!(Self, input)),
            output: Face::new(&OUTPUT, offset_of!(Self, output)),
            password: Face::new(&PASSWORD, offset_of!(Self, password)),
            open: Face::new(&OPEN, offset_of!(Self, open)),
            extract: Face::new(&EXTRACT, offset_of!(Self, extract)),
            file,
            state,
            pw,
            requested: AtomicBool::new(false),
            operation: AtomicI32::new(-1),
            gate: Mutex::new(()),
        }
    }
    fn lock(&self) -> std::sync::MutexGuard<'_, ()> {
        self.gate.lock().unwrap_or_else(|e| e.into_inner())
    }
    unsafe fn check(&self) -> HRESULT {
        let _guard = self.lock();
        if stopped(self.state) != 0 {
            E_ABORT
        } else {
            S_OK
        }
    }
}
// Each pointer refers to a Face embedded in the same, still-live stack object.
unsafe fn owner<'a>(this: This) -> &'a Streams {
    &*this.byte_sub((*this).offset).cast::<Streams>()
}
unsafe extern "system" fn query(this: This, id: *const GUID, out: *mut This) -> HRESULT {
    if out.is_null() || id.is_null() {
        return E_POINTER;
    }
    let ctx = owner(this);
    *out = if *id == IUnknown::IID || *id == iid(3, 3) || *id == iid(3, 1) {
        addr_of!(ctx.input)
    } else if *id == iid(6, 0x10) {
        addr_of!(ctx.open)
    } else if *id == iid(6, 0x20) || *id == iid(0, 5) {
        addr_of!(ctx.extract)
    } else if *id == iid(5, 0x10) {
        addr_of!(ctx.password)
    } else if *id == iid(3, 2) {
        addr_of!(ctx.output)
    } else {
        null()
    };
    if (*out).is_null() {
        E_NOINTERFACE
    } else {
        S_OK
    }
}
// Borrowed 7-Zip SDK adapters, not free-standing COM objects. All faces must
// outlive Close and the reader's final Release. Never hand to an async client.
unsafe extern "system" fn add_ref(_: This) -> u32 {
    2
}
unsafe extern "system" fn release(_: This) -> u32 {
    1
}
unsafe extern "system" fn read(this: This, buf: Raw, n: u32, got: *mut u32) -> HRESULT {
    let ctx = owner(this);
    let mut bytes = 0;
    let ok = ReadFile(ctx.file, buf, n, &mut bytes, null_mut());
    if !got.is_null() {
        *got = bytes;
    }
    if ok == 0 {
        E_FAIL
    } else {
        ctx.check()
    }
}
unsafe extern "system" fn seek(this: This, delta: i64, mode: u32, pos: *mut u64) -> HRESULT {
    let mut offset = 0;
    if SetFilePointerEx(
        HANDLE(owner(this).file),
        delta,
        Some(&mut offset),
        SET_FILE_POINTER_MOVE_METHOD(mode),
    )
    .is_err()
    {
        return E_FAIL;
    }
    if !pos.is_null() {
        *pos = offset as u64;
    }
    S_OK
}
unsafe extern "system" fn password(this: This, out: *mut *const u16) -> HRESULT {
    if out.is_null() {
        return E_POINTER;
    }
    *out = null();
    let ctx = owner(this);
    ctx.requested.store(true, Relaxed);
    if ctx.pw.is_null() {
        return E_ABORT;
    }
    *out = SysAllocString(PCWSTR(ctx.pw)).into_raw();
    if (*out).is_null() {
        E_OUTOFMEMORY
    } else {
        S_OK
    }
}
unsafe extern "system" fn opening(this: This, _: *const u64, _: *const u64) -> HRESULT {
    owner(this).check()
}
unsafe extern "system" fn total(this: This, _: u64) -> HRESULT {
    owner(this).check()
}
unsafe extern "system" fn progress(this: This, _: *const u64) -> HRESULT {
    owner(this).check()
}
unsafe extern "system" fn stream(this: This, index: u32, out: *mut This, mode: i32) -> HRESULT {
    if out.is_null() {
        return E_POINTER;
    }
    *out = null();
    if mode != 0 {
        return E_FAIL;
    }
    let ctx = owner(this);
    let _guard = ctx.lock();
    match begin_item(ctx.state, index) {
        1 => {
            *out = addr_of!(ctx.output);
            S_OK
        }
        2 => S_OK, // Directory, no writable stream.
        _ => E_ABORT,
    }
}
unsafe extern "system" fn prepare(this: This, mode: i32) -> HRESULT {
    if mode != 0 {
        E_FAIL
    } else {
        owner(this).check()
    }
}
unsafe extern "system" fn write(this: This, buf: *const u8, n: u32, done: *mut u32) -> HRESULT {
    let ctx = owner(this);
    let _guard = ctx.lock();
    if !done.is_null() {
        *done = 0;
    }
    if n != 0 && push_bytes(ctx.state, buf, n) == 0 {
        return E_ABORT;
    }
    if !done.is_null() {
        *done = n;
    }
    S_OK
}
unsafe extern "system" fn result(this: This, r: i32) -> HRESULT {
    let ctx = owner(this);
    let _guard = ctx.lock();
    ctx.operation.store(r, Relaxed);
    if r == 0 && finish_item(ctx.state) != 0 {
        S_OK
    } else {
        E_FAIL
    }
}

#[repr(C)]
struct Archive {
    query: unsafe extern "system" fn(Raw, *const GUID, *mut Raw) -> HRESULT,
    add_ref: unsafe extern "system" fn(Raw) -> u32,
    release: unsafe extern "system" fn(Raw) -> u32,
    open: unsafe extern "system" fn(Raw, This, *const u64, This) -> HRESULT,
    close: unsafe extern "system" fn(Raw) -> HRESULT,
    count: unsafe extern "system" fn(Raw, *mut u32) -> HRESULT,
    property: unsafe extern "system" fn(Raw, u32, u32, *mut PROPVARIANT) -> HRESULT,
    extract: unsafe extern "system" fn(Raw, *const u32, u32, i32, This) -> HRESULT,
    archive_property: unsafe extern "system" fn(Raw, u32, *mut PROPVARIANT) -> HRESULT,
}

struct Prop(PROPVARIANT);
impl Drop for Prop {
    fn drop(&mut self) {
        unsafe {
            let _ = PropVariantClear(&mut self.0);
        }
    }
}
impl Prop {
    fn number(&self) -> Option<u64> {
        unsafe {
            let p = &self.0.Anonymous.Anonymous;
            match p.vt {
                VT_EMPTY => Some(0),
                VT_BOOL => Some((p.Anonymous.boolVal.0 != 0) as u64),
                VT_UI4 => Some(p.Anonymous.ulVal as u64),
                VT_UI8 => Some(p.Anonymous.uhVal),
                _ => None,
            }
        }
    }
}
struct Reader {
    raw: Raw,
}
impl Reader {
    unsafe fn vt(&self) -> &Archive {
        &**self.raw.cast::<*const Archive>()
    }
    unsafe fn prop(&self, index: Option<u32>, id: u32) -> Option<Prop> {
        let mut p = Prop(PROPVARIANT::default());
        let hr = match index {
            Some(i) => (self.vt().property)(self.raw, i, id, &mut p.0),
            None => (self.vt().archive_property)(self.raw, id, &mut p.0),
        };
        (hr == S_OK).then_some(p)
    }
    unsafe fn clean(&self) -> bool {
        // ErrorFlags, WarningFlags, IsVolume, Offset.
        [71, 72, 35, 36]
            .into_iter()
            .all(|id| self.prop(None, id).and_then(|v| v.number()) == Some(0))
    }
    unsafe fn plan_item(&self, ctx: &Streams, i: u32) -> Option<()> {
        // IDs defined by the stable 7-Zip PropID ABI.
        let get = |id| self.prop(Some(i), id);
        let path = get(3)?;
        let p = &path.0.Anonymous.Anonymous;
        if p.vt != VT_BSTR {
            return None;
        }
        let name = &p.Anonymous.bstrVal;
        let dir = get(6)?.number()?;
        let size = get(7)?;
        if dir > 1 || (dir == 0 && !matches!(size.0.Anonymous.Anonymous.vt, VT_UI8 | VT_UI4)) {
            return None;
        }
        let attr = get(9)?.number()?;
        if attr & FILE_ATTRIBUTE_REPARSE_POINT.0 as u64 != 0 {
            return None;
        }
        for mode in [get(53)?.number()?, attr >> 16] {
            if !matches!(mode & 0o170000, 0 | 0o100000 | 0o040000) {
                return None;
            }
        }
        // SymLink, HardLink, NtReparse, CopyLink, IsAltStream, IsAnti,
        // SplitBefore, SplitAfter, IsDeleted.
        for id in [54, 90, 89, 95, 63, 21, 16, 17, 65] {
            if get(id)?.number()? != 0 {
                return None;
            }
        }
        let _guard = ctx.lock();
        if name.is_empty()
            || plan(
                ctx.state,
                name.as_ptr(),
                name.len() as u32,
                dir as i32,
                size.number()?,
            ) == 0
        {
            return None;
        }
        Some(())
    }
    unsafe fn unpack(&self, ctx: &Streams, len: u64) -> bool {
        let mut n = 0;
        if !self.clean() || (self.vt().count)(self.raw, &mut n) != S_OK || n == 0 || n > 50000 {
            return false;
        }
        if self.prop(None, 44).and_then(|v| v.number()) != Some(len) {
            return false;
        }
        for i in 0..n {
            if self.plan_item(ctx, i).is_none() {
                return false;
            }
        }
        (self.vt().extract)(self.raw, null(), u32::MAX, 0, addr_of!(ctx.extract)) == S_OK
            && self.clean()
    }
}
impl Drop for Reader {
    fn drop(&mut self) {
        unsafe {
            let _ = (self.vt().close)(self.raw);
            (self.vt().release)(self.raw);
        }
    }
}

type Create = unsafe extern "system" fn(*const GUID, *const GUID, *mut Raw) -> HRESULT;
static CREATE: OnceLock<Option<Create>> = OnceLock::new();
unsafe fn load(dll: *const u16) -> Option<Create> {
    let module = LoadLibraryExW(
        PCWSTR(dll),
        None,
        LOAD_LIBRARY_SEARCH_SYSTEM32 | LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR,
    )
    .ok()?;
    let proc = GetProcAddress(module, s!("CreateObject"))?;
    // Keep the module loaded until process exit, as the function pointer is cached.
    Some(std::mem::transmute::<
        unsafe extern "system" fn() -> isize,
        Create,
    >(proc))
}

/// # Safety
/// dll must point to the trusted, pinned absolute 7z.dll path. file is a
/// borrowed synchronous archive handle. state must exclusively belong to the
/// supplied core callbacks. The optional password is nul-terminated UTF-16.
/// All arguments must remain valid until this function returns.
#[no_mangle]
pub unsafe extern "C" fn decode(
    dll: *const u16,
    file: Raw,
    format: u8,
    state: Raw,
    pw: *const u16,
    len: u64,
) -> i32 {
    if dll.is_null() || file.is_null() || state.is_null() {
        return 4;
    }
    let Some(create) = *CREATE.get_or_init(|| load(dll)) else {
        return 4;
    };
    let cls = GUID {
        data4: [0x10, 0, 0, 1, 0x10, format, 0, 0],
        ..iid(0, 0)
    };
    let mut raw = null_mut();
    if create(&cls, &iid(6, 0x60), &mut raw) != S_OK || raw.is_null() {
        return 4;
    }
    let ctx = Streams::new(file, state, pw);
    let reader = Reader { raw };
    let opened = (reader.vt().open)(raw, addr_of!(ctx.input), null(), addr_of!(ctx.open)) == S_OK;
    let ok = opened && reader.unpack(&ctx, len);
    drop(reader);
    if ok {
        return 0;
    }
    if !ctx.requested.load(Relaxed) {
        return 1;
    }
    let op = ctx.operation.load(Relaxed);
    // WrongPassword=9. DataError=2 and CRCError=3 are ambiguous outside ZIP.
    if pw.is_null() || op == 9 || (format != 1 && (!opened || matches!(op, 2 | 3))) {
        2
    } else {
        1
    }
}
