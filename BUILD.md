# Build Dadbazip on Windows 11 x64

[English guide](README.md) · [日本語の使い方](README.ja.md) · [Notices](NOTICES.md)

Use a new, short, local path without spaces. Keep the directory writable only by trusted users. Building writes to `stage`, `tmp`, `artifacts` and `app/Dadbazip.ico`. Do not build over an installation.

空白を含まない短いローカルパスに新規クローンを用意します。自分が管理できるフォルダーを使ってください。ビルド時には `stage` などにファイルを生成するため、使用中のアプリとは別の場所に置きます。

## 1. Tools / 開発環境

- Windows 11 x64, Windows PowerShell 5.1 and GDI+ for the original icon
- Visual Studio 2022 Build Tools, Desktop development with C++, MSVC x64 (tested with 14.44.35207), Windows SDK 10.0.22621.0 with `rc.exe`
- [Rust](https://rustup.rs/) 1.97.1, `x86_64-pc-windows-msvc`, including Cargo
- Python 3.11 for optional CLI tests

Start **x64 Native Tools Command Prompt for VS 2022** at the repository root. Confirm the toolchain and prepare both locked dependency sets. The two fetch commands need network access on a new machine. Cargo verifies crate checksums from each lockfile.

リポジトリ直下で **x64 Native Tools Command Prompt for VS 2022** を開きます。ツールを確認し、本体とメニュー拡張の依存を取得します。初回の取得にはインターネット接続が必要です。

```bat
rustc -Vv
where rc.exe
cargo fetch --locked
cargo fetch --locked --manifest-path menu\Cargo.toml
```

## 2. Decoder / 解凍用DLL

Get the [official 7-Zip 26.07 x64 installer](https://github.com/ip7z/7zip/releases/download/26.07/7z2607-x64.exe). With an existing trusted 7-Zip installation you can extract only the DLL without running the installer. Save the installer outside the checkout, e.g. in its parent directory. Check both SHA-256 values against [NOTICES.md](NOTICES.md) before continuing. A matching, already installed DLL also works. No SDK headers are needed.

[公式の7-Zip 26.07 x64版](https://github.com/ip7z/7zip/releases/tag/26.07)をクローンの親フォルダーに保存します。以下は導入済みの7-ZipでDLLだけを取り出す例です。取得したファイルとDLLのSHA256を[照合表](NOTICES.md)と比較し、一致した場合だけ次へ進みます。同じハッシュのDLLをすでに持っていれば、`stage` にコピーして使えます。

```bat
certutil -hashfile ..\7z2607-x64.exe SHA256
mkdir stage
"%ProgramFiles%\7-Zip\7z.exe" e ..\7z2607-x64.exe 7z.dll -ostage
certutil -hashfile stage\7z.dll SHA256
```

## 3. Build and test / ビルドとテスト

```bat
build.cmd
stage\Dadbazip.Cli.exe --help
py -3 cli_test.py stage
set "CARGO_TARGET_DIR=%CD%\artifacts"
cargo test --release --locked --offline --workspace -- --test-threads=1
cargo test --release --locked --offline --manifest-path menu\Cargo.toml --lib -- --test-threads=1
```

`build.cmd` runs offline. It recreates the icon and logo with [icons.ps1](icons.ps1) and builds the GUI, CLI and menu DLL. The Python test uses a temporary copy, disposable settings and generated ZIPs. Start `stage\Dadbazip.exe` to use the GUI. Keep the DLLs beside the executables. Building does not register shell commands or change file associations. See [menu integration](menu/README.md).

`build.cmd` はオフラインでアイコンとロゴを生成し、GUI・CLI・メニュー拡張をビルドします。Pythonの試験は一時コピー、試験用の設定とZIPだけを使います。`stage\Dadbazip.exe` から起動できます。DLLは実行ファイルと同じ場所に置いてください。ビルドだけで右クリックメニューや関連付けは登録されません。

Both Rust builds depend on their locked versions. Workspace feature selection, the compiler, linker, SDK and resource generation can affect executable hashes. The version string alone does not identify a build. Record the Git commit and toolchain when comparing builds.

同じ版表記でも、依存機能の選択、コンパイラー、リンカー、SDK、画像生成環境によってハッシュが変わることがあります。比較にはコミットと開発環境も記録してください。
