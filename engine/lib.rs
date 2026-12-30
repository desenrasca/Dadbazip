// RC4 callback ABI with additional staging and metadata checks.
extern crate dadba_bridge;
include!("core.rs");
/// # Safety
/// Pass only the pins returned by hiraku40, exactly once.
pub unsafe fn release(p: *mut std::ffi::c_void) {
    guard::release_output(p);
}
