# Dadbazip

**English** · [日本語](README.ja.md)

Dadbazip extracts ZIP, 7z and RAR files on Windows 11 x64. It has a Japanese desktop interface and a noninteractive CLI for scripts and AI tools. It runs on demand, with no ads or background service.

**Source only · Visual 07 · 0.7.0-rust.2**

[Build from source](BUILD.md) using Rust and the separate 7-Zip 26.07 x64 decoder. This repository provides no installer or executable download. The version resources and CLI help retain their preview labels.

## Choose when to extract

| Action | Result |
|---|---|
| Open archives with Dadbazip or pass their paths to `Dadbazip.exe` | The files wait in the queue. Choose a destination and click **解凍する** (Extract). |
| Drop archives on an empty window or use Ctrl+O with no pending files | Extraction starts immediately. |
| Drop more archives while files are waiting | The new files join the queue. Delete removes a selected row. Esc clears the queue. |
| Choose **ここに解凍** (Extract here) or a saved folder in the Explorer menu | Extraction starts immediately. This requires [separate shell integration](menu/README.md). |

Choose **同じ場所** for the folder containing each archive, **場所を指定** to browse, or **登録先** for a saved folder. Drop a folder on **登録先** or add it in settings. The gear opens settings (Ctrl+,). The question mark opens help (F1).

Dadbazip avoids an extra folder when the archive already has a single top-level folder. It numbers conflicting output names. By default it opens the result and keeps the original.

## Automate an extraction

In PowerShell, start in the built `stage` directory with a test `sample.zip` and an existing `out` directory. These commands keep the original.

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

## Build and history

The GUI, CLI, extraction safeguards, decoder bridge and Explorer extension are written in Rust. The external C++ decoder is loaded from `7z.dll`. [Build and tests](BUILD.md) · [MIT license](LICENSE) · [Dependencies and redistribution terms](NOTICES.md)

[Watch the older RC3 tour](https://github.com/desenrasca/Dadbazip/releases/download/tutorial-0.7.0-rc.3/Dadbazip-0.7.0-rc.3-EN.mp4) · 60 seconds, Japanese UI with English captions. The video shows the [previous implementation](https://github.com/desenrasca/Dadbazip/tree/63d13090e90ea6a6b34191de3381e759800ac918). The title bar and opening behavior have changed.
