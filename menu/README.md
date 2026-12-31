# Dadbazip Explorer menu · 0.7.0-rust.3

This Rust DLL implements the Windows 11 x64 Explorer submenu. The extension follows the saved language or the Windows display language. The portable ZIP does not register this menu.

## Build and tests

Use the source root and offline build instructions in [build guide](../BUILD.md). In a matching x64 Native Tools Command Prompt run `cargo test --manifest-path menu/Cargo.toml --release --offline --locked --lib -- --test-threads=1` for unit coverage of title rendering, command construction, owner checks and epoch vectors. The private integration harness and registry fixtures are excluded.

## Packaging contract

The [development manifest](AppxManifest.xml.reference) is a reference only. Its package identity and CLSID overlap with the installed menu. Do not register this manifest over an installed package. Windows 11 x64 uses a desktop4 fileExplorerContextMenus extension with desktop5 verbs for .zip, .7z and .rar and a COM STA surrogate (CLSID 7074775A-B191-4874-91A7-A13FB3F806E2). The DLL has no registration exports. Any future signed package must include the adjacent trusted Dadbazip.exe, its runtime files, the DLL and Logo.png in a protected deployment directory. Review the writable settings location for packaged deployments. Package signing, user consent and owner-key provisioning remain separate tasks.

The dispatcher checks each selected extension against the existing, matching per-user HirakuTrial26Here or HirakuTrial26Saved Owner. It reads no archive or destination contents during enumeration. It takes a bounded local Hiraku.settings snapshot (1 MiB limit), does not decrypt credentials and clears the raw input buffer. Invalid UTF-8 in a path row suppresses saved destinations. First five targets appear directly, additional ones are selected in the receiving app.

```text
"Dadbazip.exe" --here "archive" ...
"Dadbazip.exe" --target-id ID EPOCH "archive" ...
"Dadbazip.exe" --more-targets EPOCH "archive" ...
```

CreateProcessW uses the absolute adjacent program and absolute shell file paths without a command interpreter. Up to 1,024 items, at most 32,767 UTF-16 units including the terminating NUL. ID and EPOCH are lowercase hexadecimal of the first 16 SHA-256 bytes. ID input is UTF-8 `Dadbazip/1\n` followed by the raw path before the first vertical bar. EPOCH input is `Dadbazip/menu/1\n`, the recycle bit plus LF, the open bit plus LF, then every raw Path= payload plus LF, in order. Neither is authentication. The receiving app must verify the current epoch, target membership, collisions, file types, local paths, archive safety and source retention independently.

## Third-party review

Cargo.lock pins 15 dependencies. windows and windows-core 0.62.2 and related packages use MIT OR Apache-2.0. unicode-ident also requires Unicode-3.0. See [NOTICES](../NOTICES.md) and [notices](../notices/) for the MIT selection and Unicode terms from the cached crates. Review standard-library and MSVC runtime notices separately before any binary redistribution.

- https://learn.microsoft.com/windows/win32/api/shobjidl_core/nn-shobjidl_core-iexplorercommand
- https://learn.microsoft.com/windows/win32/api/shobjidl_core/nn-shobjidl_core-ienumexplorercommand
- https://learn.microsoft.com/windows/apps/desktop/modernize/integrate-packaged-app-with-file-explorer
- https://learn.microsoft.com/uwp/schemas/appxpackage/uapmanifestschema/element-desktop4-fileexplorercontextmenus
