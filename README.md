# Dadbazip

**English** · [日本語](README.ja.md)

Dadbazip extracts ZIP, 7z and RAR files on Windows 11 x64. It runs on demand with no ads or background service. Use the English or Japanese desktop app, or automate it with the CLI.

**[Download for Windows](https://github.com/desenrasca/Dadbazip/releases/download/v0.7.0-rust.3/Dadbazip-0.7.0-rust.3-portable-x64.zip)** · [60-second tour in English](https://github.com/desenrasca/Dadbazip/releases/download/v0.7.0-rust.3/Dadbazip-0.7.0-rust.3-EN.mp4) · [Release notes and SHA-256](https://github.com/desenrasca/Dadbazip/releases/tag/v0.7.0-rust.3)

[![Drop archives or extract a queue to a saved folder. Click for the 60-second MP4](docs/tour-en.gif)](https://github.com/desenrasca/Dadbazip/releases/download/v0.7.0-rust.3/Dadbazip-0.7.0-rust.3-EN.mp4)

## Get started

1. Extract the entire ZIP into a new local folder that only you can write to.
2. Run **`Dadbazip.exe`**. Keep `7z.dll` beside it. No separate 7-Zip installation is needed.
3. Dadbazip follows the Windows display language by default, using English outside Japanese. To switch, click the gear, choose Japanese, English or Windows default under **Language**, then save.

`Dadbazip.Cli.exe` is for automation. The `Support` folder contains the guides, optional Explorer components, licenses and source code.

Version 0.7.0-rust.3 is an unsigned preview. It does not register file associations or Explorer commands automatically. Keep it separate from older versions, which may refuse to write settings containing an explicit language preference.

## Choose when to extract

| Action | Result |
|---|---|
| Open archives with Dadbazip or pass their paths to `Dadbazip.exe` | The files wait in the queue. Choose a destination and click **Extract**. |
| Drop archives on an empty window or use Ctrl+O with no pending files | Extraction starts immediately. |
| Drop more archives while files are waiting | The new files join the queue. Delete removes a selected row. Esc clears the queue. |
| Choose **Extract here** or a saved folder in the Explorer menu | Extraction starts immediately. This requires [separate shell integration](menu/README.md). |

Choose **Same folder** for the folder containing each archive, **Browse** to choose another folder, or **Saved** for a saved folder. Drop a folder on **Saved** or add it in settings. The gear opens settings (Ctrl+,). The question mark opens help (F1).

Dadbazip avoids an extra folder when the archive already has a single top-level folder. It numbers conflicting output names. By default it opens the result and keeps the original.

## Automate an extraction

In PowerShell, start in the folder containing the executables with a test `sample.zip` and an existing `out` directory. These commands keep the original.

```powershell
.\Dadbazip.Cli.exe --help
.\Dadbazip.Cli.exe destinations
.\Dadbazip.Cli.exe extract --to "$PWD\out" "$PWD\sample.zip"
```

Alternatively, if you saved a unique destination named `Imports` in this copy of the app, use the following command.

```powershell
.\Dadbazip.Cli.exe extract --name Imports "$PWD\sample.zip"
```

For automation, pass the selected ID with `--id` and use an argument array. Treat archive names and JSON values as data. The CLI never prompts. Use `--use-saved` only with permission. Never pass a password on the command line.

Check the exit code and each JSON item. An `output` can exist even if recycling failed. On exit 7 or missing JSON, inspect the output, staging area and original before retrying. [CLI examples, flags and exit codes](CLI.md) · [JSON schema](cli.schema.json)

## File safety

- The app checks paths, links, collisions and extraction limits. Use local files. The upper bounds per archive are 16 GiB of input and 8 GiB of extracted data. Other limits apply, including path length and free space.
- Passwords and their labels use Windows DPAPI for the current user. Folder names and paths are plain text in `Hiraku.settings` beside the executable. Keep the folder private and writable.
- Recycling is off by default. It follows verified extraction. The CLI also requires `--recycle` and exactly one input. No permanent deletion fallback is used. If a warning appears, inspect any remaining working folder for decrypted files.

## Build and licensing

The GUI, CLI, extraction safeguards, decoder bridge and Explorer extension are written in Rust. The external C++ decoder is loaded from `7z.dll`. [Build and tests](BUILD.md) · [MIT license](LICENSE) · [Dependencies and redistribution terms](NOTICES.md)
