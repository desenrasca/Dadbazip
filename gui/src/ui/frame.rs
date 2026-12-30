//! The main window keeps WS_CAPTION and its native caption buttons.
//! Only its top client edge is extended. Dialogs retain their original frame.
use super::*;

pub(super) const BAR: i32 = 31;
pub(super) const STYLE: u32 = WS_MAXIMIZEBOX | WS_THICKFRAME;
pub(super) unsafe fn active(h: HWND) -> bool {
    GetWindowLongW(h, GWL_STYLE) as u32 & WS_MAXIMIZEBOX != 0
}
unsafe fn border() -> i32 {
    GetSystemMetrics(SM_CYSIZEFRAME) + GetSystemMetrics(SM_CXPADDEDBORDER)
}
pub(super) unsafe fn size() -> (i32, i32) {
    (
        px(W) + 2 * (GetSystemMetrics(SM_CXSIZEFRAME) + GetSystemMetrics(SM_CXPADDEDBORDER)),
        px(H) + px(BAR) + border(),
    )
}
pub(super) unsafe fn extend(h: HWND) -> bool {
    let margins = MARGINS {
        cyTopHeight: px(BAR),
        ..Default::default()
    };
    DwmExtendFrameIntoClientArea(h, &margins) >= 0
}
unsafe fn client(h: HWND) -> RECT {
    let mut r = RECT::default();
    GetClientRect(h, &mut r);
    r
}
pub(super) unsafe fn offset(h: HWND) -> i32 {
    ((client(h).right - px(W)) / 2).max(0)
}
pub(super) unsafe fn local(h: HWND, mut area: RECT) -> RECT {
    OffsetRect(&mut area, offset(h), px(BAR));
    area
}
unsafe fn bounds(h: HWND, c: HWND) -> RECT {
    let mut r = RECT::default();
    GetWindowRect(c, &mut r);
    MapWindowPoints(null_mut(), h, &mut r as *mut RECT as *mut POINT, 2);
    r
}
pub(super) unsafe fn layout(h: HWND) {
    if IsIconic(h) != 0 || id(h, 114).is_null() {
        return;
    }
    let r = client(h);
    let dx = offset(h);
    let dy = px(BAR);
    let extra = (r.bottom - px(H) - dy).max(0);
    let left = bounds(h, id(h, 105)).left - px(43);
    let top = bounds(h, id(h, 105)).top - px(231);
    // Shift controls as a group. Preserve combo selection, focus and queue state.
    let delta = dx - left;
    if delta != 0 || top != dy {
        for n in 103..=121 {
            if n == 114 {
                continue;
            }
            let c = id(h, n);
            if c.is_null() {
                continue;
            }
            let a = bounds(h, c);
            SetWindowPos(
                c,
                null_mut(),
                a.left + delta,
                a.top + dy - top,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
    for (n, x, width) in [(101, 235, 36), (102, 194, 36)] {
        MoveWindow(id(h, n), r.right - px(x), px(4), px(width), px(25), 1);
    }
    MoveWindow(
        id(h, 114),
        px(26),
        dy + px(413),
        r.right - 2 * px(26),
        px(145) + extra,
        1,
    );
    MoveWindow(
        id(h, 221),
        dx + px(199),
        dy + px(472) + extra / 2,
        px(214),
        px(26),
        1,
    );
    InvalidateRect(h, null(), 0);
}
pub(super) unsafe fn paint(h: HWND, d: HDC, r: RECT) {
    let bar = px(BAR);
    fill(d, RECT { bottom: bar, ..r }, BG);
    fill(
        d,
        RECT {
            top: bar - 1,
            bottom: bar,
            ..r
        },
        0x243853,
    );
    let icon = GetClassLongPtrW(h, GCLP_HICONSM);
    let size = GetSystemMetrics(SM_CXSMICON);
    DrawIconEx(
        d,
        px(13),
        (bar - size) / 2,
        icon as _,
        size,
        size,
        0,
        null_mut(),
        DI_NORMAL,
    );
    let saved = SaveDC(d);
    SelectObject(d, SendMessageW(id(h, 101), WM_GETFONT, 0, 0) as _);
    SetBkMode(d, TRANSPARENT as _);
    SetTextColor(d, rgb(TEXT));
    let mut label = rect(38, 0, 145, BAR);
    DrawTextW(
        d,
        windows_sys::core::w!("Dadbazip"),
        -1,
        &mut label,
        DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
    );
    RestoreDC(d, saved);
    let mut panel = rect(26, 413, 530, 145);
    panel.top += bar;
    panel.right = r.right - px(26);
    panel.bottom = r.bottom - px(11);
    plate(d, panel, CARD, EDGE, 18);
    let extra = (r.bottom - px(H) - bar).max(0);
    paint::icon(
        d,
        offset(h) + px(174),
        bar + px(484) + extra / 2,
        0xe823,
        BLUE,
    );
}
pub(super) unsafe fn event(h: HWND, m: u32, w: usize, l: isize) -> Option<isize> {
    if !active(h) {
        return None;
    }
    if matches!(
        m,
        WM_NCHITTEST | WM_NCMOUSELEAVE | WM_NCMOUSEMOVE | WM_NCLBUTTONDOWN | WM_NCLBUTTONUP
    ) {
        let mut result = 0;
        if DwmDefWindowProc(h, m, w, l, &mut result) != 0 {
            return Some(result);
        }
    }
    match m {
        WM_NCCALCSIZE if w != 0 && l != 0 => {
            let params = l as *mut NCCALCSIZE_PARAMS;
            let top = (*params).rgrc[0].top;
            DefWindowProcW(h, m, w, l);
            (*params).rgrc[0].top = top + if IsZoomed(h) != 0 { border() } else { 0 };
            Some(0)
        }
        WM_GETMINMAXINFO if l != 0 => {
            DefWindowProcW(h, m, w, l);
            let (x, y) = size();
            (*(l as *mut MINMAXINFO)).ptMinTrackSize = POINT { x, y };
            Some(0)
        }
        WM_SIZE => {
            if w != SIZE_MINIMIZED as usize {
                extend(h);
            }
            layout(h);
            None
        }
        WM_ACTIVATE | WM_DWMCOMPOSITIONCHANGED => {
            extend(h);
            None
        }
        WM_NCHITTEST => {
            let mut p = POINT {
                x: l as i16 as i32,
                y: (l >> 16) as i16 as i32,
            };
            ScreenToClient(h, &mut p);
            let r = client(h);
            if p.x < 0 || p.x >= r.right || p.y < 0 || p.y >= px(BAR) {
                return Some(DefWindowProcW(h, m, w, l));
            }
            if p.y < px(4) && IsZoomed(h) == 0 {
                return Some(if p.x < border() {
                    HTTOPLEFT
                } else if p.x >= r.right - border() {
                    HTTOPRIGHT
                } else {
                    HTTOP
                } as _);
            }
            if p.x < px(36) {
                return Some(HTSYSMENU as _);
            }
            for n in [101, 102] {
                let c = id(h, n);
                if !c.is_null() && PtInRect(&bounds(h, c), p) != 0 {
                    return Some(HTCLIENT as _);
                }
            }
            // Some maximized windows return no DWM hit. Ask Windows for its
            // caption geometry instead of assuming a particular button width.
            if p.x >= r.right - px(154) {
                let hit = DefWindowProcW(h, m, w, l);
                if matches!(hit as u32, HTMINBUTTON | HTMAXBUTTON | HTCLOSE) {
                    return Some(hit);
                }
                let mut info = TITLEBARINFOEX {
                    cbSize: std::mem::size_of::<TITLEBARINFOEX>() as u32,
                    ..Default::default()
                };
                DefWindowProcW(h, WM_GETTITLEBARINFOEX, 0, &mut info as *mut _ as _);
                let mut screen = p;
                ClientToScreen(h, &mut screen);
                for (index, code) in [(2, HTMINBUTTON), (3, HTMAXBUTTON), (5, HTCLOSE)] {
                    if PtInRect(&info.rgrect[index], screen) != 0 {
                        return Some(code as isize);
                    }
                }
            }
            Some(HTCAPTION as _)
        }
        _ => None,
    }
}

// Only the two owner-drawn caption actions use a pointer highlight.
unsafe extern "system" fn action_proc(
    h: HWND,
    m: u32,
    w: usize,
    l: isize,
    key: usize,
    _: usize,
) -> isize {
    match m {
        WM_MOUSEMOVE if GetWindowLongPtrW(h, GWLP_USERDATA) == 0 && IsWindowEnabled(h) != 0 => {
            let mut t = TRACKMOUSEEVENT {
                cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as _,
                dwFlags: TME_LEAVE,
                hwndTrack: h,
                dwHoverTime: 0,
            };
            if TrackMouseEvent(&mut t) != 0 {
                SetWindowLongPtrW(h, GWLP_USERDATA, 1);
                InvalidateRect(h, null(), 0);
            }
        }
        0x02a3 | WM_ENABLE | WM_CANCELMODE => {
            SetWindowLongPtrW(h, GWLP_USERDATA, 0);
            InvalidateRect(h, null(), 0);
        }
        WM_NCDESTROY => {
            RemoveWindowSubclass(h, Some(action_proc), key);
        }
        _ => {}
    }
    DefSubclassProc(h, m, w, l)
}
pub(super) unsafe fn track_actions(h: HWND) {
    for n in [101, 102] {
        SetWindowSubclass(id(h, n), Some(action_proc), 1, 0);
    }
}
