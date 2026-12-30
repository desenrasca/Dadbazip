# ライセンスと依存関係 / License and dependencies

Copyright (c) 2026 desenrasca

Dadbazip の自作コードと文書には [MIT ライセンス](LICENSE) が適用されます。依存ソフトウェアとその著作権表示・ライセンス文書には各提供元の条件が適用されます。

The original Dadbazip code and documentation are available under the [MIT License](LICENSE). Third-party software and its notices retain their respective terms.

## 7-Zip 26.07

Dadbazip loads 7z.dll dynamically through a C++ bridge. Copyright © 1999–2026 Igor Pavlov and other contributors. Obtain the decoder and headers separately. This repository does not contain 7-Zip binaries or its SDK. Preserve the full [license and BSD notices](notices/License.txt) and [LGPL text](notices/LGPL-2.1.txt). The terms include LGPL 2.1 or later, BSD 2- and 3-clause conditions and the unRAR restriction. Do not use restricted code to develop a RAR-compatible archiver.

7z.dll は動的に読み込みます。LGPL、BSD、unRARの使用制限を確認してください。バイナリ配布前には対応する正確なソース一式の提供、表示、改変版への差し替え・再リンク手順、改変やデバッグの権利を確認してください。リンクだけで十分とは判断していません。

Before distributing binaries, provide exact corresponding sources and required build materials, confirm modification, relinking and debugging rights and verify replacement with a compatible modified library. See [BUILD.md](BUILD.md), [upstream](https://www.7-zip.org/), [versioned source](https://github.com/ip7z/7zip/releases/tag/26.07) and [LGPL 2.1 sections 4–6](https://www.gnu.org/licenses/old-licenses/lgpl-2.1.html). Links alone are not a distribution compliance plan.

## その他 / Other components

- Check the exact Rust compiler's [copyright and third-party notices](https://doc.rust-lang.org/copyright.html) and include all applicable notices before binary distribution. The project uses the standard library and no third-party crates.
- Review redistribution terms for the statically linked MSVC runtime and Windows SDK. The app uses installed Windows APIs, system fonts and .NET Framework. No font files, framework installer or compiler are included.
- `IconMaker.cs` draws the icon with geometric primitives. The CLI smoke test generates synthetic content. No screenshots, real archives, stored settings, credentials or development history are in this repository.
- Rust標準ライブラリと同梱部分の表示、静的リンクしたMSVCランタイム、Windows SDKの条件を別途確認します。アイコンは同梱の生成コードで描画します。フォント、外部画像、スクリーンショット、試験書庫は含めません。

## メニュー / Windows 11 menu

メニュー拡張も同じ開発元のソースから構築します。Windows SDKのWRLヘッダーと静的MSVCランタイムの適用条件を確認してください。Logo.png は IconMaker.cs が描画したアイコンから取り出します。

Menu.cpp uses the Windows SDK and WRL, the statically linked MSVC runtime and Windows system libraries including BCrypt. No additional package or icon set is bundled. Logo.png comes from the generated icon. Check [Visual Studio redistribution terms](https://learn.microsoft.com/en-us/visualstudio/releases/2022/redistribution) for the exact toolchain and license used.

## 依存関係と対応ソース / Dependency and source inventory

These versions were used to build and test RC3. No third-party binaries, development kits or Rust crates are bundled in the source snapshot.

| Component / 構成 | Version used / 版 | Origin and source / 入手先 | Notices and scope / 条件 |
|---|---|---|---|
| 7-Zip decoder, C/CPP headers | 26.07 x64 | [Release](https://github.com/ip7z/7zip/releases/tag/26.07) · [source](https://github.com/ip7z/7zip/releases/download/26.07/7z2607-src.tar.xz) · [x64](https://github.com/ip7z/7zip/releases/download/26.07/7z2607-x64.exe) | 7z.dll is loaded dynamically and supplied separately. LGPL 2.1+, BSD 2/3 clauses, unRAR restriction. Keep the two notices under notices/ plus the source archive's DOC/License.txt when distributing the corresponding source. |
| Rust standard library and compiler-builtins | rustc 1.97.1, x86_64-pc-windows-msvc, LLVM 22.1.6 | [Rust sources at build revision](https://github.com/rust-lang/rust/tree/8bab26f4f68e0e26f0bb7960be334d5b520ea452) · [distributions](https://forge.rust-lang.org/infra/other-installation-methods.html) | Standard library linked into HirakuCore.dll. MIT or Apache-2.0 plus applicable third-party terms. Review the matching toolchain's share/doc/rust/COPYRIGHT-library.html and licenses. No Cargo dependencies. |
| Visual Studio 2022 Build Tools, C++ runtime | 17.14.37111.16, VC tools 14.44.35207, cl 19.44.35225 x64 | [Build Tools](https://visualstudio.microsoft.com/downloads/) · [terms](https://visualstudio.microsoft.com/license-terms/) · [redistribution list](https://aka.ms/vs/17/redist.txt) | Proprietary. Verify eligibility for linked /MT runtime code in both native DLLs. Toolchain and headers excluded. |
| Windows SDK including WRL | 10.0.22621.0 | [SDK archive](https://developer.microsoft.com/en-us/windows/downloads/sdk-archive/) · [redistribution](https://go.microsoft.com/fwlink/?LinkId=524842) | Check sdk_license.rtf and sdk_third_party_notices.rtf in the matching kit. Uses installed Windows COM, Shell, BCrypt, DPAPI and system fonts. No SDK files, system libraries or fonts redistributed. |
| .NET Framework, WinForms, C# | CLR file 4.8.10011.0, csc 14.8.10001.0 | [Framework downloads](https://dotnet.microsoft.com/download/dotnet-framework) · [reference source](https://referencesource.microsoft.com/) | Windows components under Microsoft terms. System installed. No framework or compiler distribution. |
| Windows PowerShell | 5.1.26100.10248 | [Windows PowerShell](https://learn.microsoft.com/powershell/scripting/windows-powershell/overview) | System tool used only to extract the generated logo during build. |
| Python (tests only) | CPython 3.11.4 | [Sources and release](https://www.python.org/downloads/release/python-3114/) · [license](https://docs.python.org/3.11/license.html) | PSF license and included notices. Public tests use the standard library only. No interpreter or modules distributed. |

### 照合と再ビルド / Verification and rebuild

1. 上記リリースから公式ソースと x64 版を個別に取得し、公式配布一覧と SHA-256 を照合します。ダウンロードやインストールは自動実行しません。Verify the assets independently against the release listing. A checksum does not provide an Authenticode signature.
2. ソース全体と法定表示を保存します。ビルドには C/CPP を取り出し、対応する x64 版の 7z.dll だけを使います。Follow [BUILD.md](BUILD.md). Preserve the complete exact archive for corresponding-source provision. The headers alone are insufficient.
3. Rust は上記リビジョンと同版のツールチェーンで標準ライブラリとリンク済み構成を確認します。Keep applicable upstream copyright and license notices. Verify Microsoft license terms for the specific installation and linked code separately. Only distribute material you have permission to distribute.

| Artifact | SHA-256 |
|---|---|
| 7z2607-src.tar.xz | F1ED25ECC098873AFA6DE38EBC19C796920F43B28521CD93019A4141DA9BEBE7 |
| 7z2607-x64.exe | 8E060D5A418D7F546BFE731676C8ECCF7955F529F17B15A33BF4059200C37E49 |
| 7z.dll | AA5C209FE2EB088DC13532FA81B0C8E5D3837343A67688C9E5FF00B640E130D2 |
