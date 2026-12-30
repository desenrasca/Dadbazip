# ローカルビルド / Local build

新規の短いローカル作業フォルダを使います。既存版の上に展開・ビルドしないでください。Windows 11 x64、.NET Framework 4.8、VS 2022 C++ Build Tools x64、Windows SDK、Rust MSVC安定版を想定しています。Python 3.9以降は試験用です。

Use a fresh short trusted directory, never an installed copy. Use Windows 11 x64, .NET Framework 4.8, Visual Studio 2022 C++ Build Tools, Windows SDK and stable x86_64-pc-windows-msvc Rust. No Cargo packages are needed. Python 3.9+ is optional for smoke tests.

[7-Zip 26.07](https://github.com/ip7z/7zip/releases/tag/26.07) の公式ソースの C と CPP を `sdk/C` と `sdk/CPP` に置きます。公式x64版の `7z.dll` を `bin/7z.dll` に置きます。どちらもこのリポジトリに含めません。[取得先と照合値](NOTICES.md)を確認し、x64 Native Tools Command Prompt for VS 2022 で次を実行してください。

Copy the original C and CPP directories from the official 7-Zip 26.07 source into `sdk/C` and `sdk/CPP`. Put the matching x64 `7z.dll` in `bin`. Check the [official links and hashes](NOTICES.md) before building. The build does not fetch dependencies. Run in the x64 Native Tools Command Prompt for VS 2022.

```bat
certutil -hashfile bin\7z.dll SHA256
build.cmd
bin\Dadbazip.Cli.exe --help
py -3 cli_test.py bin
```

照合値 / Reviewed decoder SHA-256

```text
AA5C209FE2EB088DC13532FA81B0C8E5D3837343A67688C9E5FF00B640E130D2
```

不一致時は配布元と変更理由を確認してください。修正した互換ライブラリを使う場合は対応するヘッダーを更新し、確認したDLLのSHA-256を `Ui.cs` の `CheckDecoder` に反映して再ビルドしてください。

To use a modified compatible library, inspect it, update its headers as needed, calculate the new DLL SHA-256, change the single pin in `Ui.cs` (`CheckDecoder`) and rebuild both executables and the native bridge. Keep the check enabled. Smoke tests run copies with synthetic ZIPs and do not change Explorer registration. Only test a trusted build.

必要な4ファイル / Keep these together in a fresh bin folder

- Dadbazip.exe
- Dadbazip.Cli.exe
- HirakuCore.dll
- 7z.dll

## Windows 11 メニュー / Menu

同じビルドで `Menu.cpp` から `DadbazipMenu.dll`、アイコンから `Logo.png` を生成し、開発用の `AppxManifest.xml` をコピーします。既存版と登録識別子を共有するため、別のコピーが登録済みの場合は登録を重ねず、旧版のファイルと混ぜないでください。ビルドは登録・インストールを行いません。

The build also produces the optional Windows 11 menu DLL (C++17, Windows SDK, WRL, system BCrypt), generates Logo.png from the project icon and copies an unsigned development manifest. Avoid duplicate registration and never mix files from different versions. The developer manifest shares the existing package name and CLSID. It grants no signing identity. Building performs no registration or deployment. Run in a local trusted directory with Windows PowerShell available.

The COM extension reads a single UTF-8 settings snapshot (up to 1 MiB and 4,096 destinations) per enumeration, checks per-user ownership on invocation and starts the adjacent GUI. It does not resolve folders or decrypt secrets on menu open. Unreadable or oversized settings hide direct choices. The internal GUI switches `--target-id` and `--more-targets` include a change-detection tag. For scripts use the CLI contract in [CLI.md](CLI.md).

## ごみ箱判定の契約試験 / Recycle contract

ビルド後、同じ x64 開発者プロンプトで次を実行します。実ごみ箱は操作しません。試験用コードはビルド製品に含めません。

```bat
py -3 recycle_contract.py
```

This optional test builds a private harness in a temporary folder. It compiles the actual native Shell result predicate, simulates the OS handoff and receipt observations and checks the managed JSON and process exit code. Even simulated successful transfers keep the synthetic input. It does not test a real Shell transfer or restore.
