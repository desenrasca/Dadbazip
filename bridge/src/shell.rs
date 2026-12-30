use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use windows::Win32::{
    Foundation::{CloseHandle, E_ABORT, S_OK},
    Storage::FileSystem::*,
    System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER,
        COINIT_APARTMENTTHREADED,
    },
    UI::Shell::*,
};
use windows_core::{implement, Interface, Ref, Result, HRESULT, PCWSTR};

type Info = BY_HANDLE_FILE_INFORMATION;
const _: () = assert!(std::mem::size_of::<Info>() == 13 * 4);

fn identity(path: PCWSTR, original: &Info) -> bool {
    if path.is_null()
        || original.nNumberOfLinks != 1
        || original.nFileIndexHigh | original.nFileIndexLow == 0
    {
        return false;
    }
    unsafe {
        let Ok(h) = CreateFileW(
            path,
            FILE_READ_ATTRIBUTES.0,
            FILE_SHARE_READ | FILE_SHARE_DELETE,
            None,
            OPEN_EXISTING,
            FILE_FLAG_OPEN_REPARSE_POINT,
            None,
        ) else {
            return false;
        };
        let mut now = Info::default();
        let ok = GetFileInformationByHandle(h, &mut now).is_ok();
        let _ = CloseHandle(h);
        ok && now.dwFileAttributes
            & (FILE_ATTRIBUTE_REPARSE_POINT | FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_READONLY).0
            == 0
            && now.nNumberOfLinks == 1
            && now.dwVolumeSerialNumber == original.dwVolumeSerialNumber
            && now.nFileIndexHigh == original.nFileIndexHigh
            && now.nFileIndexLow == original.nFileIndexLow
            && now.nFileSizeHigh == original.nFileSizeHigh
            && now.nFileSizeLow == original.nFileSizeLow
            && now.ftCreationTime == original.ftCreationTime
            && now.ftLastWriteTime == original.ftLastWriteTime
    }
}

/// # Safety
/// path must be nul-terminated UTF-16. original must point to a saved
/// BY_HANDLE_FILE_INFORMATION (13 aligned u32s). Both must remain valid.
#[no_mangle]
pub unsafe extern "C" fn same_archive(path: *const u16, original: *const u32) -> i32 {
    original
        .cast::<Info>()
        .as_ref()
        .is_some_and(|id| identity(PCWSTR(path), id)) as i32
}

fn same_item(src: &IShellItem, id: &Info) -> bool {
    unsafe {
        let Ok(path) = src.GetDisplayName(SIGDN_FILESYSPATH) else {
            return false;
        };
        let ok = identity(PCWSTR(path.0), id);
        CoTaskMemFree(Some(path.0.cast()));
        ok
    }
}

#[implement(IFileOperationProgressSink)]
struct Guard {
    id: Info,
    accepted: Arc<AtomicBool>,
}

#[allow(non_snake_case)]
impl IFileOperationProgressSink_Impl for Guard_Impl {
    fn StartOperations(&self) -> Result<()> {
        Ok(())
    }
    fn FinishOperations(&self, _: HRESULT) -> Result<()> {
        Ok(())
    }
    fn PreDeleteItem(&self, flags: u32, item: Ref<IShellItem>) -> Result<()> {
        if flags & TSF_DELETE_RECYCLE_IF_POSSIBLE.0 as u32 != 0 && same_item(item.ok()?, &self.id) {
            Ok(())
        } else {
            Err(E_ABORT.into())
        }
    }
    fn PostDeleteItem(
        &self,
        _: u32,
        _: Ref<IShellItem>,
        hr: HRESULT,
        moved: Ref<IShellItem>,
    ) -> Result<()> {
        self.accepted
            .store(transferred(hr, !moved.is_null()), Ordering::Release);
        Ok(())
    }
    fn PreRenameItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR) -> Result<()> {
        Err(E_ABORT.into())
    }
    fn PostRenameItem(
        &self,
        _: u32,
        _: Ref<IShellItem>,
        _: &PCWSTR,
        _: HRESULT,
        _: Ref<IShellItem>,
    ) -> Result<()> {
        Err(E_ABORT.into())
    }
    fn PreMoveItem(
        &self,
        _: u32,
        _: Ref<IShellItem>,
        _: Ref<IShellItem>,
        _: &PCWSTR,
    ) -> Result<()> {
        Err(E_ABORT.into())
    }
    fn PostMoveItem(
        &self,
        _: u32,
        _: Ref<IShellItem>,
        _: Ref<IShellItem>,
        _: &PCWSTR,
        _: HRESULT,
        _: Ref<IShellItem>,
    ) -> Result<()> {
        Err(E_ABORT.into())
    }
    fn PreCopyItem(
        &self,
        _: u32,
        _: Ref<IShellItem>,
        _: Ref<IShellItem>,
        _: &PCWSTR,
    ) -> Result<()> {
        Err(E_ABORT.into())
    }
    fn PostCopyItem(
        &self,
        _: u32,
        _: Ref<IShellItem>,
        _: Ref<IShellItem>,
        _: &PCWSTR,
        _: HRESULT,
        _: Ref<IShellItem>,
    ) -> Result<()> {
        Err(E_ABORT.into())
    }
    fn PreNewItem(&self, _: u32, _: Ref<IShellItem>, _: &PCWSTR) -> Result<()> {
        Err(E_ABORT.into())
    }
    fn PostNewItem(
        &self,
        _: u32,
        _: Ref<IShellItem>,
        _: &PCWSTR,
        _: &PCWSTR,
        _: u32,
        _: HRESULT,
        _: Ref<IShellItem>,
    ) -> Result<()> {
        Err(E_ABORT.into())
    }
    fn UpdateProgress(&self, _: u32, _: u32) -> Result<()> {
        Ok(())
    }
    fn ResetTimer(&self) -> Result<()> {
        Ok(())
    }
    fn PauseTimer(&self) -> Result<()> {
        Ok(())
    }
    fn ResumeTimer(&self) -> Result<()> {
        Ok(())
    }
}

fn transferred(hr: HRESULT, has_item: bool) -> bool {
    (hr == S_OK || hr == COPYENGINE_S_DONT_PROCESS_CHILDREN) && has_item
}

unsafe fn handoff(path: PCWSTR, id: Info, quiet: bool) -> Result<bool> {
    let src: IShellItem = SHCreateItemFromParsingName(path, None)?;
    if quiet {
        let parent = src.GetParent()?;
        let transfer: ITransferSource = parent.BindToHandler(None, &BHID_Transfer)?;
        let bin: IShellItem =
            SHGetKnownFolderItem(&FOLDERID_RecycleBinFolder, KF_FLAG_DEFAULT, None)?;
        if !same_item(&src, &id) || !identity(path, &id) {
            return Ok(false);
        }
        // Call the ABI directly: the projected Result loses the exact success code.
        let mut raw = std::ptr::null_mut();
        let hr = (transfer.vtable().RecycleItem)(
            transfer.as_raw(),
            src.as_raw(),
            bin.as_raw(),
            TSF_NORMAL.0 as u32,
            &mut raw,
        );
        if !raw.is_null() {
            drop(IShellItem::from_raw(raw));
        }
        return Ok(transferred(hr, !raw.is_null()));
    }
    let op: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_INPROC_SERVER)?;
    let accepted = Arc::new(AtomicBool::new(false));
    let guard: IFileOperationProgressSink = Guard {
        id,
        accepted: accepted.clone(),
    }
    .into();
    op.SetOperationFlags(
        FOFX_RECYCLEONDELETE | FOF_ALLOWUNDO | FOF_NOERRORUI | FOF_SILENT | FOFX_EARLYFAILURE,
    )?;
    op.DeleteItem(&src, &guard)?;
    op.PerformOperations()?;
    Ok(!op.GetAnyOperationsAborted()?.as_bool() && accepted.load(Ordering::Acquire))
}

/// Returns only the Shell handoff status. The caller must still verify source
/// absence and, for unattended transfers, check the bin receipt via its lease.
/// # Safety
/// Same inputs as same_archive. Caller must already hold verified output and
/// source leases, check consent, and call from an STA-compatible thread.
#[no_mangle]
pub unsafe extern "C" fn recycle_local(path: *const u16, original: *const u32, quiet: i32) -> i32 {
    if same_archive(path, original) != 1 {
        return 0;
    }
    if CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_err() {
        return 0;
    }
    let ok = handoff(PCWSTR(path), *original.cast::<Info>(), quiet != 0).unwrap_or(false);
    CoUninitialize();
    ok as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn receipt_requires_explicit_success_and_item() {
        assert!(transferred(S_OK, true));
        assert!(transferred(COPYENGINE_S_DONT_PROCESS_CHILDREN, true));
        assert!(!transferred(COPYENGINE_S_DONT_PROCESS_CHILDREN, false));
        assert!(!transferred(S_OK, false));
        assert!(!transferred(HRESULT(1), true));
        assert!(!transferred(E_ABORT, true));
    }
}
