use dadbazip::{settings::*, *};
use std::{
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};
use windows_sys::Win32::System::Console::SetConsoleCtrlHandler;
static CANCEL: AtomicBool = AtomicBool::new(false);
unsafe extern "system" fn interrupt(x: u32) -> i32 {
    if x <= 1 {
        CANCEL.store(true, Ordering::Release);
        1
    } else {
        0
    }
}
const HELP: &str = "Dadbazip CLI 0.7.0-rust.2  |  Windows x64 (private preview)
  Dadbazip.Cli.exe destinations
  Dadbazip.Cli.exe extract (--to DIR | --name LABEL | --id ID)
      [--use-saved] [--full-path] [--recycle] ARCHIVE [ARCHIVE ...]
Absolute local paths only. DIR must exist. ZIP, 7z and RAR.
Commands return JSON (schema 1). Output names are relative to the destination
unless --full-path is set. Stop on first problem. Ctrl+C cancels.
--use-saved tries current-user DPAPI entries. No password arguments or prompts.
--recycle needs GUI consent too and exactly one input. Default: keep sources.
Exit 0 OK, 2 usage, 3 path/target, 4 archive, 5 password, 6 runtime,
7 inspect output/cleanup/recycle, 130 cancelled. See CLI.md.";
// Closed output schema. Emit ASCII, including UTF-16 surrogate pairs.
fn q(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.encode_utf16() {
        match c {
            34 => out.push_str("\\\""),
            92 => out.push_str("\\\\"),
            32..=126 => out.push(c as u8 as char),
            v => out.push_str(&format!("\\u{v:04x}")),
        }
    }
    out.push('"');
    out
}
fn nullable(v: Option<&str>) -> String {
    v.map(q).unwrap_or_else(|| "null".into())
}
fn show(p: Option<&Path>, full: bool) -> String {
    nullable(p.and_then(|p| {
        if full {
            p.to_str()
        } else {
            p.file_name()?.to_str()
        }
    }))
}
fn absolute(s: &str) -> bool {
    let a = s.as_bytes();
    a.len() >= 3
        && s.encode_utf16().count() < 260
        && a[0].is_ascii_alphabetic()
        && &a[1..3] == b":\\"
        && !s[2..].contains(':')
        && !s.contains('/')
        && !s.contains(r"\\")
        && !s.chars().any(char::is_control)
        && !s.split('\\').any(|s| s.ends_with(['.', ' ']))
}
fn label(s: &str) -> Option<&str> {
    let v = s.trim();
    (!v.is_empty()
        && v.encode_utf16().count() <= 128
        && !v.chars().any(|c| c.is_control() || "\\/:|".contains(c)))
    .then_some(v)
}
type Error = (i32, &'static str);
const USAGE: Error = (2, "usage");
const RUNTIME: Error = (6, "runtime_or_config");
fn status(code: i32) -> &'static str {
    match code {
        0 => "ok",
        130 => "cancelled",
        7 => "warning",
        _ => "error",
    }
}
fn error(r: &Outcome, recycle: bool) -> Result<(), Error> {
    Err(match r.code {
        0 if recycle && !r.recycled => (7, r.warning.unwrap_or("recycle_skipped")),
        0 => return Ok(()),
        1 => (4, "invalid_or_unsupported"),
        2 => (5, "password_required_or_invalid"),
        3 => (4, "unsafe_or_limit"),
        5 => (6, "io_or_collision"),
        6 => (130, "cancelled"),
        7 => (7, "inspect_staging"),
        8 | 9 => (6, "operation_failed"),
        _ => (6, "engine_error"),
    })
}
#[derive(Default)]
struct Reply {
    items: Option<Vec<String>>,
    destinations: Option<String>,
    partial: bool,
}
impl Reply {
    fn line(&self, err: Option<Error>) -> String {
        let code = err.map_or(0, |e| e.0);
        let state = if self.partial {
            "partial"
        } else {
            status(code)
        };
        let reason = nullable(err.map(|e| e.1));
        let list = self.destinations.as_deref().unwrap_or("null");
        let items = self
            .items
            .as_ref()
            .map_or_else(|| "null".to_owned(), |i| format!("[{}]", i.join(",")));
        format!(
            r#"{{"schema":1,"exitCode":{code},"status":"{state}","error":{reason},"destinations":{list},"items":{items}}}"#
        )
    }
    fn run(&mut self, args: &[String]) -> Result<(), Error> {
        if args == ["destinations"] {
            let cfg = load().ok_or(RUNTIME)?;
            let mut list = vec![];
            for s in &cfg.paths {
                let (p, name) = split(s);
                let hash = id(p).ok_or(RUNTIME)?;
                let name = nullable(label(name));
                list.push(format!(r#"{{"id":"{hash}","name":{name}}}"#))
            }
            self.destinations = Some(format!("[{}]", list.join(",")));
            return Ok(());
        }
        if args.first().map(String::as_str) != Some("extract") {
            return Err(USAGE);
        }
        let (mut saved, mut full, mut recycle) = (false, false, false);
        let mut mode = None;
        let mut files = vec![];
        let mut it = args[1..].iter().map(String::as_str);
        while let Some(a) = it.next() {
            if !a.starts_with('-') {
                files.push(a);
                continue;
            }
            if !files.is_empty() {
                return Err(USAGE);
            }
            match a {
                "--use-saved" if !saved => saved = true,
                "--full-path" if !full => full = true,
                "--recycle" if !recycle => recycle = true,
                "--to" | "--name" | "--id" if mode.is_none() => {
                    mode = Some((
                        a,
                        it.next()
                            .filter(|s| !s.trim().is_empty() && !s.starts_with("--"))
                            .ok_or(USAGE)?,
                    ))
                }
                _ => return Err(USAGE),
            }
        }
        let (kind, value) = mode.ok_or(USAGE)?;
        if files.is_empty() || files.len() > 128 || recycle && files.len() != 1 {
            return Err(USAGE);
        }
        let cfg = load().ok_or(RUNTIME)?;
        if recycle && !cfg.consent {
            return Err((3, "recycle_disabled"));
        }
        let mut dir = value;
        if kind != "--to" {
            let mut count = 0;
            for entry in &cfg.paths {
                let (p, name) = split(entry);
                if if kind == "--id" {
                    id(p).ok_or(RUNTIME)?.eq_ignore_ascii_case(value)
                } else {
                    label(name).is_some_and(|n| dadba_gui::ordinal(n, value))
                } {
                    count += 1;
                    dir = p
                }
            }
            if count != 1 {
                return Err((
                    3,
                    if count == 0 {
                        "target_not_found"
                    } else {
                        "ambiguous_target"
                    },
                ));
            }
        }
        let _decoder = decoder().ok_or(RUNTIME)?;
        let dst = Path::new(dir);
        if !absolute(dir) || !local(dst) || !dst.is_dir() {
            return Err((3, "invalid_target"));
        }
        let mut seen: Vec<&str> = Vec::new();
        let mut stamps = Vec::with_capacity(files.len());
        for &file in &files {
            let p = PathBuf::from(file);
            if !absolute(file) || !local(&p) || !p.is_file() {
                return Err((3, "invalid_source"));
            }
            if seen.iter().any(|other| same_path(other, file)) {
                return Err((3, "duplicate_source"));
            }
            seen.push(file);
            stamps.push(initial(&p).ok_or((3, "invalid_source"))?);
        }
        let items=self.items.insert((0..files.len()).map(|index|format!(r#"{{"index":{index},"status":"skipped","output":null,"error":null,"staging":null,"recycled":false}}"#)).collect());
        for (index, &file) in files.iter().enumerate() {
            let r = Request {
                file: Path::new(file),
                dst,
                expected: Some(stamps[index]),
                recycle,
                saved,
                cancel: &CANCEL,
                ask: None,
            }
            .run();
            let err = error(&r, recycle).err();
            let state = status(err.map_or(0, |e| e.0));
            let output = show(r.out.as_deref(), full);
            let staging = show(r.stage.as_deref(), full);
            let reason = nullable(err.map(|e| e.1));
            let recycled = r.recycled;
            items[index] = format!(
                r#"{{"index":{index},"status":"{state}","output":{output},"error":{reason},"staging":{staging},"recycled":{recycled}}}"#
            );
            if let Some(e) = err {
                self.partial = index != 0;
                return Err(e);
            }
        }
        Ok(())
    }
}
fn main() {
    let mut r = Reply::default();
    let args = std::env::args_os()
        .skip(1)
        .map(|a| a.into_string())
        .collect::<Result<Vec<_>, _>>();
    let err = if !harden() || unsafe { SetConsoleCtrlHandler(Some(interrupt), 1) } == 0 {
        Some(RUNTIME)
    } else if let Ok(args) = args {
        if args == ["--help"] {
            println!("{HELP}");
            return;
        }
        r.run(&args).err()
    } else {
        Some(USAGE)
    };
    let code = if writeln!(std::io::stdout().lock(), "{}", r.line(err)).is_err() {
        6
    } else {
        err.map_or(0, |x| x.0)
    };
    std::process::exit(code)
}
