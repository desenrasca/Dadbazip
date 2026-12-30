//! Windows x64 Rust bridge for Dadbazip. The caller owns the source handle,
//! decoder pin and output leases. This crate never reads settings or opens a UI.
#[cfg(not(all(windows, target_arch = "x86_64")))]
compile_error!("Dadbazip requires Windows x64.");

mod shell;
// Standalone unit tests have no host callbacks. The integrated harness links the full module.
#[cfg(not(test))]
mod archive;
#[cfg(not(test))]
pub use archive::decode;
pub use shell::{recycle_local, same_archive};
