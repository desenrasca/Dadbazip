use super::*;
use windows_sys::Win32::Graphics::GdiPlus as gp;

/// Held for the lifetime of each native window, including nested dialogs.
pub(super) struct Paint(usize);
impl Paint {
    pub(super) unsafe fn new() -> Self {
        let mut token = 0;
        let input = gp::GdiplusStartupInput {
            GdiplusVersion: 1,
            SuppressExternalCodecs: 1,
            ..Default::default()
        };
        if gp::GdiplusStartup(&mut token, &input, null_mut()) != 0 {
            token = 0;
        }
        Self(token)
    }
}
impl Drop for Paint {
    fn drop(&mut self) {
        if self.0 != 0 {
            unsafe { gp::GdiplusShutdown(self.0) }
        }
    }
}

unsafe fn draw(
    d: HDC,
    c: u32,
    op: impl FnOnce(*mut gp::GpGraphics, *mut gp::GpBrush) -> bool,
) -> bool {
    let mut g = null_mut();
    if gp::GdipCreateFromHDC(d, &mut g) != 0 {
        return false;
    }
    gp::GdipSetSmoothingMode(g, gp::SmoothingModeAntiAlias);
    let mut b = null_mut();
    let ok = if gp::GdipCreateSolidFill(c | 0xff000000, &mut b) == 0 {
        let ok = op(g, b.cast());
        gp::GdipDeleteBrush(b.cast());
        ok
    } else {
        false
    };
    gp::GdipDeleteGraphics(g);
    ok
}
pub(super) unsafe fn panel(d: HDC, r: RECT, c: u32, b: u32, radius: i32) -> bool {
    draw(d, c, |g, brush| {
        let mut path = null_mut();
        if gp::GdipCreatePath(gp::FillModeAlternate, &mut path) != 0 {
            return false;
        }
        let size = (px(radius).min(r.right - r.left).min(r.bottom - r.top) - 1).max(1) as f32;
        let (l, t, x, y) = (
            r.left as f32,
            r.top as f32,
            (r.right - 1) as f32 - size,
            (r.bottom - 1) as f32 - size,
        );
        for (a, xx, yy) in [(180., l, t), (270., x, t), (0., x, y), (90., l, y)] {
            gp::GdipAddPathArc(path, xx, yy, size, size, a, 90.);
        }
        gp::GdipClosePathFigure(path);
        let ok = gp::GdipFillPath(g, brush, path) == 0;
        let mut pen = null_mut();
        if gp::GdipCreatePen1(b | 0xff000000, 1., gp::UnitPixel, &mut pen) == 0 {
            gp::GdipDrawPath(g, pen, path);
            gp::GdipDeletePen(pen);
        }
        gp::GdipDeletePath(path);
        ok
    })
}
pub(super) unsafe fn shape(d: HDC, p: &[POINT], c: u32) -> bool {
    let pts: Vec<_> = p
        .iter()
        .map(|v| gp::PointF {
            X: v.x as f32,
            Y: v.y as f32,
        })
        .collect();
    draw(d, c, |g, b| {
        gp::GdipFillPolygon2(g, b, pts.as_ptr(), pts.len() as i32) == 0
    })
}

pub(super) unsafe fn icon(d: HDC, x: i32, cy: i32, ch: u16, c: u32) {
    if ch == 0xe8b7 || ch == 0xe8da {
        let part = |p: &[(i32, i32)], color| {
            let v: Vec<_> = p
                .iter()
                .map(|&(a, b)| POINT {
                    x: x + px(a),
                    y: cy + px(b) - px(10),
                })
                .collect();
            shape(d, &v, color);
        };
        let tint = if c == TEXT { 0x76caff } else { c };
        part(&[(2, 4), (8, 4), (10, 6), (18, 6), (18, 16), (2, 16)], tint);
        part(
            &[(3, 5), (8, 5), (10, 7), (17, 7), (17, 15), (3, 15)],
            if c == BLUE { CARD } else { 0x192c47 },
        );
        if ch == 0xe8da {
            part(&[(2, 16), (5, 9), (20, 9), (17, 16)], tint);
        }
        return;
    }
    let f = CreateFontW(
        -px(16),
        0,
        0,
        0,
        400,
        0,
        0,
        0,
        DEFAULT_CHARSET as _,
        0,
        0,
        CLEARTYPE_QUALITY as _,
        0,
        wz("Segoe MDL2 Assets").as_ptr(),
    );
    if f.is_null() {
        return;
    }
    let old = SelectObject(d, f);
    let ink = SetTextColor(d, rgb(c));
    let mode = SetBkMode(d, TRANSPARENT as _);
    let mut r = RECT {
        left: x,
        top: cy - px(11),
        right: x + px(20),
        bottom: cy + px(11),
    };
    DrawTextW(
        d,
        &ch,
        1,
        &mut r,
        DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
    );
    SetBkMode(d, mode);
    SetTextColor(d, ink);
    SelectObject(d, old);
    DeleteObject(f);
}
pub(super) unsafe fn caption(d: HDC, mut r: RECT, n: u32, s: &str, ink: u32) {
    let glyph = match n {
        101 => 0xe713,
        102 => 0xe897,
        103 => 0xe710,
        104 => 0xe896,
        105..=107 if s.starts_with('✓') => 0xe73e,
        105 => 0xe8b7,
        106 => 0xe8da,
        107 => 0xe734,
        109 if s.starts_with('☑') => 0xe73a,
        109 => 0xe739,
        111 | 236 if s.starts_with('☑') => 0xe74d,
        111 | 236 => 0xea18,
        _ => 0,
    };
    // The HWND retains its accessible name. Only the visible caption is a glyph.
    if matches!(n, 101 | 102) {
        let tint = if ink == TEXT { BLUE } else { ink };
        icon(d, (r.right - px(20)) / 2, (r.top + r.bottom) / 2, glyph, tint);
        return;
    }
    let label = if glyph != 0 && n != 104 {
        s.split_once("  ").map_or(s, |(_, rest)| rest)
    } else {
        s
    };
    let v = wz(label);
    let mut align = DT_CENTER;
    if glyph != 0 {
        let mut sz = SIZE::default();
        GetTextExtentPoint32W(d, v.as_ptr(), v.len() as i32 - 1, &mut sz);
        let gap = px(25);
        let x = if n == 109 {
            px(3)
        } else if n == 111 {
            px(13)
        } else {
            ((r.right - sz.cx - gap) / 2).max(px(2))
        };
        let tint = if n == 109 && s.starts_with('☑') && ink == TEXT {
            BLUE
        } else {
            ink
        };
        icon(d, x, (r.top + r.bottom) / 2, glyph, tint);
        r.left = x + gap;
        align = DT_LEFT;
    } else {
        r.left += px(4)
    }
    r.right -= px(3);
    DrawTextW(
        d,
        v.as_ptr(),
        -1,
        &mut r,
        align | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS,
    );
}

pub(super) fn result_line(o: &Outcome, name: &str) -> String {
    let note = match (o.code, o.output.as_deref()) {
        (0, Some(path)) => format!("→  {}", fname(path)),
        (7..=9, _) => tr("詳細を確認してください", "See details").to_owned(),
        _ => o.message.lines().next().unwrap_or("").to_owned(),
    };
    format!("{}\t{}\t{}", status(o.code), name, note)
}

/// The native list retains keyboard navigation, accessible text and selection.
pub(super) unsafe fn row(it: &DRAWITEMSTRUCT) {
    let d = it.hDC;
    let r = it.rcItem;
    let selected = it.itemState & ODS_SELECTED != 0;
    fill(d, r, if selected { 0x213959 } else { CARD });
    let idx = it.itemID as usize;
    if it.itemID == u32::MAX {
        return;
    }
    let h = it.hwndItem;
    let len = SendMessageW(h, LB_GETTEXTLEN, idx, 0);
    if !(1..=65536).contains(&len) {
        return;
    }
    // The strings belong to this UI thread and cannot change between these calls.
    let mut buf = vec![0u16; len as usize + 1];
    let n = SendMessageW(h, LB_GETTEXT, idx, buf.as_mut_ptr() as _);
    if n < 0 {
        return;
    }
    let s = String::from_utf16_lossy(&buf[..n as usize]);
    let mut parts = s.splitn(3, '\t');
    let tag = parts.next().unwrap_or("");
    let name = parts.next().unwrap_or("");
    let note = parts.next().unwrap_or("");
    let (glyph, ink, bg) = match tag {
        "✓ 完了" | "✓ Done" => (0xe73e, 0x63f2c7, 0x153c46),
        "失敗" | "Failed" => (0xe783, ALERT, 0x452b40),
        "中止" | "Stopped" => (0xe711, 0xffcd83, 0x403546),
        "要確認" | "Check" => (0xe7ba, 0xffcd83, 0x403546),
        "処理中" | "Active" => (0xe895, BLUE, 0x153b60),
        _ => (0xe823, 0xadd7ff, 0x253e5b),
    };
    let tag = tag.trim_start_matches("✓ ");
    let saved = SaveDC(d);
    SelectObject(d, SendMessageW(h, WM_GETFONT, 0, 0) as _);
    SetBkMode(d, TRANSPARENT as _);
    let cy = (r.top + r.bottom) / 2;
    let mut tagbox = RECT {
        left: px(6),
        top: cy - px(11),
        right: px(99),
        bottom: cy + px(11),
    };
    plate(d, tagbox, bg, bg, 16);
    icon(d, px(13), cy, glyph, ink);
    tagbox.left = px(34);
    SetTextColor(d, rgb(ink));
    DrawTextW(
        d,
        wz(tag).as_ptr(),
        -1,
        &mut tagbox,
        DT_CENTER | DT_SINGLELINE | DT_VCENTER,
    );
    let mut area = RECT {
        left: px(110),
        right: r.right - px(10),
        ..r
    };
    if !note.is_empty() {
        let mut note_box = RECT {
            left: px(316),
            right: r.right - px(28),
            ..r
        };
        area.right = note_box.left - px(10);
        SetTextColor(d, rgb(SUB));
        DrawTextW(
            d,
            wz(note).as_ptr(),
            -1,
            &mut note_box,
            DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS,
        );
        let mut more = RECT {
            left: r.right - px(23),
            right: r.right - px(4),
            ..r
        };
        DrawTextW(
            d,
            wz("›").as_ptr(),
            -1,
            &mut more,
            DT_CENTER | DT_SINGLELINE | DT_VCENTER,
        );
    }
    SetTextColor(d, rgb(TEXT));
    DrawTextW(
        d,
        wz(name).as_ptr(),
        -1,
        &mut area,
        DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS,
    );
    if it.itemState & ODS_FOCUS != 0 {
        DrawFocusRect(d, &r);
    }
    RestoreDC(d, saved);
}
/// Compose the opaque control in memory so GDI+ never reads the screen surface.
pub(super) unsafe fn item(it: &DRAWITEMSTRUCT) {
    let draw = |i: &DRAWITEMSTRUCT| {
        if i.CtlType == ODT_LISTBOX && i.CtlID == 114 {
            row(i)
        } else {
            draw_button(i)
        }
    };
    let r = it.rcItem;
    let (ww, hh) = (r.right - r.left, r.bottom - r.top);
    let dc = CreateCompatibleDC(it.hDC);
    if dc.is_null() {
        return draw(it);
    }
    let bmp = CreateCompatibleBitmap(it.hDC, ww, hh);
    if bmp.is_null() {
        DeleteDC(dc);
        return draw(it);
    }
    let prev = SelectObject(dc, bmp);
    if prev.is_null() || prev as isize == -1 {
        DeleteObject(bmp);
        DeleteDC(dc);
        return draw(it);
    }
    let mut off = *it;
    off.hDC = dc;
    off.rcItem = RECT {
        left: 0,
        top: 0,
        right: ww,
        bottom: hh,
    };
    draw(&off);
    let ok = BitBlt(it.hDC, r.left, r.top, ww, hh, dc, 0, 0, SRCCOPY);
    SelectObject(dc, prev);
    DeleteObject(bmp);
    DeleteDC(dc);
    if ok == 0 {
        draw(it)
    }
}
