# Dadbazip

**English** · [日本語](README.ja.md)

**Dadbazip extracts ZIP, 7z and RAR archives on Windows 11 x64.**

Drop several archives at once or choose a saved folder from the right-click menu.

There are no ads or background services.

[Download the 60-second tour](https://github.com/desenrasca/Dadbazip/releases/download/tutorial-0.7.0-rc.3/Dadbazip-0.7.0-rc.3-EN.mp4) · MP4 · 1080p · Japanese interface with English captions

> **0.7.0-rc.3 is a source-only release candidate.**
> Prebuilt executables are not available yet. Start with the [build instructions](BUILD.md).

## Extract in the app

The controls are in Japanese. The steps below use English translations.

1. Open `Dadbazip.exe` in the `bin` folder.
2. Choose a destination. The three options from left to right are **Beside the archive**, **Choose a folder** and **Saved folder**.
3. Drop archives onto the window or select them with **Ctrl + O**. Extraction starts immediately.

By default, the app opens the output folder and **keeps the original archives**. You can change both settings.

If the folder name is taken, Dadbazip adds a number to avoid overwriting existing files.

Press **Esc** to cancel or **Enter** to inspect a selected result.

## Extract from File Explorer

- **Quick save** — Drop a folder onto the **Saved folder** card.
- **Save with a name** — Choose **Settings → Add**, pick a folder, enter a label and click **Save**.

With Windows 11 shell integration enabled, right-click an archive and choose **Dadbazip**.

- **Extract here** saves the files beside the archive.
- **Saved folder names** give direct access to the first five destinations in Settings.
- Choose **Other saved folders** to see the remaining destinations.

Building the app does not register the menu. See [BUILD.md](BUILD.md) for shell integration requirements.

## Extract from the command line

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

## Build and license

Follow [BUILD.md](BUILD.md) in a fresh directory away from any existing installation.

- Use VS 2022 C++ Build Tools, Windows SDK, .NET Framework 4.8 and Rust for MSVC x64.
- Obtain the 7-Zip 26.07 sources and x64 `7z.dll` separately. Check the [official downloads and SHA-256 hashes](NOTICES.md).
- The original Dadbazip code is available under the [MIT License](LICENSE). Dependencies retain their [own terms](NOTICES.md).

## Safety and limits

- Choose an existing folder on a fixed local drive. Each archive is limited to 16 GiB of input and an 8 GiB extraction budget.
- Split archives, self-extracting archives and links are unsupported. Integrity checks do not detect malware.
- Windows DPAPI protects saved passwords and their labels. Destination names and paths are plain text. Keep `Hiraku.settings` private.
- Leave recycling off if another process might change the source, for example in a synced folder.
