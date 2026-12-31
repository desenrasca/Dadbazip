use super::*;
mod paint;
mod frame;
const BG: u32 = 0x101b2d;
const CARD: u32 = 0x172740;
const ZONE: u32 = 0x132c49;
const EDGE: u32 = 0x335072;
const TEXT: u32 = 0xf1f5ff;
const SUB: u32 = 0xabb9cf;
const BLUE: u32 = 0x4db5ff;
const ALERT: u32 = 0xff9a9a;
const MSG: u32 = WM_APP + 81;
const DROP: u32 = WM_APP + 82;
const TICK: i32 = -1;
const WAKE: usize = 65001;
unsafe fn meter(h: HWND, quick: bool, pct: isize) {
    let next = pct + 1;
    if SetWindowLongPtrW(h, GWLP_USERDATA, next) != next {
        let area = if quick {
            rect(22, 92, 462, 6)
        } else {
            rect(26, 407, 530, 4)
        };
        let area=if quick {area} else {frame::local(h,area)};
        InvalidateRect(h, &area, 0);
    }
}
const CENTRE: u32 = 0x201;
const LEFT: u32 = 0x4200;
const W: i32 = 582;
const H: i32 = 569;

fn wz(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
fn rgb(c: u32) -> u32 {
    c.swap_bytes() >> 8
}
fn px(n: i32) -> i32 {
    unsafe { (n * GetDpiForSystem() as i32 + 48) / 96 }
}
fn rect(x: i32, y: i32, w: i32, h: i32) -> RECT {
    RECT {
        left: px(x),
        top: px(y),
        right: px(x + w),
        bottom: px(y + h),
    }
}
unsafe fn brush(d: HDC, c: u32) -> HBRUSH {
    SetDCBrushColor(d, rgb(c));
    GetStockObject(DC_BRUSH)
}
unsafe fn fill(d: HDC, r: RECT, c: u32) {
    FillRect(d, &r, brush(d, c));
}
unsafe fn plate(d: HDC, r: RECT, c: u32, b: u32, radius: i32) {
    if paint::panel(d, r, c, b, radius) {
        return;
    }
    SelectObject(d, brush(d, c));
    SelectObject(d, GetStockObject(DC_PEN));
    SetDCPenColor(d, rgb(b));
    RoundRect(d, r.left, r.top, r.right, r.bottom, px(radius), px(radius));
}
unsafe fn polygon(d: HDC, vertices: &[(i32, i32)], c: u32) {
    let pts = vertices
        .iter()
        .map(|&(x, y)| POINT { x: px(x), y: px(y) })
        .collect::<Vec<_>>();
    if paint::shape(d, &pts, c) {
        return;
    }
    SelectObject(d, brush(d, c));
    SelectObject(d, GetStockObject(NULL_PEN));
    Polygon(d, pts.as_ptr(), pts.len() as i32);
}
unsafe fn background(h: HWND, d: HDC) {
    let mut r = RECT::default();
    GetClientRect(h, &mut r);
    fill(d, r, BG);
    let large = frame::active(h);
    if large {
        frame::paint(h,d,r);
        SetViewportOrgEx(d,frame::offset(h),px(frame::BAR),null_mut());
    }
    let pc = GetWindowLongPtrW(h, GWLP_USERDATA) - 1;
    if pc >= 0 {
        let mut track = if large {
            rect(26, 407, 530, 4)
        } else {
            rect(22, 92, 462, 6)
        };
        fill(d, track, EDGE);
        track.right = track.left + (track.right - track.left) * pc.min(100) as i32 / 100;
        fill(d, track, BLUE);
    }
    if large {
        // A progress-only repaint never touches the illustration or controls.
        let mut damage = RECT::default();
        if GetClipBox(d, &mut damage) > 0 && damage.top >= px(407) && damage.bottom <= px(411) {
            return;
        }
        plate(d, rect(26, 15, 530, 164), ZONE, 0x3975a5, 28);
        plate(d, rect(26, 191, 530, 149), CARD, EDGE, 28);
        if RectVisible(d, &rect(26, 15, 530, 164)) != 0 {
            polygon(
                d,
                &[(27, 120), (202, 36), (95, 112), (125, 103), (27, 164)],
                0x21527d,
            );
            polygon(d, &[(27, 130), (201, 36), (110, 96), (27, 145)], 0x173959);
            polygon(d, &[(27, 134), (180, 52), (27, 139)], BLUE);
            polygon(
                d,
                &[(555, 33), (458, 91), (489, 81), (382, 151), (555, 84)],
                0x21527d,
            );
            polygon(d, &[(555, 50), (555, 74), (383, 150)], 0x173959);
            polygon(d, &[(555, 57), (401, 139), (555, 62)], BLUE);
            for (x, y, size) in [(241, 48, 4), (332, 38, 5), (343, 56, 3)] {
                polygon(
                    d,
                    &[
                        (x - size, y),
                        (x - 1, y - 1),
                        (x, y - size - 1),
                        (x + 1, y - 1),
                        (x + size, y),
                        (x + 1, y + 1),
                        (x, y + size + 1),
                        (x - 1, y + 1),
                    ],
                    0x79d6ff,
                );
            }
            for x in [46, 57, 68, 503, 514, 525] {
                let y = if x < 100 { 36 } else { 152 };
                polygon(
                    d,
                    &[(x, y + 8), (x + 4, y), (x + 11, y), (x + 7, y + 8)],
                    BLUE,
                );
            }
            polygon(d, &[(265, 52), (317, 52), (313, 73), (269, 73)], BLUE);
            polygon(
                d,
                &[
                    (270, 50),
                    (270, 41),
                    (287, 41),
                    (292, 46),
                    (312, 46),
                    (312, 50),
                ],
                0x2376bd,
            );
            for j in 0..3 {
                plate(d, rect(286 + (j % 2) * 4, 54 + j * 6, 7, 3), BG, BG, 3);
            }
            polygon(
                d,
                &[
                    (299, 30),
                    (302, 30),
                    (302, 40),
                    (307, 35),
                    (309, 37),
                    (301, 46),
                    (292, 37),
                    (294, 35),
                    (299, 40),
                ],
                BLUE,
            );
        }
        paint::icon(d, px(28), px(390), 0xe77f, BLUE);
        if IsWindowVisible(id(h, 121)) != 0 {
            paint::icon(d, px(46), px(289), 0xe8b7, BLUE);
        }
    }
}
unsafe fn text(h: HWND) -> String {
    let mut s = vec![0; GetWindowTextLengthW(h) as usize + 1];
    let n = GetWindowTextW(h, s.as_mut_ptr(), s.len() as i32);
    let result = String::from_utf16_lossy(&s[..n as usize]);
    // The same helper serves the password edit box. Wipe its temporary buffer.
    for unit in &mut s {
        std::ptr::write_volatile(unit, 0);
    }
    result
}
unsafe fn draw_button(it: &DRAWITEMSTRUCT) {
    let d = it.hDC;
    let saved = SaveDC(d);
    let h = it.hwndItem;
    let hot = GetWindowLongPtrW(h, GWLP_USERDATA);
    let focus = it.itemState & ODS_FOCUS != 0;
    let down = it.itemState & ODS_SELECTED != 0;
    let disabled = it.itemState & ODS_DISABLED != 0;
    let r = it.rcItem;
    let id = it.CtlID;
    fill(
        d,
        r,
        match id {
            103 | 104 => ZONE,
            105..=108 => CARD,
            _ => BG,
        },
    );
    let (body, ink, edge) = if disabled {
        (CARD, 0x697b91, EDGE)
    } else if down {
        (0x78c6ff, BG, BLUE)
    } else if hot == 1 {
        (BLUE, 0x07111e, BLUE)
    } else if hot == 3 {
        (BLUE, 0x07111e, BLUE)
    } else if hot == 2 {
        (0x3b2534, ALERT, 0x794256)
    } else if matches!(id, 101 | 102 | 109 | 111 | 203) {
        (BG, TEXT, BG)
    } else {
        (CARD, TEXT, EDGE)
    };
    // Match the title bar's GDI fill until the user interacts with the icon.
    if !matches!(id, 101 | 102) || down || focus || hot != 0 {
        plate(d, r, body, if focus { TEXT } else { edge }, 15);
    }
    SelectObject(d, SendMessageW(h, WM_GETFONT, 0, 0) as _);
    SetBkMode(d, TRANSPARENT as _);
    SetTextColor(d, rgb(ink));
    paint::caption(d, r, id, &text(h), ink);
    RestoreDC(d, saved);
}
unsafe extern "system" fn proc(h: HWND, m: u32, w: usize, l: isize) -> isize {
    if let Some(v)=frame::event(h,m,w,l) {return v;}
    match m {
        WM_COMMAND => {
            PostMessageW(h, MSG, w, l);
            0
        }
        WM_DROPFILES => {
            if PostMessageW(h, DROP, w, 0) == 0 {
                DragFinish(w as _);
            }
            0
        }
        WM_CLOSE => {
            PostMessageW(h, MSG, 2, 0);
            0
        }
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(h, &mut ps);
            let saved=SaveDC(dc);
            background(h, dc);
            RestoreDC(dc,saved);
            EndPaint(h, &ps);
            0
        }
        WM_DRAWITEM if l != 0 => {
            let it = &*(l as *const DRAWITEMSTRUCT);
            paint::item(it);
            1
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX => {
            let dc = w as HDC;
            let id = GetDlgCtrlID(l as HWND);
            let c = match id {
                115 | 116 => ZONE,
                117..=119 | 121 | 221 | 114 => CARD,
                _ if m == WM_CTLCOLORSTATIC => BG,
                _ => 0x213755,
            };
            SetBkColor(dc, rgb(c));
            SetTextColor(
                dc,
                rgb(match id {
                    116 | 118 | 221 => SUB,
                    119 | 216 => BLUE,
                    219 => ALERT,
                    _ => TEXT,
                }),
            );
            brush(dc, c) as isize
        }
        _ => DefWindowProcW(h, m, w, l),
    }
}
pub(super) unsafe fn warn(h: HWND, t: &str) {
    MessageBoxW(
        h,
        wz(t).as_ptr(),
        wz("Dadbazip").as_ptr(),
        MB_OK | MB_ICONINFORMATION,
    );
}
unsafe fn confirm(h: HWND, t: &str) -> bool {
    MessageBoxW(
        h,
        wz(t).as_ptr(),
        wz("Dadbazip").as_ptr(),
        MB_YESNO | MB_DEFBUTTON2 | MB_ICONWARNING,
    ) == IDYES
}
unsafe fn font(n: i32, bold: bool) -> HFONT {
    CreateFontW(
        -px(n),
        0,
        0,
        0,
        if bold { 700 } else { 400 },
        0,
        0,
        0,
        DEFAULT_CHARSET as _,
        0,
        0,
        CLEARTYPE_QUALITY as _,
        0,
        wz(tr("Yu Gothic UI", "Segoe UI")).as_ptr(),
    )
}
struct Window {
    h: HWND,
    _paint: paint::Paint,
    fonts: [HFONT; 4],
    owner: HWND,
}
unsafe fn id(h: HWND, n: i32) -> HWND {
    GetDlgItem(h, n)
}
unsafe fn label(h: HWND, n: i32, s: &str) {
    SetWindowTextW(id(h, n), wz(s).as_ptr());
}
unsafe fn color(h: HWND, n: i32, k: isize) {
    let c = id(h, n);
    SetWindowLongPtrW(c, GWLP_USERDATA, k);
    InvalidateRect(c, null(), 0);
}
unsafe fn visible(h: HWND, n: i32, on: bool) {
    ShowWindow(id(h, n), if on { SW_SHOWNA } else { SW_HIDE });
}
unsafe fn sel(h: HWND, n: i32) -> Option<usize> {
    usize::try_from(SendMessageW(
        id(h, n),
        if matches!(n,112|237) { CB_GETCURSEL } else { LB_GETCURSEL },
        0,
        0,
    ))
    .ok()
}
unsafe fn rows(h: HWND, n: i32, xs: &[String], index: usize) {
    let c = id(h, n);
    let combo = matches!(n,112|237);
    SendMessageW(c, WM_SETREDRAW, 0, 0);
    SendMessageW(
        c,
        if combo {
            CB_RESETCONTENT
        } else {
            LB_RESETCONTENT
        },
        0,
        0,
    );
    for s in xs {
        SendMessageW(
            c,
            if combo { CB_ADDSTRING } else { LB_ADDSTRING },
            0,
            wz(s).as_ptr() as _,
        );
    }
    if !xs.is_empty() {
        SendMessageW(
            c,
            if combo { CB_SETCURSEL } else { LB_SETCURSEL },
            index.min(xs.len() - 1),
            0,
        );
    }
    SendMessageW(c, WM_SETREDRAW, 1, 0);
    InvalidateRect(c, null(), 1);
}
impl Window {
    unsafe fn new(title: &str, w: i32, h: i32, parent: HWND, main: bool) -> Self {
        let paint = paint::Paint::new();
        let name = wz(if main {
            "DadbaRustMain"
        } else {
            "DadbaRustModal"
        });
        let instance = GetModuleHandleW(null());
        // Supply both sizes so Windows can select the matching frame of resource 1.
        RegisterClassExW(&WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            hIconSm: LoadImageW(instance, 1usize as _, IMAGE_ICON,
                GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON), LR_SHARED),
            lpfnWndProc: Some(proc),
            hInstance: instance,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hIcon: LoadIconW(instance, 1usize as _),
            lpszClassName: name.as_ptr(),
            ..Default::default()
        });
        let custom=main && w==W;
        let style = if custom {frame::STYLE} else {0} |
            WS_CAPTION | WS_SYSMENU | WS_CLIPCHILDREN | if main { WS_MINIMIZEBOX } else { 0 };
        let mut r = rect(0, 0, w, h);
        AdjustWindowRect(&mut r, style, 0);
        let (ww, hh) = if custom { frame::size() } else { (r.right - r.left, r.bottom - r.top) };
        let hwnd = CreateWindowExW(
            0,
            name.as_ptr(),
            wz(title).as_ptr(),
            style,
            ((GetSystemMetrics(SM_CXSCREEN) - ww) / 2).max(0),
            ((GetSystemMetrics(SM_CYSCREEN) - hh) / 2).max(0),
            ww,
            hh,
            parent,
            null_mut(),
            instance,
            null(),
        );
        assert!(!hwnd.is_null(), "window");
        for a in [3, 20] {
            DwmSetWindowAttribute(hwnd, a, &1i32 as *const _ as _, 4);
        }
        if custom {
            frame::extend(hwnd);
            SetWindowPos(hwnd,null_mut(),0,0,0,0,SWP_NOMOVE|SWP_NOSIZE|SWP_NOZORDER|SWP_NOACTIVATE|SWP_FRAMECHANGED);
        }
        if !parent.is_null() {
            EnableWindow(parent, 0);
        }
        Self {
            h: hwnd,
            _paint: paint,
            fonts: [
                font(14, false),
                font(19, true),
                font(13, false),
                font(14, true),
            ],
            owner: parent,
        }
    }
    unsafe fn show(&self, n: i32) {
        ShowWindow(self.h, SW_SHOW);
        UpdateWindow(self.h);
        SetFocus(id(self.h, n));
    }
    unsafe fn add(
        &self,
        n: i32,
        cls: &str,
        s: &str,
        style: u32,
        (x, y, w, h): (i32, i32, i32, i32),
        f: usize,
    ) {
        let c = CreateWindowExW(
            0,
            wz(cls).as_ptr(),
            wz(s).as_ptr(),
            style | WS_CHILD | WS_VISIBLE,
            px(x),
            px(y),
            px(w),
            px(h),
            self.h,
            n as _,
            GetModuleHandleW(null()),
            null(),
        );
        SendMessageW(
            c,
            WM_SETFONT,
            self.fonts[if matches!(n, 101..=107 | 113 | 117 | 121 | 217) {
                3
            } else if matches!(n, 109 | 111) {
                2
            } else {
                f
            }] as _,
            0,
        );
    }
    unsafe fn btn(&self, n: i32, s: &str, x: i32, y: i32, w: i32) {
        self.add(
            n,
            "BUTTON",
            s,
            WS_TABSTOP | BS_OWNERDRAW as u32,
            (x, y, w, 33),
            0,
        );
    }
    unsafe fn stat(&self, n: i32, s: &str, x: i32, y: i32, w: i32, f: usize) {
        self.add(
            n,
            "STATIC",
            s,
            if n == 118 {
                0x4202
            } else if matches!(n, 115 | 116 | 221) {
                CENTRE
            } else {
                LEFT
            } | 0x80,
            (x, y, w, 27),
            f,
        );
    }
    unsafe fn edit(&self, n: i32, s: &str, x: i32, y: i32, w: i32, pw: bool) {
        self.add(
            n,
            "EDIT",
            s,
            WS_TABSTOP
                | WS_BORDER
                | ES_AUTOHSCROLL as u32
                | if pw { ES_PASSWORD as u32 } else { 0 },
            (x, y, w, 25),
            0,
        );
        SendMessageW(
            id(self.h, n),
            EM_SETLIMITTEXT,
            if pw { 513 } else { 255 },
            0,
        );
    }
    unsafe fn list(&self, n: i32, x: i32, y: i32, w: i32, h: i32) {
        self.add(
            n,
            "LISTBOX",
            "",
            WS_TABSTOP
                | WS_VSCROLL
                | (LBS_NOTIFY | LBS_NOINTEGRALHEIGHT) as u32
                | if n == 114 {
                    (LBS_HASSTRINGS | LBS_OWNERDRAWFIXED) as u32
                } else {
                    0
                },
            (x, y, w, h),
            0,
        );
        SendMessageW(
            id(self.h, n),
            LB_SETITEMHEIGHT,
            0,
            px(if n == 114 { 29 } else { 27 }) as _,
        );
    }
    unsafe fn event(&self) -> (i32, u32, usize) {
        loop {
            let mut m = MSG::default();
            if GetMessageW(&mut m, null_mut(), 0, 0) <= 0 {
                return (2, 0, 0);
            }
            if m.hwnd == self.h {
                match m.message {
                    MSG => return ((m.wParam & 65535) as _, (m.wParam >> 16) as _, 0),
                    DROP => return (-2, 0, m.wParam),
                    WM_TIMER => return (TICK, 0, 0),
                    _ => {}
                }
            }
            if m.message == WM_KEYDOWN {
                let n = GetDlgCtrlID(m.hwnd);
                let k = m.wParam as u16;
                if !matches!(n,112|237) || SendMessageW(m.hwnd, CB_GETDROPPEDSTATE, 0, 0) == 0 {
                    match k {
                        VK_ESCAPE => {
                            return (if !id(self.h, 110).is_null() { -4 } else { 2 }, 0, 0)
                        }
                        VK_OEM_COMMA if GetKeyState(VK_CONTROL as _) < 0 && !id(self.h,101).is_null() => return (101,0,0),
                        VK_F1 => return (102, 0, 0),
                        VK_RETURN => {
                            return (
                                if matches!(n,101..=111|203|230..=236|2) {
                                    n
                                } else if n == 114 {
                                    114
                                } else {
                                    1
                                },
                                0,
                                0,
                            )
                        }
                        VK_DELETE if n == 114 => return (-3, 0, 0),
                        79 if GetKeyState(VK_CONTROL as _) < 0 => return (103, 0, 0),
                        _ => {}
                    }
                }
            }
            if IsDialogMessageW(self.h, &m) == 0 {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            if !self.owner.is_null() {
                EnableWindow(self.owner, 1);
            }
            DestroyWindow(self.h);
            for f in self.fonts {
                DeleteObject(f);
            }
            if !self.owner.is_null() {
                SetActiveWindow(self.owner);
            }
        }
    }
}

fn fname(p: &Path) -> String {
    p.file_name()
        .unwrap_or(p.as_os_str())
        .to_string_lossy()
        .into_owned()
}
fn folder_labels(items: &[(String, PathBuf)], full: bool) -> Vec<String> {
    items
        .iter()
        .map(|(name, p)| {
            if name.is_empty() {
                p.display().to_string()
            } else if full
                || items
                    .iter()
                    .filter(|(n, _)| n.to_lowercase() == name.to_lowercase())
                    .count()
                    > 1
            {
                format!("{}    ·    {}", name, p.display())
            } else {
                name.clone()
            }
        })
        .collect()
}
pub(super) unsafe fn choose_target(folders: &[(String, PathBuf)]) -> Option<usize> {
    if folders.is_empty() {
        alert(tr("解凍先が登録されていません。", "No saved folders."));
        return None;
    }
    let win = Window::new(tr("登録先を選択", "Saved folders"), 530, 304, null_mut(), false);
    let h = win.h;
    win.stat(216, tr("展開するフォルダを選択", "Choose a destination"), 20, 14, 480, 0);
    win.list(220, 20, 48, 490, 189);
    rows(h, 220, &folder_labels(folders, true), 0);
    win.btn(2, tr("キャンセル", "Cancel"), 244, 251, 123);
    win.btn(1, tr("解凍する", "Extract"), 378, 251, 132);
    color(h, 1, 1);
    win.show(220);
    loop {
        match win.event() {
            (2, _, _) => return None,
            (1, _, _) | (220, LBN_DBLCLK, _) => return sel(h, 220),
            _ => {}
        }
    }
}
unsafe fn password(owner: HWND, file: &Path, retry: bool) -> Answer {
    let win = Window::new(tr("パスワード", "Password"), 480, 272, owner, false);
    let h = win.h;
    win.stat(216, &fname(file), 21, 12, 438, 0);
    win.stat(
        if retry { 219 } else { 214 },
        if retry {
            tr("パスワードが違うか、圧縮ファイルが破損しています", "Incorrect password or damaged archive")
        } else {
            tr("解凍パスワードを入力", "Enter the archive password")
        },
        21,
        43,
        438,
        0,
    );
    win.edit(201, "", 21, 75, 438, true);
    win.btn(203, tr("□  成功時だけパスワードを保存", "□  Save only on success"), 17, 106, 253);
    win.stat(215, tr("名前（任意）", "Name (optional)"), 21, 150, 106, 0);
    win.edit(202, "", 130, 151, 329, false);
    EnableWindow(id(h, 202), 0);
    win.btn(2, tr("キャンセル", "Cancel"), 195, 213, 124);
    win.btn(1, tr("解凍する", "Extract"), 332, 213, 127);
    color(h, 1, 1);
    win.show(201);
    let mut save = false;
    loop {
        match win.event().0 {
            2 => {
                label(h, 201, "");
                label(h, 202, "");
                return None;
            }
            203 => {
                save = !save;
                EnableWindow(id(h, 202), save as _);
                label(
                    h,
                    203,
                    if save {
                        tr("☑  成功時だけパスワードを保存", "☑  Save only on success")
                    } else {
                        tr("□  成功時だけパスワードを保存", "□  Save only on success")
                    },
                );
            }
            1 => {
                let mut pw = Zeroizing::new(vec![0u16; 514]);
                let len = GetWindowTextW(id(h, 201), pw.as_mut_ptr(), 514) as usize;
                if len > 512 || char::decode_utf16(pw[..len].iter().copied()).any(|x| x.is_err()) {
                    warn(h, tr("パスワードを確認してください（最大512文字）。", "Check the password (up to 512 characters)."));
                } else if len > 0 {
                    pw.truncate(len + 1);
                    let name = Zeroizing::new(if save {
                        text(id(h, 202))
                    } else {
                        String::new()
                    });
                    label(h, 201, "");
                    label(h, 202, "");
                    return Some((pw, save, name));
                }
                SetFocus(id(h, 201));
            }
            _ => {}
        }
    }
}
unsafe fn browse(h: HWND) -> Option<PathBuf> {
    let mut name = [0u16; 260];
    let caption = wz(tr("展開するフォルダを選択", "Choose a destination"));
    let item = SHBrowseForFolderW(&BROWSEINFOW {
        hwndOwner: h,
        pszDisplayName: name.as_mut_ptr(),
        lpszTitle: caption.as_ptr(),
        ulFlags: BIF_NEWDIALOGSTYLE | BIF_RETURNONLYFSDIRS | BIF_NONEWFOLDERBUTTON,
        ..Default::default()
    });
    if item.is_null() {
        return None;
    }
    let mut buf = [0u16; 260];
    let ok = SHGetPathFromIDListW(item, buf.as_mut_ptr());
    CoTaskMemFree(item as _);
    if ok == 0 {
        warn(h, tr("利用できるローカルフォルダを選択してください。", "Choose an accessible local folder."));
        return None;
    }
    Some(OsString::from_wide(&buf[..buf.iter().position(|&x| x == 0)?]).into())
}
unsafe fn choose(h: HWND) -> Vec<PathBuf> {
    let mut buffer = vec![0u16; 65536];
    let filter = wz(tr("圧縮ファイル（ZIP、7z、RAR）\0*.zip;*.7z;*.rar\0", "Archives (ZIP, 7z, RAR)\0*.zip;*.7z;*.rar\0"));
    let mut o = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as _,
        hwndOwner: h,
        lpstrFilter: filter.as_ptr(),
        lpstrFile: buffer.as_mut_ptr(),
        nMaxFile: buffer.len() as _,
        Flags: OFN_ALLOWMULTISELECT
            | OFN_EXPLORER
            | OFN_FILEMUSTEXIST
            | OFN_NOCHANGEDIR
            | OFN_DONTADDTORECENT
            | OFN_HIDEREADONLY,
        ..Default::default()
    };
    if GetOpenFileNameW(&mut o) == 0 {
        return vec![];
    }
    let mut parts = buffer
        .split(|&x| x == 0)
        .take_while(|s| !s.is_empty())
        .map(OsString::from_wide);
    let Some(first) = parts.next() else {
        return vec![];
    };
    let first = PathBuf::from(first);
    let files = parts.map(|x| first.join(x)).collect::<Vec<_>>();
    if files.is_empty() {
        vec![first]
    } else {
        files
    }
}
unsafe fn dropped(handle: usize) -> (Vec<PathBuf>, POINT) {
    let h = handle as HDROP;
    let mut pt = POINT::default();
    DragQueryPoint(h, &mut pt);
    let mut files = vec![];
    let count = DragQueryFileW(h, u32::MAX, null_mut(), 0);
    for i in 0..count {
        let n = DragQueryFileW(h, i, null_mut(), 0);
        let mut s = vec![0; n as usize + 1];
        if n == 0 || DragQueryFileW(h, i, s.as_mut_ptr(), n + 1) != n {
            files.clear();
            break;
        }
        files.push(OsString::from_wide(&s[..n as usize]).into());
    }
    DragFinish(h);
    (files, pt)
}
fn local_path(p: &Path) -> bool {
    use std::path::{Component, Prefix};
    p.is_absolute()
        && matches!(p.components().next(),Some(Component::Prefix(c)) if matches!(c.kind(),Prefix::Disk(_)))
        && !p.components().any(|c| matches!(c, Component::ParentDir))
}
fn same(a: &Path, b: &Path) -> bool {
    ordinal(
        a.to_string_lossy().trim_end_matches('\\'),
        b.to_string_lossy().trim_end_matches('\\'),
    )
}
fn add_folders(
    items: &mut Vec<(String, PathBuf)>,
    ps: Vec<PathBuf>,
) -> Result<usize, &'static str> {
    if ps.is_empty() || ps.iter().any(|p| !local_path(p) || !p.is_dir()) {
        return Err(tr("登録できるフォルダだけを指定してください。", "Drop only valid folders here."));
    }
    let n = items.len();
    for p in ps {
        if !items.iter().any(|(_, q)| same(q, &p)) {
            items.push((fname(&p), p));
        }
    }
    if n == items.len() {
        Err(tr("すでに登録されています。", "Folder already saved."))
    } else {
        Ok(items.len() - n)
    }
}
unsafe fn edit_folder(parent: HWND, old: Option<&(String, PathBuf)>) -> Option<(String, PathBuf)> {
    let win = Window::new(tr("解凍先の編集", "Edit destination"), 512, 232, parent, false);
    let h = win.h;
    let mut path = match old {
        Some((_, p)) => p.clone(),
        None => browse(h)?,
    };
    win.stat(216, tr("表示名（任意）", "Display name (optional)"), 20, 12, 300, 0);
    win.edit(
        201,
        &old.map(|x| x.0.clone()).unwrap_or_else(|| fname(&path)),
        20,
        44,
        472,
        false,
    );
    win.stat(214, &path.display().to_string(), 20, 103, 360, 0);
    win.btn(230, tr("参照…", "Browse…"), 388, 100, 104);
    win.btn(2, tr("キャンセル", "Cancel"), 231, 173, 122);
    win.btn(1, tr("決定", "OK"), 365, 173, 127);
    color(h, 1, 1);
    win.show(201);
    loop {
        match win.event().0 {
            2 => return None,
            230 => {
                if let Some(p) = browse(h) {
                    path = p;
                    label(h, 214, &path.display().to_string());
                }
            }
            1 => {
                let s = text(id(h, 201));
                if !s.contains(['|', '\r', '\n']) && local_path(&path) && path.is_dir() {
                    return Some((s.trim().into(), path));
                }
                warn(h, tr("名前とフォルダを確認してください。", "Check the name and folder."));
            }
            _ => {}
        }
    }
}
fn recycle_text(b: bool) -> &'static str {
    if b {
        tr("☑  解凍後に圧縮ファイルをごみ箱へ", "☑  Recycle after extraction")
    } else {
        tr("◇  圧縮ファイルを残す", "◇  Keep originals")
    }
}
unsafe fn turn_bin(h: HWND, v: bool) -> bool {
    !v || confirm(
        h,
        tr("解凍と整合性の確認に成功した場合だけ、元の圧縮ファイルをごみ箱に移動しますか？", "Move originals to the Recycle Bin only after successful extraction and verification?"),
    )
}
unsafe fn commit(h: HWND, cfg: &mut Config, next: Config, k: &Hooks) -> bool {
    if (k.save)(&next) {
        *cfg = next;
        true
    } else {
        warn(
            h,
            tr("設定を保存できません。場所や権限を確認し、設定を開き直してください。", "Could not save settings. Check the location and permissions, then reopen Settings."),
        );
        false
    }
}
unsafe fn settings(parent: HWND, cfg: &mut Config, k: &Hooks) {
    let win = Window::new(tr("設定", "Settings"), 532, 493, parent, false);
    let h = win.h;
    let mut next = cfg.clone();
    win.stat(
        216,
        tr("登録先     /     フォルダをここへドロップ", "Saved folders     /     Drop folders here"),
        21,
        12,
        481,
        0,
    );
    win.list(220, 21, 45, 490, 135);
    rows(h, 220, &folder_labels(&next.folders, true), 0);
    for (n, t, x, w) in [
        (230, tr("＋ 追加", "＋ Add"), 21, 94),
        (231, tr("編集", "Edit"), 121, 89),
        (232, "↑", 216, 54),
        (233, "↓", 276, 54),
        (234, tr("一覧から外す", "Remove from list"), 336, 175),
    ] {
        win.btn(n, t, x, 188, w);
    }
    win.stat(
        217,
        tr("保存パスワード     /     削除は即時反映", "Passwords     /     Deletion is immediate"),
        21,
        237,
        470,
        0,
    );
    win.list(222, 21, 270, 364, 81);
    rows(h, 222, &cfg.keys, 0);
    win.btn(235, tr("削除", "Delete"), 395, 270, 116);
    win.btn(236, recycle_text(next.recycle), 21, 371, 245);
    win.stat(238, "言語 / Language", 284, 356, 215, 2);
    win.add(237, "COMBOBOX", "", WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWNLIST as u32,
            (285, 381, 226, 132), 0);
    let languages = [Language::System, Language::Japanese, Language::English];
    rows(h, 237, &[tr("Windows の表示言語", "Windows default").into(), "日本語".into(), "English".into()],
         languages.iter().position(|&l| l == next.language).unwrap_or(0));
    color(h, 236, if next.recycle { 2 } else { 0 });
    win.btn(2, tr("キャンセル", "Cancel"), 248, 439, 125);
    win.btn(1, tr("保存", "Save"), 385, 439, 126);
    color(h, 1, 1);
    DragAcceptFiles(h, 1);
    win.show(220);
    loop {
        let (n, _, data) = win.event();
        let index = sel(h, 220);
        let mut at = index.unwrap_or_default();
        match n {
            2 => return,
            1 => {
                let Some(&language) = sel(h, 237).and_then(|i| languages.get(i)) else { continue };
                next.language = language;
                if commit(h, cfg, next.clone(), k) {
                    return;
                }
                continue;
            }
            236 => {
                if turn_bin(h, !next.recycle) {
                    next.recycle = !next.recycle;
                    label(h, 236, recycle_text(next.recycle));
                    color(h, 236, if next.recycle { 2 } else { 0 });
                }
                continue;
            }
            235 => {
                if let Some(i) = sel(h, 222) {
                    if i<cfg.keys.len()&&confirm(h,tr("選択したパスワードを今すぐ削除しますか？\nキャンセルしても削除は取り消せません。", "Delete the selected password now?\nCanceling will not undo this action.")){
 if (k.forget)(i){cfg.keys.remove(i);next.keys=cfg.keys.clone();rows(h,222,&cfg.keys,i);}
 else{warn(h,tr("削除できませんでした。設定を開き直してください。", "Could not delete. Reopen Settings."));}
 }
                }
                continue;
            }
            -2 => {
                let (files, p) = dropped(data);
                if p.y > px(226) {
                    warn(h, tr("登録先一覧にフォルダをドロップしてください。", "Drop folders on the saved folders list."));
                    continue;
                }
                if let Err(e) = add_folders(&mut next.folders, files) {
                    warn(h, e);
                    continue;
                }
                at = next.folders.len() - 1;
            }
            230 | 231 => {
                let edit = if n == 231 {
                    let Some(i) = index else { continue };
                    Some(i)
                } else {
                    None
                };
                if let Some(v) = edit_folder(h, edit.and_then(|i| next.folders.get(i))) {
                    if next
                        .folders
                        .iter()
                        .enumerate()
                        .any(|(i, (_, p))| edit != Some(i) && same(p, &v.1))
                    {
                        warn(h, tr("すでに登録されています。", "Folder already saved."));
                        continue;
                    }
                    if let Some(i) = edit {
                        next.folders[i] = v;
                    } else {
                        next.folders.push(v);
                        at = next.folders.len() - 1;
                    }
                }
            }
            232..=234 if index.is_some() && at < next.folders.len() => match n {
                232 if at > 0 => {
                    next.folders.swap(at - 1, at);
                    at -= 1;
                }
                233 if at + 1 < next.folders.len() => {
                    next.folders.swap(at, at + 1);
                    at += 1;
                }
                234 => {
                    next.folders.remove(at);
                }
                _ => {}
            },
            _ => continue,
        }
        rows(h, 220, &folder_labels(&next.folders, true), at);
    }
}

// Use the actual button bounds in client coordinates, including DPI rounding.
unsafe fn over_saved_card(h: HWND, pt: POINT) -> bool {
    let mut bounds = RECT::default();
    if GetWindowRect(id(h,107), &mut bounds) == 0 { return false; }
    MapWindowPoints(null_mut(), h, &mut bounds as *mut RECT as *mut POINT, 2);
    PtInRect(&bounds, pt) != 0
}

unsafe fn tool_hints(h: HWND) -> HWND {
    // Owned popup. Windows destroys it with the main window. Text has static lifetime.
    let tip = CreateWindowExW(WS_EX_TOPMOST | WS_EX_NOACTIVATE, TOOLTIPS_CLASSW,
        null(), WS_POPUP | TTS_ALWAYSTIP | TTS_NOPREFIX, CW_USEDEFAULT, CW_USEDEFAULT,
        CW_USEDEFAULT, CW_USEDEFAULT, h, null_mut(), GetModuleHandleW(null()), null());
    if tip.is_null() { return tip; }
    for (n, title) in [(101,if english() { windows_sys::core::w!("Settings  (Ctrl + ,)") } else { windows_sys::core::w!("設定  (Ctrl + ,)") }),
                       (102,if english() { windows_sys::core::w!("Help  (F1)") } else { windows_sys::core::w!("ヘルプ  (F1)") })] {
        let info = TTTOOLINFOW {
            // TTTOOLINFO_V2_SIZE works with both v5 and v6 common controls.
            cbSize: std::mem::offset_of!(TTTOOLINFOW, lpReserved) as _,
            uFlags: TTF_IDISHWND | TTF_SUBCLASS,
            hwnd: h, uId: id(h,n) as usize,
            lpszText: title.cast_mut(),
            ..Default::default()
        };
        SendMessageW(tip, TTM_ADDTOOLW, 0, &info as *const _ as _);
    }
    tip
}
unsafe fn layout(w: &Window, quick: bool) {
    let h = w.h;
    if quick {
        w.stat(216, tr("解凍中…", "Extracting…"), 22, 18, 465, 0);
        w.stat(113, "", 22, 55, 465, 0);
        w.btn(110, tr("中止", "Stop"), 349, 114, 135);
        return;
    }
    w.stat(115, "", 156, 79, 270, 1);
    w.stat(116, "", 175, 108, 232, 2);
    w.btn(103, "", 211, 135, 160);
    w.btn(104, tr("解凍する", "Extract"), 300, 135, 154);
    w.stat(117, tr("展開先", "Destination"), 45, 197, 155, 0);
    w.stat(118, tr("フォルダをドロップして登録  ↓", "Drop a folder here to save  ↓"), 319, 197, 215, 2);
    w.btn(105, tr("▢  同じ場所", "▢  Same folder"), 43, 231, 162);
    w.btn(106, tr("▱  場所を指定", "▱  Browse"), 210, 231, 162);
    w.btn(107, tr("☆  登録先", "☆  Saved"), 377, 231, 162);
    w.stat(121, "", 75, 276, 370, 0);
    w.add(
        112,
        "COMBOBOX",
        "",
        WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWNLIST as u32,
        (46, 275, 401, 240),
        0,
    );
    w.btn(108, tr("参照…", "Browse…"), 455, 272, 84);
    w.stat(119, "", 46, 304, 490, 2);
    w.btn(109, "", 26, 342, 184);
    w.btn(111, "", 328, 342, 224);
    w.btn(101, tr("設定", "Settings"), 347, 4, 36);
    w.btn(102, tr("ヘルプ", "Help"), 388, 4, 36);
    frame::track_actions(h);
    w.stat(113, tr("処理一覧", "Queue"), 56, 377, 404, 0);
    w.btn(110, tr("解除", "Clear"), 471, 373, 85);
    visible(h, 110, false);
    w.list(114, 26, 413, 530, 145);
    w.stat(221, tr("ドロップするとすぐに解凍します", "Drop to extract immediately"), 199, 472, 214, 0);
    frame::layout(h);
    DragAcceptFiles(h, 1);
}
unsafe fn switches(h: HWND, cfg: &Config) {
    label(
        h,
        109,
        if cfg.open {
            tr("☑  解凍後にフォルダを開く", "☑  Open after extraction")
        } else {
            tr("□  解凍後にフォルダを開く", "□  Open after extraction")
        },
    );
    label(h, 111, recycle_text(cfg.recycle));
    color(h, 111, if cfg.recycle { 2 } else { 0 });
}
unsafe fn route(h: HWND, mode: i32, path: &Option<PathBuf>, cfg: &Config) {
    for (n, title) in [
        (105, tr("同じ場所", "Same folder")),
        (106, tr("場所を指定", "Browse")),
        (107, tr("登録先", "Saved")),
    ] {
        label(
            h,
            n,
            &format!(
                "{}  {}",
                if mode == n {
                    "✓"
                } else {
                    match n {
                        105 => "□",
                        106 => "➜",
                        _ => "☆",
                    }
                },
                title
            ),
        );
        color(h, n, if mode == n { 3 } else { 0 });
    }
    InvalidateRect(h, &frame::local(h,rect(44, 274, 26, 30)), 0);
    let combo = mode == 107 && !cfg.folders.is_empty();
    visible(h, 112, combo);
    visible(h, 121, !combo);
    visible(h, 108, mode != 105);
    let info: String;
    match mode {
        105 => {
            label(h, 121, tr("圧縮ファイルと同じフォルダに解凍", "Next to each archive"));
            info = tr("中身がひとつのフォルダなら、そのまま使います", "A single top-level folder is used as is").into();
        }
        106 => {
            label(
                h,
                121,
                &path
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| tr("フォルダを選んでください", "Choose a folder").into()),
            );
            label(h, 108, tr("参照…", "Browse…"));
            info = tr("今回の画面でのみ有効です", "Applies to this window only").into();
        }
        _ => {
            label(h, 108, tr("編集…", "Edit…"));
            if let Some(p) = sel(h, 112).and_then(|i| cfg.folders.get(i)) {
                info = localized!("展開先  ›   {}", "Output  ›   {}", p.1.display());
            } else if !cfg.folders.is_empty() {
                info = tr("登録先を選んでください", "Choose a saved folder").into();
            } else {
                label(h, 121, tr("登録先がありません", "No saved folders"));
                info = tr("登録先ボタンへフォルダをドロップして登録", "Drop a folder on Saved to add it").into();
            }
        }
    }
    label(h, 119, &info);
}
unsafe fn pending_ui(h: HWND, q: &[Input]) {
    let b = !q.is_empty();
    visible(h, 104, b);
    visible(h, 110, b);
    visible(h, 114, b);
    visible(h, 221, !b);
    let (x, w) = if b { (128, 154) } else { (211, 160) };
    MoveWindow(id(h, 103), frame::offset(h)+px(x), px(frame::BAR)+px(135), px(w), px(33), 1);
    color(h, 103, (!b) as _);
    color(h, 104, 1);
    label(h, 110, tr("解除", "Clear"));
    if b {
        label(h, 103, tr("＋  ファイルを追加…", "＋  Add files…"));
        label(h, 115, &localized!("圧縮ファイル {} 件が待機中", "Queued archives: {}", q.len()));
        label(h, 116, tr("展開先を選んでから解凍できます", "Choose a folder, then click Extract"));
        label(h, 113, &localized!("待機中   {} 件", "Queued: {}", q.len()));
        let current = sel(h, 114).unwrap_or_default();
        rows(
            h,
            114,
            &q.iter()
                .map(|x| localized!("待機\t{}", "Ready\t{}", fname(&x.src)))
                .collect::<Vec<_>>(),
            current,
        );
    } else {
        label(h, 103, tr("＋  ファイルを選択…", "＋  Select files…"));
        label(h, 115, tr("圧縮ファイルをここにドロップ", "Drop archives here"));
        label(h, 116, "ZIP    /    7z    /    RAR");
        label(h, 113, tr("処理一覧", "Queue"));
        rows(h, 114, &[], 0);
    }
}
#[derive(Clone)]
struct Input {
    src: PathBuf,
    stamp: Option<Stamp>,
}
fn prepare(files: Vec<PathBuf>, old: &[Input], k: &Hooks) -> Result<Vec<Input>, &'static str> {
    let mut batch = Vec::<Input>::new();
    for p in files {
        if !local_path(&p)
            || !matches!(
                p.extension()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_lowercase()
                    .as_str(),
                "zip" | "7z" | "rar"
            )
        {
            return Err(tr("ZIP、7z、RAR形式の圧縮ファイルを選んでください。", "Choose ZIP, 7z or RAR archives."));
        }
        if old.iter().chain(&batch).any(|i| same(&i.src, &p)) {
            continue;
        }
        let stamp =
            (k.stamp)(&p).ok_or(tr("圧縮ファイルを確認できません。場所とアクセス権を確認してください。", "Cannot verify the archive. Check the location and permissions."))?;
        batch.push(Input {
            src: p,
            stamp: Some(stamp),
        });
    }
    Ok(batch)
}
type Request = (bool, mpsc::SyncSender<Answer>);
thread_local! {static ASK:RefCell<Option<mpsc::Sender<Request>>>=const{RefCell::new(None)};}
fn ask(retry: bool) -> Answer {
    let (tx, rx) = mpsc::sync_channel(1);
    ASK.with(|cell| cell.borrow().as_ref()?.send((retry, tx)).ok())?;
    rx.recv().ok().flatten()
}
fn status(c: i32) -> &'static str {
    match c {
        0 => tr("✓ 完了", "✓ Done"),
        6 => tr("中止", "Stopped"),
        7..=9 => tr("要確認", "Check"),
        _ => tr("失敗", "Failed"),
    }
}
fn detail(o: &Outcome) -> String {
    let mut s = String::from(status(o.code));
    if let Some(p) = &o.output {
        s.push_str(&format!("\n\n{}", p.display()));
    }
    if !o.message.is_empty() {
        s.push_str(&format!("\n\n{}", o.message));
    }
    s
}
unsafe fn process(
    win: &Window,
    quick: bool,
    items: Vec<Input>,
    dst: Option<PathBuf>,
    cfg: &Config,
    k: &Hooks,
    details: &mut Vec<String>,
) -> i32 {
    let h = win.h;
    if dst.as_ref().is_some_and(|p| !local_path(p) || !p.is_dir()) {
        warn(h, tr("利用できる展開先を選択してください。", "Choose an accessible destination."));
        return 3;
    }
    let timer = SetTimer(h, 1, 65, None);
    if timer == 0 {
        warn(h, tr("進捗表示を開始できません。", "Could not start the progress window."));
        return if quick { 4 } else { -1 };
    }
    if !quick {
        for n in 101..=112 {
            if n != 110 {
                EnableWindow(id(h, n), 0);
            }
        }
        visible(h, 114, true);
        visible(h, 221, false);
        visible(h, 110, true);
        label(h, 110, tr("中止", "Stop"));
        color(h, 110, 2);
        label(h, 115, tr("解凍しています", "Extracting"));
        label(h, 116, tr("Esc で中止", "Esc to stop"));
        SetFocus(id(h, 110));
    }
    let stop = Arc::new(AtomicBool::new(false));
    let mut outputs = vec![];
    let mut failures = 0;
    let mut code = 0;
    let mut lines: Vec<_> = items
        .iter()
        .map(|x| localized!("待機\t{}", "Ready\t{}", fname(&x.src)))
        .collect();
    let mut messages = Vec::new();
    details.clear();
    for (i, item) in items.iter().enumerate() {
        let name = fname(&item.src);
        let result = if stop.load(Ordering::Acquire) {
            Outcome {
                code: 6,
                output: None,
                message: tr("未処理", "Skipped").into(),
            }
        } else {
            if quick {
                label(h, 216, &name);
            } else {
                lines[i] = localized!("処理中\t{}", "Active\t{}", name);
                rows(h, 114, &lines, i);
            }
            let mut started = Instant::now();
            let (tx, rx) = mpsc::channel::<Request>();
            let src = item.src.clone();
            let expected = item.stamp;
            let target = dst.clone();
            let bin = cfg.recycle;
            let extract = k.extract;
            let cancelled = Arc::clone(&stop);
            let owner = h as usize;
            let worker = std::thread::spawn(move || {
                ASK.with(|c| c.replace(Some(tx)));
                let outcome = extract(&src, target.as_deref(), expected, bin, &cancelled, ask);
                ASK.with(|c| c.take());
                PostMessageW(owner as HWND, MSG, WAKE, 0);
                outcome
            });
            while !worker.is_finished() {
                if let Ok((retry, reply)) = rx.try_recv() {
                    if quick {
                        ShowWindow(h, SW_HIDE);
                    }
                    let answer = if stop.load(Ordering::Acquire) {
                        None
                    } else {
                        password(if quick { null_mut() } else { h }, &item.src, retry)
                    };
                    let _ = reply.send(answer);
                    started = Instant::now();
                }
                let (done, total) = (k.progress)();
                let pct = (done.saturating_mul(100) / total.max(1)).min(100);
                meter(h, quick, pct as isize);
                let progress = if total == 0 {
                    tr("圧縮ファイルを確認中", "Checking archive").into()
                } else {
                    format!(
                        "{}%    {:.1} / {:.1} MiB",
                        pct,
                        done as f64 / 1048576.,
                        total as f64 / 1048576.
                    )
                };
                label(
                    h,
                    113,
                    &if stop.load(Ordering::Acquire) {
                        tr("中止しています…", "Stopping…").into()
                    } else {
                        localized!("解凍中   {} / {}     {}", "Extracting   {} / {}     {}", i + 1, items.len(), progress)
                    },
                );
                if quick
                    && IsWindowVisible(h) == 0
                    && started.elapsed()
                        >= Duration::from_millis(if pct >= 70 && i + 1 == items.len() {
                            1500
                        } else {
                            900
                        })
                {
                    win.show(110);
                }
                match win.event() {
                    (2 | 110 | -4, _, _) => stop.store(true, Ordering::Release),
                    (-2, _, data) => DragFinish(data as _),
                    _ => {}
                }
            }
            worker.join().unwrap_or_else(|_| Outcome {
                code: 9,
                output: None,
                message: tr("処理結果を確認できません。圧縮ファイルと展開先を確認してください。", "Unknown result. Check the archive and destination.").into(),
            })
        };
        let c = result.code;
        lines[i] = paint::result_line(&result, &name);
        details.push(detail(&result));
        if let Some(p) = result.output {
            outputs.push(p);
        }
        if c != 0 {
            if code == 0 || c >= 7 {
                code = c;
            }
            if c != 6 {
                failures += 1;
                messages.push(format!("{}\n{}", name, details[i]));
            }
            if c >= 7 {
                stop.store(true, Ordering::Release);
            }
        }
    }
    KillTimer(h, timer);
    meter(h, quick, -1);
    if cfg.open && !outputs.is_empty() && code < 7 {
        (k.reveal)(&outputs);
    }
    if quick {
        ShowWindow(h, SW_HIDE);
        if !messages.is_empty() {
            warn(null_mut(), &messages.join("\n\n"));
        }
    } else {
        for n in 101..=112 {
            EnableWindow(id(h, n), 1);
        }
        pending_ui(h, &[]);
        color(h, 110, 0);
        visible(h, 221, false);
        visible(h, 114, true);
        rows(h, 114, &lines, 0);
        let mut summary = localized!("完了 {} 件", "Done: {}", outputs.len());
        if failures != 0 {
            summary.push_str(&localized!("     失敗・要確認 {} 件", "     Failed or needs review: {}", failures));
        }
        if code == 6 || stop.load(Ordering::Acquire) {
            summary.push_str(tr("     中止", "     Stopped"));
        }
        label(h, 113, &summary);
        if let Some(p) = outputs.first() {
            label(h, 119, &localized!("展開先  ›   {}", "Output  ›   {}", p.display()));
        }
        if code >= 7 {
            warn(h, &messages.join("\n\n"));
        }
        SetFocus(id(h, 114));
    }
    code
}

pub(super) unsafe fn main_loop(mode: Mode, mut cfg: Config, hooks: Hooks) -> i32 {
    SetProcessDPIAware();
    let ole = OleInitialize(null());
    struct OleGuard(bool);
    impl Drop for OleGuard {
        fn drop(&mut self) {
            if self.0 {
                unsafe {
                    OleUninitialize();
                }
            }
        }
    }
    let _ole = OleGuard(ole >= 0);
    let mut details = vec![];
    let mut pending = match mode {
        Mode::Quick(files, dst) => {
            let w = Window::new(tr("Dadbazip  /  解凍の進捗", "Dadbazip  /  Extraction progress"), 506, 168, null_mut(), true);
            layout(&w, true);
            let inputs = files
                .into_iter()
                .map(|(src, id)| Input {
                    src,
                    stamp: Some(id),
                })
                .collect();
            return process(&w, true, inputs, dst, &cfg, &hooks, &mut details);
        }
        Mode::Pending(files) => files
            .into_iter()
            .map(|(src, id)| Input {
                src,
                stamp: Some(id),
            })
            .collect(),
        Mode::Normal => vec![],
    };
    let win = Window::new("Dadbazip  /  Rust", W, H, null_mut(), true);
    let h = win.h;
    let mut dest = 105;
    let mut manual = None;
    layout(&win, false);
    let mut tip = tool_hints(h);
    switches(h, &cfg);
    rows(h, 112, &folder_labels(&cfg.folders, false), 0);
    route(h, dest, &manual, &cfg);
    pending_ui(h, &pending);
    win.show(103);
    loop {
        let (n, notification, data) = win.event();
        let mut inputs = vec![];
        match n{
 2=>return 0,
 -4|110=>{if !pending.is_empty(){pending.clear();pending_ui(h,&[]);SetFocus(id(h,103));}}
 -3 if !pending.is_empty()=>if let Some(i)=sel(h,114){if i<pending.len(){pending.remove(i);pending_ui(h,&pending);}},
 101|108 if n==101||dest==107=>{
 let previous=sel(h,112).and_then(|i|cfg.folders.get(i)).map(|x|x.1.clone());
 let Some(fresh)=(hooks.refresh)() else{warn(h,tr("設定を読み込めません。変更せずに終了します。", "Cannot read settings. No changes made."));continue;};
 cfg=fresh;
 settings(h,&mut cfg,&hooks);
 let previous_language = english();
 set_language(cfg.language);
 if previous_language != english() {
     if !tip.is_null() { DestroyWindow(tip); }
     tip = tool_hints(h);
     label(h,101,tr("設定","Settings"));
     label(h,102,tr("ヘルプ","Help"));
     label(h,104,tr("解凍する","Extract"));
     label(h,117,tr("展開先","Destination"));
     label(h,118,tr("フォルダをドロップして登録  ↓","Drop a folder here to save  ↓"));
     label(h,221,tr("ドロップするとすぐに解凍します","Drop to extract immediately"));
     if details.is_empty() || !pending.is_empty() {
         pending_ui(h,&pending);
     } else {
         // Retain the previous run's rows and details in their original language.
         label(h,103,tr("＋  ファイルを選択…","＋  Select files…"));
         label(h,115,tr("圧縮ファイルをここにドロップ","Drop archives here"));
     }
 }
 switches(h,&cfg);
 let i=previous.as_ref().and_then(|p|cfg.folders.iter().position(|x|same(p,&x.1))).unwrap_or(0);
 rows(h,112,&folder_labels(&cfg.folders,false),i);
 if dest==107&&!previous.as_ref().is_some_and(|p|cfg.folders.get(i).is_some_and(|x|same(p,&x.1))){SendMessageW(id(h,112),CB_SETCURSEL,usize::MAX,0);}
 route(h,dest,&manual,&cfg);
 }
 102=>warn(h,tr("設定  Ctrl + ,\nヘルプ  F1\nファイルを選択  Ctrl + O\n中止・待機を解除  Esc\n待機中の選択項目を外す  Delete\n結果の詳細  Enter\n\n通常はドロップするとすぐに解凍します。圧縮ファイルを開いたときは、展開先を確認して「解凍する」を押してください。\nフォルダは「登録先」にドロップすると登録できます。", "Settings  Ctrl + ,\nHelp  F1\nSelect files  Ctrl + O\nStop or clear queue  Esc\nRemove selected pending item  Delete\nView result details  Enter\n\nDropping archives normally starts extraction immediately. Opening archives queues them instead. Choose a destination and click Extract.\nDrop a folder on Saved to add it.")),
 105..=108=>{
 if n==108&&dest!=106{continue;}
 if n==108||n==106&&manual.is_none(){if let Some(p)=browse(h){manual=Some(p);}else{continue;}}
 dest=if n==108{106}else{n};route(h,dest,&manual,&cfg);
 }
 109|111=>{let mut next=cfg.clone();if n==109{next.open=!next.open;}else if turn_bin(h,!next.recycle){next.recycle=!next.recycle;}else{continue;}
 commit(h,&mut cfg,next,&hooks);switches(h,&cfg);}
 112 if notification==CBN_SELCHANGE=>route(h,dest,&manual,&cfg),
 114 if notification==LBN_DBLCLK||notification==0=>{
    if let Some(i)=sel(h,114) {
        if let Some(item)=pending.get(i) { warn(h,&item.src.display().to_string()); }
        else if let Some(msg)=details.get(i){ warn(h,msg); }
    }
 },
 104 if !pending.is_empty()=>inputs=pending.clone(),
 103|-2=>{
 let (files,pt)=if n==103{(choose(h),POINT::default())}else{dropped(data)};
 if files.is_empty(){continue;}
 if n==-2 && over_saved_card(h,pt) {
 let mut next=cfg.clone();
 match add_folders(&mut next.folders,files){
 Err(e)=>warn(h,e),
 Ok(count)=>{let prev=sel(h,112);if commit(h,&mut cfg,next,&hooks){rows(h,112,&folder_labels(&cfg.folders,false),prev.unwrap_or(0));if dest==107&&prev.is_none(){SendMessageW(id(h,112),CB_SETCURSEL,usize::MAX,0);}route(h,dest,&manual,&cfg);label(h,118,&localized!("{} 件を登録しました", "Folders added: {}",count));}}
 }continue;
 }
 match prepare(files,&pending,&hooks){
 Err(e)=>{warn(h,e);continue;}
 Ok(more) if !pending.is_empty()=>{pending.extend(more);pending_ui(h,&pending);continue;}
 Ok(new)=>inputs=new
 }
 }
 _=>continue
 }
        if inputs.is_empty() {
            continue;
        }
        let selected = match dest {
            105 => None,
            106 => manual.clone(),
            _ => sel(h, 112)
                .and_then(|i| cfg.folders.get(i))
                .map(|x| x.1.clone()),
        };
        if dest != 105
            && !selected
                .as_deref()
                .is_some_and(|p| local_path(p) && p.is_dir())
        {
            warn(h, tr("利用できる展開先を選んでください。", "Choose an accessible destination."));
            continue;
        }
        if !(hooks.is_current)() {
            warn(
                h,
                tr("設定が変わりました。設定画面で確認してから、もう一度お試しください。", "Settings changed. Review Settings and try again."),
            );
            continue;
        }
        let rc = process(&win, false, inputs, selected, &cfg, &hooks, &mut details);
        if rc != -1 {
            pending.clear();
        }
        if let Some(fresh) = (hooks.reload)() {
            cfg.keys = fresh.keys;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_absolute_disk_paths() {
        assert!(local_path(Path::new(r"C:\out\資料")));
        for p in [
            r"foo",
            r"C:foo",
            r"\foo",
            r"\\server\share",
            r"\\?\C:\folder",
            r"C:\out\..\foo",
        ] {
            assert!(!local_path(Path::new(p)));
        }
    }
    #[test]
    fn only_duplicate_labels_include_path() {
        let v = vec![
            ("Drop".to_owned(), PathBuf::from(r"C:\foo")),
            ("drop".to_owned(), PathBuf::from(r"C:\bar")),
            ("資料".to_owned(), PathBuf::from(r"C:\third")),
        ];
        let a = folder_labels(&v, false);
        assert!(a[0].ends_with("foo") && a[1].ends_with("bar"));
        assert_eq!(a[2], "資料");
    }
    #[test]
    fn warnings_include_published_path_and_message() {
        let result = Outcome {
            code: 7,
            output: Some(PathBuf::from(r"C:\out\ok")),
            message: "remaining".to_owned(),
        };
        let s = detail(&result);
        assert!(s.contains(status(7)) && s.contains(r"C:\out\ok") && s.contains("remaining"));
    }
    #[test]
    fn no_implicit_password_source() {
        assert!(ask(false).is_none());
    }
}
