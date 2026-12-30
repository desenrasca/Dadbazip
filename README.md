# Dadbazip

[日本語](#日本語) · [English](#english)

## 日本語

**ZIP・7z・RAR を解凍する、Windows 11 x64 用の軽量アプリです。**

複数の書庫をまとめてドロップしたり、右クリックでいつものフォルダーに解凍したりできます。

広告はなく、常駐もしません。

> **0.7.0-rc.3 はソースコードのみの公開です。**
> 実行ファイルはまだ配布していません。初めて使う方は [ビルド手順](BUILD.md) をご覧ください。

### アプリで解凍する

1. `bin` フォルダーの `Dadbazip.exe` を開きます。
2. **書庫と同じ場所**、**場所を指定**、**登録先** のいずれかを選びます。
3. 書庫をドロップするか、**Ctrl + O** で選びます。すぐに解凍が始まります。

解凍が終わると、展開先が開きます。**元の書庫は残ります。**
どちらの動作も設定で変更できます。

同名のフォルダーがある場合は、上書きせずに連番を付けます。

処理を中止するには **Esc**、選択した結果の詳細を見るには **Enter** を押します。

### 右クリックで解凍する

- **すぐに登録する**　フォルダーをアプリの「登録先」にドロップします。
- **名前を付けて登録する**　「設定 → 追加…」でフォルダーと名前を指定し、「保存」を押します。

Windows 11 のメニュー連携を有効にすると、エクスプローラーで書庫を右クリックして **Dadbazip** から展開先を選べます。

- **ここに解凍** — 書庫と同じ場所に解凍します。
- **登録先の名前** — 設定の上から5件まで直接選べます。
- **その他の登録先…** — 6件目以降があるときに表示されます。

ビルドだけでは右クリックメニューに登録されません。連携の条件は [ビルド手順](BUILD.md) にあります。

### CLI で解凍する

AI やスクリプトからは `Dadbazip.Cli.exe` を使います。

入力画面やエクスプローラーは開きません。既定では保存済みパスワードを使わず、元の書庫を残します。

PowerShell で `bin` フォルダーに移動し、ヘルプと登録先の一覧を確認します。

```powershell
.\Dadbazip.Cli.exe --help
.\Dadbazip.Cli.exe destinations
```

次の例では、`bin` に置いた試験用の `sample.zip` を **Imports** に解凍します。

一覧に **Imports** が1件だけあり、意図した展開先であることを確認してから実行してください。

```powershell
$src = Join-Path $PWD.Path 'sample.zip'
.\Dadbazip.Cli.exe extract --name Imports $src
$code = $LASTEXITCODE
```

ヘルプ以外の応答は JSON です。終了コードと書庫ごとの結果を確認してください。

| 確認する値 | 読み方 |
| --- | --- |
| `output` | 値があれば展開済みです。既定では展開先からの相対名です。 |
| `recycled` | `true` は原本のごみ箱への移動を確認できたことを示します。`false` だけでは原本が残っているか判断できません。 |
| `staging` | 値があれば作業フォルダーを確認してください。復号済みのファイルが残っている場合があります。 |

**終了コードが 7 のときは、自動でやり直さないでください。**

解凍が成功していても、後処理で警告が出ることがあります。
展開先、作業フォルダー、原本、ごみ箱を確認してください。

[CLI の使い方と終了コード一覧](CLI.md) · [JSON の仕様](cli.schema.json)

### ビルドとライセンス

[ビルド手順](BUILD.md) に従い、既存のアプリとは別のフォルダーで作業してください。

- VS 2022 C++ Build Tools、Windows SDK、.NET Framework 4.8、Rust（MSVC x64）を使います。
- 7-Zip 26.07 のソースと x64 版の `7z.dll` は別途必要です。[公式の入手先と SHA-256](NOTICES.md) を確認してください。
- Dadbazip の自作部分は [MIT ライセンス](LICENSE) です。依存ソフトウェアには [各提供元の条件](NOTICES.md) が適用されます。

### 安全に使うために

- 展開先には固定ローカルドライブ上の既存フォルダーを選んでください。書庫1件の上限は入力 16 GiB、展開 8 GiB です。
- 分割書庫、自己解凍形式、リンクを含む書庫には対応していません。ウイルス検査は行いません。
- 保存したパスワードとそのラベルは Windows の DPAPI で保護します。登録先の名前とパスは平文なので、`Hiraku.settings` は共有しないでください。
- 同期中の場所など、別の処理が原本を変更する可能性がある場合は、ごみ箱への移動をオフにしてください。

---

## English

[日本語に戻る](#日本語)

**Dadbazip extracts ZIP, 7z and RAR archives on Windows 11 x64.**

Drop several archives at once or choose a saved folder from the right-click menu.

The app has a Japanese interface, no ads and no background service.

> **0.7.0-rc.3 is a source-only release candidate.**
> Prebuilt executables are not available yet. Start with the [build instructions](BUILD.md).

### Extract in the app

1. Open `Dadbazip.exe` in the `bin` folder.
2. Choose **書庫と同じ場所** (beside the archive), **場所を指定** (choose a folder) or **登録先** (saved folder).
3. Drop archives onto the window or select them with **Ctrl + O**. Extraction starts immediately.

By default, the app opens the output folder and **keeps the original archives**. You can change both settings.

If the folder name is taken, Dadbazip adds a number to avoid overwriting existing files.

Press **Esc** to cancel or **Enter** to inspect a selected result.

### Extract from File Explorer

- **Quick save** — Drop a folder onto **登録先**.
- **Save with a name** — Choose **設定 → 追加…** (Settings → Add), pick a folder, enter a label and click **保存** (Save).

With Windows 11 shell integration enabled, right-click an archive and choose **Dadbazip**.

- **ここに解凍** extracts beside the archive.
- **Saved folder names** give direct access to the first five destinations in Settings.
- **その他の登録先…** lists any remaining destinations.

Building the app does not register the menu. See [BUILD.md](BUILD.md) for shell integration requirements.

### Extract from the command line

Use `Dadbazip.Cli.exe` for scripts and AI tools.

It never prompts or opens File Explorer. By default it keeps the original archive and does not try saved passwords.

In PowerShell, switch to the `bin` folder and check the help and saved destinations.

```powershell
.\Dadbazip.Cli.exe --help
.\Dadbazip.Cli.exe destinations
```

This example extracts a disposable `sample.zip` from `bin` to a saved folder named **Imports**.

Check that exactly one entry has this name and that it is the intended destination.

```powershell
$src = Join-Path $PWD.Path 'sample.zip'
.\Dadbazip.Cli.exe extract --name Imports $src
$code = $LASTEXITCODE
```

All commands except help return JSON. Check the exit code and each archive's result.

| Field | Meaning |
| --- | --- |
| `output` | A non-null value means the output was saved. The name is relative to the destination by default. |
| `recycled` | `true` confirms a move to the Recycle Bin. `false` alone does not prove the source is still present. |
| `staging` | A non-null value identifies a working folder to inspect. It may contain decrypted files. |

**Do not automatically retry on exit code 7.**

Extraction may have succeeded even if cleanup raised a warning.
Check the output, staging folder, original archive and Recycle Bin first.

[CLI examples and exit codes](CLI.md) · [JSON schema](cli.schema.json)

### Build and license

Follow [BUILD.md](BUILD.md) in a fresh directory away from any existing installation.

- Use VS 2022 C++ Build Tools, Windows SDK, .NET Framework 4.8 and Rust for MSVC x64.
- Obtain the 7-Zip 26.07 sources and x64 `7z.dll` separately. Check the [official downloads and SHA-256 hashes](NOTICES.md).
- The original Dadbazip code is available under the [MIT License](LICENSE). Dependencies retain their [own terms](NOTICES.md).

### Safety and limits

- Choose an existing folder on a fixed local drive. Each archive is limited to 16 GiB of input and an 8 GiB extraction budget.
- Split archives, self-extracting archives and links are unsupported. Integrity checks do not detect malware.
- Windows DPAPI protects saved passwords and their labels. Destination names and paths are plain text. Keep `Hiraku.settings` private.
- Leave recycling off if another process might change the source, for example in a synced folder.
