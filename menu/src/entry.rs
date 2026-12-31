use crate::program;
use std::fs::OpenOptions;
use std::io::Read;
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use windows::Win32::Security::Cryptography::{BCryptHash, BCRYPT_SHA256_ALG_HANDLE};

#[derive(Clone, Debug)]
pub(crate) struct Entry {
    pub kind: u32,
    pub title: String,
    pub args: String,
}

fn hash_id(bytes: &[u8]) -> Option<String> {
    let mut hash = [0u8; 32];
    unsafe {
        BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, bytes, &mut hash)
            .ok()
            .ok()?;
    }
    Some(hash[..16].iter().map(|b| format!("{b:02x}")).collect())
}

#[link(name = "kernel32")]
extern "system" { fn GetUserDefaultUILanguage() -> u16; }

fn english(raw: &[u8]) -> bool {
    let raw = raw.strip_prefix(b"\xef\xbb\xbf").unwrap_or(raw);
    for row in raw.rsplit(|c| matches!(*c, b'\r' | b'\n')) {
        match row {
            b"Language=en" => return true,
            b"Language=ja" => return false,
            _ => {}
        }
    }
    (unsafe { GetUserDefaultUILanguage() } & 0x3ff) != 0x11
}

fn display(label: &str) -> String {
    let mut s = String::new();
    let cut = label.encode_utf16().count() > 32;
    let mut length = 0;
    for c in label.chars() {
        length += c.len_utf16();
        if cut && length > 31 {
            s.push('…');
            break;
        }
        s.push(match c {
            '&' => '＆',
            '\0'..='\u{1f}'
            | '\u{7f}'..='\u{9f}'
            | '\u{2028}'..='\u{202e}'
            | '\u{2066}'..='\u{2069}' => ' ',
            _ => c,
        });
    }
    s
}

// Include all destinations in the epoch, even those beyond the first five.
// The GUI must compare the epoch again before acting on this snapshot.
fn parse(raw: &[u8]) -> Option<Vec<Entry>> {
    let raw = raw.strip_prefix(b"\xef\xbb\xbf").unwrap_or(raw);
    let (mut recycle, mut open) = (false, true);
    let mut rows = Vec::new();
    for line in raw.split(|c| *c == b'\r' || *c == b'\n') {
        match line {
            b"Recycle=1" => recycle = true,
            b"Open=0" => open = false,
            _ => {
                if let Some(row) = line.strip_prefix(b"Path=") {
                    if rows.len() >= 4096 || line.len() > 33000 {
                        return None;
                    }
                    rows.push(std::str::from_utf8(row).ok()?);
                }
            }
        }
    }
    if rows.is_empty() {
        return None;
    }
    let mut version = format!("Dadbazip/menu/1\n{}\n{}\n", recycle as u8, open as u8);
    for row in &rows {
        version.push_str(row);
        version.push('\n');
    }
    let epoch = hash_id(version.as_bytes())?;
    let mut labels = Vec::new();
    for &row in rows.iter().take(5) {
        let (path, caption) = row.split_once('|').unwrap_or((row, ""));
        if path.is_empty() || path.contains('\0') {
            return None;
        }
        let id = hash_id(format!("Dadbazip/1\n{path}").as_bytes())?;
        let leaf = display(
            path.trim_end_matches(['\\', '/'])
                .rsplit(['\\', '/'])
                .next()?,
        );
        let mut label = display(caption);
        if label.trim_matches(' ').is_empty() {
            label.clone_from(&leaf);
        }
        if label.is_empty() {
            return None;
        }
        labels.push((label, leaf, id));
    }
    let mut saved = Vec::new();
    for (i, (label, leaf, id)) in labels.iter().enumerate() {
        let duplicate = labels
            .iter()
            .enumerate()
            .any(|(j, (other, _, _))| i != j && other.eq_ignore_ascii_case(label));
        let suffix = if duplicate && label != leaf {
            format!("  ·  {leaf}")
        } else {
            String::new()
        };
        saved.push(Entry {
            kind: i as u32 + 2,
            title: format!("{}  {label}{suffix}", i + 1),
            args: format!("--target-id {id} {epoch}"),
        });
    }
    if rows.len() > 5 {
        saved.push(Entry {
            kind: 7,
            title: (if english(raw) { "More saved folders…" } else { "その他の登録先…" }).into(),
            args: format!("--more-targets {epoch}"),
        });
    }
    Some(saved)
}

struct Buffer(Vec<u8>);
impl Drop for Buffer {
    fn drop(&mut self) {
        // May include protected settings. Do not cache or decrypt their contents.
        for b in &mut self.0 {
            unsafe {
                std::ptr::write_volatile(b, 0);
            }
        }
    }
}

fn snapshot() -> Option<Buffer> {
    let file = program().ok()?.with_file_name("Hiraku.settings");
    // FILE_SHARE_READ | FILE_SHARE_DELETE, FILE_FLAG_OPEN_REPARSE_POINT
    let mut handle = OpenOptions::new()
        .read(true)
        .share_mode(5)
        .custom_flags(0x00200000)
        .open(file)
        .ok()?;
    let meta = handle.metadata().ok()?;
    // Reject directory, reparse point and offline attributes.
    if meta.file_attributes() & (0x10 | 0x400 | 0x1000) != 0 || meta.len() > 1_048_576 {
        return None;
    }
    let mut data = Buffer(vec![0; meta.len() as usize]);
    handle.read_exact(&mut data.0).ok()?;
    drop(handle);
    Some(data)
}

pub(crate) fn entries() -> Vec<Entry> {
    let data = snapshot();
    let raw = data.as_ref().map(|v| v.0.as_slice()).unwrap_or_default();
    let mut list = vec![Entry {
        kind: 1,
        title: (if english(raw) { "Extract here" } else { "ここに解凍" }).into(),
        args: "--here".into(),
    }];
    if let Some(saved) = parse(raw) {
        list.extend(saved);
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;
    const CFG:&str="\u{feff}Open=0\r\nRecycle=1\r\nPath=D:\\旅行 1|写真\r\nPath=D:\\旅行 2|写真\r\nPath=D:\\3\nPath=D:\\4\nPath=D:\\5\nPath=D:\\6";
    #[test]
    fn epoch_and_id_reference() {
        let entries = parse(CFG.as_bytes()).unwrap();
        assert_eq!(entries.len(), 6);
        assert_eq!(
            entries[0].args,
            "--target-id 915613cbc98c565f63d5d03c34fbea75 cecbd05032a26377059f774ffb274328"
        );
        assert_eq!(
            entries[5].args,
            "--more-targets cecbd05032a26377059f774ffb274328"
        );
        assert_eq!(entries[0].title, "1  写真  ·  旅行 1");
        assert_eq!(entries[5].kind, 7);
    }
    #[test]
    fn epoch_scope() {
        let args = |s: &str| parse(s.as_bytes()).unwrap()[0].args.clone();
        let reference = args(CFG);
        for changed in [
            CFG.replace("Open=0", "Open=1"),
            CFG.replace("Recycle=1", "Recycle=0"),
            CFG.replace("旅行 2", "旅行 3"),
            CFG.replace("\\6", "\\7"),
            CFG.replace("写真", "画像"),
        ] {
            assert_ne!(args(&changed), reference);
        }
        assert_eq!(args(&format!("{CFG}\nKey=not-a-secret\n")), reference);
        assert_eq!(args(&CFG.replace("\r\n", "\n")), reference);
    }
    #[test]
    fn invalid_snapshots_and_display() {
        assert!(parse(b"Path=|none\n").is_none());
        assert!(parse(b"Path=C:\\\0").is_none());
        assert!(parse(b"Path=C:\\bad\xff").is_none());
        assert!(parse("Path=D:\\a\n".repeat(4097).as_bytes()).is_none());
        assert!(parse(format!("Path=D:\\{}\n", "x".repeat(33000)).as_bytes()).is_none());
        assert_eq!(display("x&y\u{202e}\u{2069}\u{0080}"), "x＆y   ");
        assert_eq!(display(&("長".repeat(30) + "📅abc")), "長".repeat(30) + "…");
    }
}

#[test]
fn language_changes_only_the_caption() {
    let items = "Path=C:\\1\nPath=C:\\2\nPath=C:\\3\nPath=C:\\4\nPath=C:\\5\nPath=C:\\6";
    let read = |lang| parse(format!("\u{feff}Language={lang}\r\n{items}").as_bytes()).unwrap();
    let (en, ja) = (read("en"), read("ja"));
    assert_eq!(en[5].title, "More saved folders…");
    assert_eq!(ja[5].title, "その他の登録先…");
    for (a,b) in en.iter().zip(ja) { assert_eq!(a.args,b.args); }
}
