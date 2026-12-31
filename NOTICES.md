# Dadbazip · 0.7.0-rust.3

Copyright (c) 2026 desenrasca. The [MIT license](LICENSE) covers the original code, documentation and geometric artwork. Third-party notices and software retain their own terms.

## Rust dependencies

| Cargo package | Locked version | Upstream license expression |
|---|---|---|
| [base64](https://crates.io/crates/base64/0.22.1) | 0.22.1 | MIT OR Apache-2.0 |
| [proc-macro2](https://crates.io/crates/proc-macro2/1.0.107) | 1.0.107 | MIT OR Apache-2.0 |
| [quote](https://crates.io/crates/quote/1.0.47) | 1.0.47 | MIT OR Apache-2.0 |
| [syn](https://crates.io/crates/syn/2.0.119) | 2.0.119 | MIT OR Apache-2.0 |
| [unicode-ident](https://crates.io/crates/unicode-ident/1.0.26) | 1.0.26 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| [windows](https://crates.io/crates/windows/0.62.2) | 0.62.2 | MIT OR Apache-2.0 |
| [windows-collections](https://crates.io/crates/windows-collections/0.3.2) | 0.3.2 | MIT OR Apache-2.0 |
| [windows-core](https://crates.io/crates/windows-core/0.62.2) | 0.62.2 | MIT OR Apache-2.0 |
| [windows-future](https://crates.io/crates/windows-future/0.3.2) | 0.3.2 | MIT OR Apache-2.0 |
| [windows-implement](https://crates.io/crates/windows-implement/0.60.2) | 0.60.2 | MIT OR Apache-2.0 |
| [windows-interface](https://crates.io/crates/windows-interface/0.59.3) | 0.59.3 | MIT OR Apache-2.0 |
| [windows-link](https://crates.io/crates/windows-link/0.2.1) | 0.2.1 | MIT OR Apache-2.0 |
| [windows-numerics](https://crates.io/crates/windows-numerics/0.3.1) | 0.3.1 | MIT OR Apache-2.0 |
| [windows-result](https://crates.io/crates/windows-result/0.4.1) | 0.4.1 | MIT OR Apache-2.0 |
| [windows-strings](https://crates.io/crates/windows-strings/0.5.1) | 0.5.1 | MIT OR Apache-2.0 |
| [windows-sys](https://crates.io/crates/windows-sys/0.61.2) | 0.61.2 | MIT OR Apache-2.0 |
| [windows-threading](https://crates.io/crates/windows-threading/0.2.1) | 0.2.1 | MIT OR Apache-2.0 |
| [zeroize](https://crates.io/crates/zeroize/1.9.0) | 1.9.0 | Apache-2.0 OR MIT |

The lockfiles record SHA-256 checksums for all registry packages. Their license texts are in notices. Where available, use the MIT option, together with the Unicode license for unicode-ident. Check the applicable upstream terms before distribution.

## External decoder

7-Zip 26.07 x64 © 1999–2026 Igor Pavlov and contributors. The Rust bridge dynamically loads the external C++ library 7z.dll. Preserve the [upstream license and BSD notices](notices/7-Zip-LICENSE.txt) and [LGPL 2.1](notices/LGPL-2.1.txt). The main license is LGPL 2.1 or later. Some parts also have the unRAR restriction or BSD 2- or 3-clause terms. Do not use restricted code to develop a RAR-compatible archiver. This repository contains no 7-Zip binary or SDK.

- [Upstream](https://www.7-zip.org/) · [Release 26.07](https://github.com/ip7z/7zip/releases/tag/26.07)
- [Official x64 archive](https://github.com/ip7z/7zip/releases/download/26.07/7z2607-x64.exe) · [corresponding sources](https://github.com/ip7z/7zip/releases/download/26.07/7z2607-src.tar.xz)
- Official 7z2607-x64.exe SHA-256 8E060D5A418D7F546BFE731676C8ECCF7955F529F17B15A33BF4059200C37E49
- Expected 7z.dll SHA-256 AA5C209FE2EB088DC13532FA81B0C8E5D3837343A67688C9E5FF00B640E130D2
- Reviewed 7z2607-src.tar.xz SHA-256 F1ED25ECC098873AFA6DE38EBC19C796920F43B28521CD93019A4141DA9BEBE7
- Rust 1.97.1 x86_64-pc-windows-msvc, [standard library and compiler notices](https://doc.rust-lang.org/copyright.html), [MSVC and Windows SDK terms](https://visualstudio.microsoft.com/license-terms/). This build links the MSVC runtime statically. The icon is the original project's geometric asset. No external fonts are shipped.

## Windows x64 release

The portable ZIP includes the unmodified 7-Zip 26.07 x64 decoder, its license texts and its complete matching upstream source archive in `source/7z2607-src.tar.xz`. It also contains the Dadbazip build sources in `source/Dadbazip-source.zip` and Rust standard library notices under `notices/rust`. No separate Visual Studio, SDK or runtime installer is distributed.

You may modify Dadbazip for your own use and reverse engineer it to debug those modifications. The app checks the decoder size and SHA-256 before loading it. To use a compatible modified library, rebuild the decoder with the upstream source and build files, replace the length and digest in `decoder()` in `app/src/lib.rs` with those of your build, copy your DLL into `stage` and rebuild Dadbazip using [BUILD.md](BUILD.md). The resulting executable can load that library. The security check does not limit the rights granted by the LGPL. Preserve all notices and source materials on redistribution.

配布ZIPには、未改変の7-Zip 26.07 x64のDLL、その対応ソースとライセンス、Dadbazipのビルド用ソース、Rust標準ライブラリの表記を収録しています。自分で使うための改変と、そのデバッグのためのリバースエンジニアリングが可能です。互換性のある改変版DLLを使うには、上記の手順でファイルサイズとSHA-256を更新し、Dadbazipを再ビルドしてください。再配布時は各ライセンスとソースの提供条件に従ってください。
