use crate::{entry::Entry, program, wide};
use std::os::windows::ffi::OsStrExt;
use windows::core::{w, Result, PCWSTR, PWSTR};
use windows::Win32::{
    Foundation::{CloseHandle, E_ACCESSDENIED, E_INVALIDARG},
    Globalization::{CompareStringOrdinal, CSTR_EQUAL},
    System::{
        Com::CoTaskMemFree,
        Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_SZ},
        SystemServices::{SFGAO_FOLDER, SFGAO_STREAM},
        Threading::{CreateProcessW, PROCESS_CREATION_FLAGS, PROCESS_INFORMATION, STARTUPINFOW},
    },
    UI::Shell::{IShellItemArray, SIGDN_FILESYSPATH},
};

fn owned(ext: &str, saved: bool, exe: &[u16]) -> bool {
    let key = wide(&format!(
        r"Software\Classes\SystemFileAssociations\{}\shell\HirakuTrial26{}",
        ext,
        if saved { "Saved" } else { "Here" }
    ));
    let mut owner = [0u16; 1024];
    let mut size = std::mem::size_of_val(&owner) as u32;
    unsafe {
        let ret = RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(key.as_ptr()),
            w!("Owner"),
            RRF_RT_REG_SZ,
            None,
            Some(owner.as_mut_ptr().cast()),
            Some(&mut size),
        );
        ret.is_ok()
            && size as usize == exe.len() * 2
            && CompareStringOrdinal(&owner[..exe.len()], exe, true) == CSTR_EQUAL
    }
}

pub(crate) struct Launch {
    exe: Vec<u16>,
    cwd: Vec<u16>,
    command: Vec<u16>,
}

impl Launch {
    pub(crate) fn run(mut self) -> Result<()> {
        let startup = STARTUPINFOW {
            cb: std::mem::size_of::<STARTUPINFOW>() as u32,
            ..Default::default()
        };
        let mut p = PROCESS_INFORMATION::default();
        unsafe {
            CreateProcessW(
                PCWSTR(self.exe.as_ptr()),
                Some(PWSTR(self.command.as_mut_ptr())),
                None,
                None,
                false,
                PROCESS_CREATION_FLAGS(0),
                None,
                PCWSTR(self.cwd.as_ptr()),
                &startup,
                &mut p,
            )?;
            let _ = CloseHandle(p.hThread);
            let _ = CloseHandle(p.hProcess);
        }
        Ok(())
    }
}

// Delimiters and switches are fixed here. Archive paths come from IShellItem,
// never from the registry or from a destination caption.
fn make_plan(
    entry: &Entry,
    exe: Vec<u16>,
    n: u32,
    mut get: impl FnMut(u32) -> Result<(Vec<u16>, u32)>,
    mut check: impl FnMut(&str, bool, &[u16]) -> bool,
) -> Result<Launch> {
    if !(1..=1024).contains(&n) {
        return Err(E_INVALIDARG.into());
    }
    let mut command = vec![34];
    command.extend_from_slice(&exe[..exe.len() - 1]);
    command.extend([34, 32]);
    command.extend(entry.args.encode_utf16());
    let mut checked = 0;
    for i in 0..n {
        let (path, flags) = get(i)?;
        if flags & SFGAO_FOLDER.0 != 0 && flags & SFGAO_STREAM.0 == 0 {
            return Err(E_INVALIDARG.into());
        }
        if path.len() <= 3
            || path[0] > 127
            || !(path[0] as u8).is_ascii_alphabetic()
            || path[1] != 58
            || path[2] != 92
            || path.iter().any(|c| matches!(*c, 0 | 10 | 13 | 34))
        {
            return Err(E_INVALIDARG.into());
        }
        let ext = path.iter().rposition(|c| *c == 46).ok_or(E_INVALIDARG)?;
        let (bit, suffix) = match String::from_utf16_lossy(&path[ext..])
            .to_ascii_lowercase()
            .as_str()
        {
            ".zip" => (1, ".zip"),
            ".7z" => (2, ".7z"),
            ".rar" => (4, ".rar"),
            _ => return Err(E_INVALIDARG.into()),
        };
        if checked & bit == 0 {
            if !check(suffix, entry.kind >= 2, &exe) {
                return Err(E_ACCESSDENIED.into());
            }
            checked |= bit;
        }
        if command.len() + 3 + path.len() >= 32767 {
            return Err(E_INVALIDARG.into());
        }
        command.extend([32, 34]);
        command.extend(path);
        command.push(34);
    }
    command.push(0);
    let mut dir = exe.iter().rposition(|c| *c == 92).ok_or(E_INVALIDARG)?;
    if dir == 2 {
        dir += 1;
    }
    let mut cwd = exe[..dir].to_vec();
    cwd.push(0);
    Ok(Launch { exe, cwd, command })
}

pub(crate) fn plan(entry: &Entry, items: &IShellItemArray) -> Result<Launch> {
    let n = unsafe { items.GetCount()? };
    let exe = program()?.as_os_str().encode_wide().chain([0]).collect();
    make_plan(
        entry,
        exe,
        n,
        |i| unsafe {
            let item = items.GetItemAt(i)?;
            let name = item.GetDisplayName(SIGDN_FILESYSPATH)?;
            if name.is_null() {
                return Err(E_INVALIDARG.into());
            }
            let path = name.as_wide().to_vec();
            CoTaskMemFree(Some(name.as_ptr().cast()));
            Ok((path, item.GetAttributes(SFGAO_FOLDER | SFGAO_STREAM)?.0))
        },
        owned,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn menu(kind: u32) -> Entry {
        Entry {
            kind,
            title: String::new(),
            args: if kind == 1 {
                "--here"
            } else {
                "--target-id id epoch"
            }
            .into(),
        }
    }
    fn exe() -> Vec<u16> {
        wide(r"D:\app 1\Dadbazip.exe")
    }
    fn item(s: &str) -> Result<(Vec<u16>, u32)> {
        Ok((s.encode_utf16().collect(), 0))
    }
    fn decode(s: &[u16]) -> String {
        assert_eq!(s.last(), Some(&0));
        String::from_utf16(&s[..s.len() - 1]).unwrap()
    }
    #[test]
    fn exact_command_line_and_owners() {
        let mut seen = Vec::new();
        let names = [
            r"D:\旅行 & 💼.ZIP",
            r"C:\別　７.7z",
            r"E:\test.rar",
            r"E:\test2.zip",
        ];
        let plan = make_plan(
            &menu(2),
            exe(),
            4,
            |i| item(names[i as usize]),
            |ext, saved, p| {
                assert!(saved);
                assert_eq!(p, &exe());
                seen.push(ext.to_owned());
                true
            },
        )
        .unwrap();
        assert_eq!(seen, [".zip", ".7z", ".rar"]);
        assert_eq!(
            decode(&plan.command),
            r#""D:\app 1\Dadbazip.exe" --target-id id epoch "D:\旅行 & 💼.ZIP" "C:\別　７.7z" "E:\test.rar" "E:\test2.zip""#
        );
        assert_eq!(decode(&plan.cwd), r"D:\app 1");
    }
    #[test]
    fn here_stream_folder() {
        let plan = make_plan(
            &menu(1),
            exe(),
            1,
            |_| Ok((item(r"D:\a.zip")?.0, SFGAO_FOLDER.0 | SFGAO_STREAM.0)),
            |ext, saved, _| !saved && ext == ".zip",
        )
        .unwrap();
        assert_eq!(
            decode(&plan.command),
            r#""D:\app 1\Dadbazip.exe" --here "D:\a.zip""#
        );
    }
    #[test]
    fn refuses_bad_selection() {
        for path in [
            r"\\server\share\a.zip",
            r"D:\test.exe",
            "D:\\x\nx.zip",
            r#"D:\a"x.zip"#,
            r"D:escape.zip",
            r"\\?\D:\a.zip",
            r"D:\folder.zip\noext",
            "",
        ] {
            assert!(make_plan(&menu(1), exe(), 1, |_| item(path), |_, _, _| true).is_err());
        }
        for count in [0, 1025] {
            assert!(make_plan(&menu(1), exe(), count, |_| panic!(), |_, _, _| true).is_err());
        }
        assert!(make_plan(
            &menu(2),
            exe(),
            2,
            |i| item(if i == 0 { r"D:\a.zip" } else { r"D:\b.txt" }),
            |_, _, _| true
        )
        .is_err());
        let base = make_plan(&menu(2), exe(), 1, |_| item(r"D:\.zip"), |_, _, _| true)
            .unwrap()
            .command
            .len();
        let sized = |units| {
            make_plan(
                &menu(2),
                exe(),
                1,
                |_| item(&format!("D:\\{}.zip", "a".repeat(units - base))),
                |_, _, _| true,
            )
        };
        assert_eq!(sized(32767).unwrap().command.len(), 32767);
        assert!(sized(32768).is_err());
        assert!(make_plan(
            &menu(2),
            exe(),
            1,
            |_| Ok((item(r"D:\a.zip")?.0, SFGAO_FOLDER.0)),
            |_, _, _| true
        )
        .is_err());
    }
    #[test]
    fn stale_owner() {
        let p = make_plan(
            &menu(7),
            exe(),
            2,
            |i| item(if i == 0 { r"D:\a.zip" } else { r"D:\b.7z" }),
            |ext, _, _| ext == ".zip",
        );
        assert_eq!(p.err().unwrap().code(), E_ACCESSDENIED);
    }
}
