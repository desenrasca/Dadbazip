#![windows_subsystem = "windows"]
use dadba_gui::{alert, pick, Hooks, Mode};
use dadbazip::{settings::*, *};
use std::{
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};
fn extract(
    file: &Path,
    dst: Option<&Path>,
    expected: Option<Stamp>,
    recycle: bool,
    cancel: &AtomicBool,
    ask: Ask,
) -> dadba_gui::Outcome {
    let dst = dst.or_else(|| file.parent()).unwrap_or(Path::new(""));
    let r = Request {
        file,
        dst,
        expected,
        recycle,
        saved: true,
        cancel,
        ask: Some(ask),
    }
    .run();
    let mut code = r.code;
    let msg = match r.warning {
        Some("password_save_failed") => {
            "解凍済みです。パスワードを保存できず、元の圧縮ファイルを残しました。"
        }
        Some("recycle_unconfirmed") => "解凍済みです。元の圧縮ファイルの場所とごみ箱を確認してください。",
        Some("verification_failed") => {
            "出力または設定の再確認が必要です。元の圧縮ファイルの移動と後続処理を見送りました。"
        }
        Some(_) => "解凍済みです。元の圧縮ファイルはそのままです。",
        None => match code {
            0 if r.recycled => "元の圧縮ファイルをごみ箱に移動しました。",
            0 => "",
            1 => "破損または非対応の形式です。",
            2 => "パスワードが一致しないか、圧縮ファイルが破損しています。",
            3 => "パスまたは容量の安全制限を確認してください。",
            4 => "解凍エンジンのエラーです。",
            5 => "容量・権限・同名ファイルを確認してください。",
            6 => "中止しました。元の圧縮ファイルを残しました。",
            8 => "設定が変わりました。選び直してください。",
            9 => "待機中の圧縮ファイルを確認できません。開き直してください。",
            _ => "処理結果を確認してください。",
        },
    };
    if r.warning.is_some() {
        code = 8
    }
    let message = if r.code == 7 {
        format!("{}\n復号済みファイルが残っている可能性があります。元の圧縮ファイルを保持し後続を停止しました。\n作業フォルダー\n{}",if r.out.is_some(){"解凍済みです。上記の確定結果を確認してください。"}else{"解凍は完了していません。"},r.stage.as_deref().unwrap_or(Path::new("")).display())
    } else {
        msg.to_string()
    };
    dadba_gui::Outcome {
        code,
        output: r.out,
        message,
    }
}
fn reveal(files: &[PathBuf]) {
    let Some(first) = files.first() else { return };
    let p = if files.len() == 1 {
        first.as_path()
    } else {
        let Some(p) = first.parent() else { return };
        if !files.iter().all(|x| x.parent() == Some(p)) {
            return;
        }
        p
    };
    let mut w = [0u16; 260];
    let n = unsafe { GetWindowsDirectoryW(w.as_mut_ptr(), 260) };
    if n < 3
        || n >= 260
        || !local(p)
        || !p.is_dir()
        || std::process::Command::new(
            Path::new(&String::from_utf16_lossy(&w[..n as usize])).join("explorer.exe"),
        )
        .arg(p)
        .spawn()
        .is_err()
    {
        alert("解凍済みですが、展開先を開けませんでした。")
    }
}
#[link(name = "kernel32")]
extern "system" {
    fn GetWindowsDirectoryW(buf: *mut u16, size: u32) -> u32;
}
fn files(args: &[String]) -> Option<Vec<dadba_gui::OpenInput>> {
    let mut files = vec![];
    for s in args {
        if s.starts_with(['-', '/']) || s.is_empty() || s.starts_with(r"\\") {
            return None;
        }
        let abs = std::path::absolute(s).ok()?;
        let seen = stamp(&abs)?;
        if !files.iter().any(|(p, _): &dadba_gui::OpenInput| {
            same_path(&p.to_string_lossy(), &abs.to_string_lossy())
        }) {
            files.push((abs, seen))
        }
    }
    (!files.is_empty()).then_some(files)
}
fn command(args: &[String], s: &Settings, config: &dadba_gui::Config) -> Option<Option<Mode>> {
    let Some(a) = args.first() else {
        return Some(Some(Mode::Normal));
    };
    let mode = match a.as_str() {
        "--here" => Mode::Quick(files(&args[1..])?, None),
        "--target-id" | "--more-targets" | "--saved" => {
            let first = match a.as_str() {
                "--target-id" => 3,
                "--more-targets" => 2,
                _ => 1,
            };
            let input = files(args.get(first..)?)?;
            let epoch = s.epoch()?;
            if !s.valid() || (first > 1 && args[first - 1] != epoch) {
                return None;
            }
            let folders = &config.folders;
            let index = if first == 3 {
                let mut m = folders
                    .iter()
                    .enumerate()
                    .filter_map(|(i, (_, p))| (id(p.to_str()?)? == args[1]).then_some(i));
                let i = m.next()?;
                if i >= 5 || m.next().is_some() {
                    return None;
                }
                i
            } else {
                let start = if first == 2 { 5 } else { 0 };
                if folders.len() <= start {
                    return None;
                }
                if first == 1 && folders.len() == 1 {
                    0
                } else {
                    let Some(i) = pick(&folders[start..]) else {
                        return Some(None);
                    };
                    i + start
                }
            };
            let dir = &folders.get(index)?.1;
            if folders
                .iter()
                .filter(|(_, x)| same_path(&x.to_string_lossy(), &dir.to_string_lossy()))
                .count()
                != 1
                || !local(dir)
                || !dir.is_dir()
            {
                return None;
            }
            MENU.set(epoch).ok()?;
            if !unchanged(&current()?) {
                return None;
            }
            Mode::Quick(input, Some(dir.clone()))
        }
        "--open" => Mode::Pending(files(&args[1..])?),
        _ => Mode::Pending(files(args)?),
    };
    Some(Some(mode))
}
fn start() -> Option<i32> {
    if !harden() {
        return None;
    }
    let _decoder = decoder()?;
    let s = load()?;
    if !s.valid() {
        return None;
    }
    let cfg = s.gui();
    let args = std::env::args_os()
        .skip(1)
        .map(|x| x.into_string().ok())
        .collect::<Option<Vec<_>>>()?;
    let Some(mode) = command(&args, &s, &cfg)? else {
        return Some(0);
    };
    let hooks = Hooks {
        stamp,
        extract,
        progress,
        save,
        forget,
        reveal,
        refresh,
        is_current: || current().is_some_and(|s| unchanged(&s)),
        reload: || Some(snapshot()?.gui()),
    };
    Some(dadba_gui::run(mode, cfg, hooks))
}
fn main() {
    let rc = start().unwrap_or_else(|| {
        alert("解凍を開始できません。圧縮ファイル、登録先、設定、7z.dll を確認してください。");
        3
    });
    std::process::exit(rc)
}
