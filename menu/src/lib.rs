//! Windows 11 IExplorerCommand server. Local STA surrogate only.
#![allow(non_snake_case)]
mod command;
mod entry;
use entry::Entry;
use std::{
    cell::Cell,
    ffi::{c_void, OsString},
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::PathBuf,
    ptr::null_mut,
    rc::Rc,
    sync::atomic::{AtomicUsize, Ordering::SeqCst},
};
use windows::core::{
    implement, Error, IUnknown, Interface, Ref, Result, BOOL, GUID, HRESULT, PCWSTR, PWSTR,
};
use windows::Win32::{
    Foundation::*,
    System::{
        Com::{IBindCtx, IClassFactory, IClassFactory_Impl},
        LibraryLoader::{
            GetModuleFileNameW, GetModuleHandleExW, GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS,
            GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
        },
    },
    UI::Shell::{
        IEnumExplorerCommand, IEnumExplorerCommand_Impl, IExplorerCommand, IExplorerCommand_Impl,
        IShellItemArray, SHStrDupW, ECF_DEFAULT, ECF_HASSUBCOMMANDS, ECS_ENABLED, ECS_HIDDEN,
    },
};

const CLASS: GUID = GUID::from_u128(0x7074775a_b191_4874_91a7_a13fb3f806e2);
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn program() -> Result<PathBuf> {
    let mut module = HMODULE::default();
    let mut buf = vec![0; 32768];
    let n = unsafe {
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            PCWSTR(DllGetClassObject as *const () as *const u16),
            &mut module,
        )?;
        GetModuleFileNameW(Some(module), &mut buf) as usize
    };
    if n == 0 || n >= buf.len() {
        return Err(E_FAIL.into());
    }
    let path = PathBuf::from(OsString::from_wide(&buf[..n]));
    Ok(path.with_file_name("Dadbazip.exe"))
}

static OBJECTS: AtomicUsize = AtomicUsize::new(0);
static LOCKS: AtomicUsize = AtomicUsize::new(0);
struct Live;
impl Live {
    fn new() -> Self {
        OBJECTS.fetch_add(1, SeqCst);
        Live
    }
}
impl Drop for Live {
    fn drop(&mut self) {
        OBJECTS.fetch_sub(1, SeqCst);
    }
}

#[implement(IClassFactory)]
struct Factory {
    _live: Live,
}
impl IClassFactory_Impl for Factory_Impl {
    fn CreateInstance(
        &self,
        outer: Ref<IUnknown>,
        iid: *const GUID,
        out: *mut *mut c_void,
    ) -> Result<()> {
        if iid.is_null() || out.is_null() {
            return Err(E_POINTER.into());
        }
        unsafe {
            out.write(null_mut());
        }
        if !outer.is_null() {
            return Err(CLASS_E_NOAGGREGATION.into());
        }
        let root = Menu::new(Entry {
            kind: 0,
            title: "Dadbazip".into(),
            args: "--here".into(),
        });
        unsafe { root.query(iid, out).ok() }
    }
    fn LockServer(&self, enable: BOOL) -> Result<()> {
        if enable.as_bool() {
            LOCKS.fetch_add(1, SeqCst);
        } else if LOCKS
            .fetch_update(SeqCst, SeqCst, |v| v.checked_sub(1))
            .is_err()
        {
            return Err(E_UNEXPECTED.into());
        }
        Ok(())
    }
}

#[implement(IExplorerCommand)]
struct Menu {
    entry: Entry,
    _live: Live,
}
impl Menu {
    fn new(entry: Entry) -> IExplorerCommand {
        Self {
            entry,
            _live: Live::new(),
        }
        .into()
    }
}
impl IExplorerCommand_Impl for Menu_Impl {
    fn GetTitle(&self, _: Ref<IShellItemArray>) -> Result<PWSTR> {
        unsafe { SHStrDupW(PCWSTR(wide(&self.entry.title).as_ptr())) }
    }
    fn GetIcon(&self, _: Ref<IShellItemArray>) -> Result<PWSTR> {
        if self.entry.kind != 0 {
            return Err(E_NOTIMPL.into());
        }
        let path: Vec<u16> = program()?
            .as_os_str()
            .encode_wide()
            .chain(wide(",0"))
            .collect();
        unsafe { SHStrDupW(PCWSTR(path.as_ptr())) }
    }
    fn GetToolTip(&self, _: Ref<IShellItemArray>) -> Result<PWSTR> {
        Err(E_NOTIMPL.into())
    }
    fn GetCanonicalName(&self) -> Result<GUID> {
        let mut name = CLASS;
        name.data1 += self.entry.kind;
        Ok(name)
    }
    fn GetState(&self, items: Ref<IShellItemArray>, _: BOOL) -> Result<u32> {
        let ok = items
            .as_ref()
            .is_some_and(|a| command::plan(&self.entry, a).is_ok());
        Ok(if ok { ECS_ENABLED } else { ECS_HIDDEN }.0 as u32)
    }
    fn Invoke(&self, items: Ref<IShellItemArray>, _: Ref<IBindCtx>) -> Result<()> {
        if self.entry.kind == 0 {
            return Err(E_NOTIMPL.into());
        }
        command::plan(&self.entry, items.as_ref().ok_or(E_INVALIDARG)?)?.run()
    }
    fn GetFlags(&self) -> Result<u32> {
        Ok(if self.entry.kind == 0 {
            ECF_HASSUBCOMMANDS
        } else {
            ECF_DEFAULT
        }
        .0 as u32)
    }
    fn EnumSubCommands(&self) -> Result<IEnumExplorerCommand> {
        if self.entry.kind != 0 {
            return Err(E_NOTIMPL.into());
        }
        Ok(Children::at(Rc::new(entry::entries()), 0))
    }
}

// A clone keeps its own position in the same immutable STA snapshot.
#[implement(IEnumExplorerCommand)]
struct Children {
    list: Rc<Vec<Entry>>,
    pos: Cell<usize>,
    _live: Live,
}
impl Children {
    fn at(list: Rc<Vec<Entry>>, index: usize) -> IEnumExplorerCommand {
        Self {
            list,
            pos: Cell::new(index),
            _live: Live::new(),
        }
        .into()
    }
}
impl IEnumExplorerCommand_Impl for Children_Impl {
    fn Next(&self, n: u32, out: *mut Option<IExplorerCommand>, fetched: *mut u32) -> HRESULT {
        if out.is_null() || (n != 1 && fetched.is_null()) {
            return E_POINTER;
        }
        let pos = self.pos.get();
        let count = (n as usize).min(self.list.len() - pos);
        for i in 0..count {
            let item = Menu::new(self.list[pos + i].clone());
            unsafe {
                out.add(i).write(Some(item));
            }
        }
        self.pos.set(pos + count);
        if !fetched.is_null() {
            unsafe {
                fetched.write(count as u32);
            }
        }
        if count == n as usize {
            S_OK
        } else {
            S_FALSE
        }
    }
    fn Skip(&self, n: u32) -> Result<()> {
        let pos = self.pos.get() + n as usize;
        self.pos.set(pos.min(self.list.len()));
        // windows-rs maps Ok(()) to S_OK; use the nonzero HRESULT explicitly.
        if pos > self.list.len() {
            Err(Error::from_hresult(S_FALSE))
        } else {
            Ok(())
        }
    }
    fn Reset(&self) -> Result<()> {
        self.pos.set(0);
        Ok(())
    }
    fn Clone(&self) -> Result<IEnumExplorerCommand> {
        Ok(Children::at(self.list.clone(), self.pos.get()))
    }
}

/// # Safety
/// COM passes valid GUIDs and a writable interface pointer.
#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    clsid: *const GUID,
    iid: *const GUID,
    out: *mut *mut c_void,
) -> HRESULT {
    if out.is_null() {
        return E_POINTER;
    }
    out.write(null_mut());
    if clsid.is_null() || iid.is_null() {
        return E_POINTER;
    }
    if *clsid != CLASS {
        return CLASS_E_CLASSNOTAVAILABLE;
    }
    let factory: IClassFactory = Factory { _live: Live::new() }.into();
    factory.query(iid, out)
}

#[no_mangle]
pub extern "system" fn DllCanUnloadNow() -> HRESULT {
    if OBJECTS.load(SeqCst) == 0 && LOCKS.load(SeqCst) == 0 {
        S_OK
    } else {
        S_FALSE
    }
}
