//! Win32 + GDI backend. No GPU, no framework: one window, one backbuffer.

use std::collections::HashMap;
use std::time::Instant;

use windows_sys::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW, CreatePen,
    CreateRectRgn, CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, EndPaint, FillRect,
    GetStockObject, GetTextExtentPoint32W, InvalidateRect, LineTo, MoveToEx, Polyline, RestoreDC,
    RoundRect, SaveDC, ScreenToClient, SelectClipRgn, SelectObject, SetBkMode, SetTextColor,
    TextOutW, UpdateWindow, ANTIALIASED_QUALITY, DEFAULT_CHARSET, DEFAULT_PITCH, DT_CENTER,
    DT_NOPREFIX, DT_RIGHT, DT_SINGLELINE, DT_TOP, FW_NORMAL, HDC, HFONT, HGDIOBJ, HOLLOW_BRUSH,
    PAINTSTRUCT, PS_SOLID, SRCCOPY, TRANSPARENT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::ProcessStatus::EmptyWorkingSet;
use windows_sys::Win32::System::Threading::GetCurrentProcess;
use windows_sys::Win32::UI::HiDpi::{
    GetDpiForSystem, GetDpiForWindow, SetProcessDpiAwarenessContext,
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetClientRect, GetMessageW,
    GetWindowLongPtrW, LoadCursorW, PostQuitMessage, RegisterClassW, SetWindowLongPtrW,
    SetWindowPos, ShowWindow, TranslateMessage, CREATESTRUCTW, CS_HREDRAW, CS_VREDRAW,
    CW_USEDEFAULT, GWLP_USERDATA, IDC_ARROW, MINMAXINFO, MSG, SWP_NOACTIVATE, SWP_NOZORDER,
    SW_SHOW, WM_CHAR, WM_CREATE, WM_DESTROY, WM_DPICHANGED, WM_ERASEBKGND, WM_GETMINMAXINFO,
    WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_PAINT, WM_SIZE,
    WNDCLASSW, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
};

use crate::ui_lite::app::LiteApp;
use crate::ui_lite::canvas::{Canvas, Rect, Rgb};

struct GdiCanvas<'a> {
    hdc: HDC,
    scale: f32,
    fonts: &'a mut HashMap<i32, HFONT>,
    brushes: &'a mut HashMap<Rgb, HGDIOBJ>,
    pens: &'a mut HashMap<(Rgb, i32), HGDIOBJ>,
    cur_font: HFONT,
    cur_color: COLORREF,
    bk_set: bool,
}

impl GdiCanvas<'_> {
    fn px(&self, v: f32) -> i32 {
        (v * self.scale).round() as i32
    }

    fn font(&mut self, size: f32) -> HFONT {
        // Quantise to a small set of sizes: fewer GDI font objects, faster first frame.
        let bucket = [10.0f32, 12.0, 14.0, 17.0, 20.0, 23.0, 28.0, 34.0]
            .into_iter()
            .min_by(|a, b| {
                (size - *a)
                    .abs()
                    .partial_cmp(&(size - *b).abs())
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap_or(size);
        let height = -((bucket * self.scale * 1.28).round() as i32).max(8);
        if let Some(f) = self.fonts.get(&height) {
            return *f;
        }
        let face = if bucket >= 23.0 {
            windows_sys::core::w!("Cambria")
        } else {
            windows_sys::core::w!("Segoe UI")
        };
        let font = unsafe {
            CreateFontW(
                height,
                0,
                0,
                0,
                FW_NORMAL as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET as u32,
                0,
                0,
                ANTIALIASED_QUALITY as u32,
                DEFAULT_PITCH as u32,
                face,
            )
        };
        self.fonts.insert(height, font);
        font
    }

    fn select_font(&mut self, size: f32) {
        let font = self.font(size);
        if font != self.cur_font {
            unsafe {
                SelectObject(self.hdc, font);
            }
            self.cur_font = font;
        }
    }

    fn set_color(&mut self, color: Rgb) {
        let c = Self::color(color);
        if c != self.cur_color {
            unsafe {
                SetTextColor(self.hdc, c);
            }
            self.cur_color = c;
        }
        if !self.bk_set {
            unsafe {
                SetBkMode(self.hdc, TRANSPARENT as i32);
            }
            self.bk_set = true;
        }
    }

    fn brush(&mut self, color: Rgb) -> HGDIOBJ {
        if let Some(b) = self.brushes.get(&color) {
            return *b;
        }
        let b = unsafe { CreateSolidBrush(Self::color(color)) };
        self.brushes.insert(color, b);
        b
    }

    fn pen(&mut self, color: Rgb, width_px: i32) -> HGDIOBJ {
        let key = (color, width_px.max(1));
        if let Some(p) = self.pens.get(&key) {
            return *p;
        }
        let p = unsafe { CreatePen(PS_SOLID, key.1, Self::color(color)) };
        self.pens.insert(key, p);
        p
    }

    fn color(c: Rgb) -> COLORREF {
        ((c & 0xFF) << 16) | (c & 0x00FF00) | ((c >> 16) & 0xFF)
    }

    fn draw_text_aligned(
        &mut self,
        rect: RECT,
        flags: u32,
        top: f32,
        size: f32,
        color: Rgb,
        text: &str,
    ) -> f32 {
        if text.is_empty() {
            return 0.0;
        }
        let wide: Vec<u16> = text.encode_utf16().collect();
        self.select_font(size);
        self.set_color(color);
        let mut r = RECT {
            left: rect.left,
            top: rect.top,
            right: rect.right,
            bottom: rect.bottom.max(self.px(top) + self.px(size * 1.5) + 4),
        };
        unsafe {
            DrawTextW(
                self.hdc,
                wide.as_ptr(),
                wide.len() as i32,
                &mut r,
                flags | DT_TOP | DT_SINGLELINE | DT_NOPREFIX,
            );
        }
        0.0
    }
}

impl Canvas for GdiCanvas<'_> {
    fn fill_rect(&mut self, r: Rect, color: Rgb, radius: f32) {
        let brush = self.brush(color);
        if radius >= 0.5 {
            let pen = self.pen(color, 1);
            unsafe {
                let old_b = SelectObject(self.hdc, brush);
                let old_p = SelectObject(self.hdc, pen);
                let rr = (radius * self.scale * 2.0) as i32;
                RoundRect(
                    self.hdc,
                    self.px(r.x),
                    self.px(r.y),
                    self.px(r.right()),
                    self.px(r.bottom()),
                    rr,
                    rr,
                );
                SelectObject(self.hdc, old_b);
                SelectObject(self.hdc, old_p);
            }
        } else {
            let rect = RECT {
                left: self.px(r.x),
                top: self.px(r.y),
                right: self.px(r.right()),
                bottom: self.px(r.bottom()),
            };
            unsafe {
                FillRect(self.hdc, &rect, brush);
            }
        }
    }

    fn stroke_rect(&mut self, r: Rect, color: Rgb, radius: f32, width: f32) {
        let pen = self.pen(color, self.px(width));
        let brush = unsafe { GetStockObject(HOLLOW_BRUSH) };
        unsafe {
            let old_b = SelectObject(self.hdc, brush);
            let old_p = SelectObject(self.hdc, pen);
            if radius >= 0.5 {
                let rr = (radius * self.scale * 2.0) as i32;
                RoundRect(
                    self.hdc,
                    self.px(r.x),
                    self.px(r.y),
                    self.px(r.right()),
                    self.px(r.bottom()),
                    rr,
                    rr,
                );
            } else {
                MoveToEx(self.hdc, self.px(r.x), self.px(r.y), std::ptr::null_mut());
                LineTo(self.hdc, self.px(r.right()), self.px(r.y));
                LineTo(self.hdc, self.px(r.right()), self.px(r.bottom()));
                LineTo(self.hdc, self.px(r.x), self.px(r.bottom()));
                LineTo(self.hdc, self.px(r.x), self.px(r.y));
            }
            SelectObject(self.hdc, old_b);
            SelectObject(self.hdc, old_p);
        }
    }

    fn line(&mut self, a: (f32, f32), b: (f32, f32), color: Rgb, width: f32) {
        let pen = self.pen(color, self.px(width));
        unsafe {
            let old = SelectObject(self.hdc, pen);
            MoveToEx(self.hdc, self.px(a.0), self.px(a.1), std::ptr::null_mut());
            LineTo(self.hdc, self.px(b.0), self.px(b.1));
            SelectObject(self.hdc, old);
        }
    }

    fn polyline(&mut self, points: &[(f32, f32)], color: Rgb, width: f32) {
        if points.len() < 2 {
            return;
        }
        let pts: Vec<POINT> = points
            .iter()
            .map(|p| POINT {
                x: self.px(p.0),
                y: self.px(p.1),
            })
            .collect();
        let pen = self.pen(color, self.px(width));
        unsafe {
            let old = SelectObject(self.hdc, pen);
            Polyline(self.hdc, pts.as_ptr(), pts.len() as i32);
            SelectObject(self.hdc, old);
        }
    }

    fn text(&mut self, x: f32, top: f32, size: f32, color: Rgb, text: &str) -> f32 {
        if text.is_empty() {
            return 0.0;
        }
        let wide: Vec<u16> = text.encode_utf16().collect();
        self.select_font(size);
        self.set_color(color);
        let mut extent = SIZE { cx: 0, cy: 0 };
        unsafe {
            TextOutW(
                self.hdc,
                self.px(x),
                self.px(top),
                wide.as_ptr(),
                wide.len() as i32,
            );
            GetTextExtentPoint32W(self.hdc, wide.as_ptr(), wide.len() as i32, &mut extent);
        }
        extent.cx as f32 / self.scale
    }

    fn measure(&mut self, size: f32, text: &str) -> f32 {
        if text.is_empty() {
            return 0.0;
        }
        let wide: Vec<u16> = text.encode_utf16().collect();
        self.select_font(size);
        let mut extent = SIZE { cx: 0, cy: 0 };
        unsafe {
            GetTextExtentPoint32W(self.hdc, wide.as_ptr(), wide.len() as i32, &mut extent);
        }
        extent.cx as f32 / self.scale
    }

    fn text_center(&mut self, cx: f32, top: f32, size: f32, color: Rgb, text: &str) -> f32 {
        let px_cx = self.px(cx);
        let rect = RECT {
            left: px_cx - 2000,
            top: self.px(top),
            right: px_cx + 2000,
            bottom: 0,
        };
        self.draw_text_aligned(rect, DT_CENTER, top, size, color, text)
    }

    fn text_right(&mut self, right: f32, top: f32, size: f32, color: Rgb, text: &str) -> f32 {
        let rect = RECT {
            left: 0,
            top: self.px(top),
            right: self.px(right),
            bottom: 0,
        };
        self.draw_text_aligned(rect, DT_RIGHT, top, size, color, text)
    }

    fn begin_clip(&mut self, r: Rect) {
        let rgn = unsafe {
            CreateRectRgn(
                self.px(r.x),
                self.px(r.y),
                self.px(r.right()),
                self.px(r.bottom()),
            )
        };
        unsafe {
            SaveDC(self.hdc);
            SelectClipRgn(self.hdc, rgn);
            DeleteObject(rgn);
        }
    }

    fn end_clip(&mut self) {
        unsafe {
            RestoreDC(self.hdc, -1);
        }
    }
}

fn scale_for(hwnd: HWND) -> f32 {
    unsafe { GetDpiForWindow(hwnd) as f32 / 96.0 }
}

fn low_word(v: usize) -> i32 {
    (v as u32 & 0xFFFF) as u16 as i16 as i32
}

fn high_word(v: usize) -> i32 {
    ((v as u32 >> 16) & 0xFFFF) as u16 as i16 as i32
}

unsafe fn app_ptr(hwnd: HWND) -> *mut LiteApp {
    GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut LiteApp
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_CREATE => {
            let cs = &*(lp as *const CREATESTRUCTW);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
            0
        }
        WM_PAINT => {
            let ptr = app_ptr(hwnd);
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut rc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rc);
            let w = rc.right - rc.left;
            let h = rc.bottom - rc.top;
            if !ptr.is_null() && w > 0 && h > 0 {
                let app = &mut *ptr;
                app.phase("paint_enter");
                let mem = CreateCompatibleDC(hdc);
                let bmp = CreateCompatibleBitmap(hdc, w, h);
                let old = SelectObject(mem, bmp);
                let mut fonts: HashMap<i32, HFONT> = HashMap::new();
                let mut brushes: HashMap<Rgb, HGDIOBJ> = HashMap::new();
                let mut pens: HashMap<(Rgb, i32), HGDIOBJ> = HashMap::new();
                {
                    let mut canvas = GdiCanvas {
                        hdc: mem,
                        scale: scale_for(hwnd),
                        fonts: &mut fonts,
                        brushes: &mut brushes,
                        pens: &mut pens,
                        cur_font: std::ptr::null_mut(),
                        cur_color: u32::MAX,
                        bk_set: false,
                    };
                    app.draw(&mut canvas);
                }
                for (_, font) in fonts {
                    DeleteObject(font);
                }
                for (_, brush) in brushes {
                    DeleteObject(brush);
                }
                for (_, pen) in pens {
                    DeleteObject(pen);
                }
                app.phase("paint_drawn");
                BitBlt(hdc, 0, 0, w, h, mem, 0, 0, SRCCOPY);
                SelectObject(mem, old);
                DeleteObject(bmp);
                DeleteDC(mem);
                app.phase("paint_blit");
                if !app.startup_logged {
                    app.after_first_paint();
                    EmptyWorkingSet(GetCurrentProcess());
                }
            }
            EndPaint(hwnd, &ps);
            0
        }
        WM_SIZE => {
            let ptr = app_ptr(hwnd);
            if !ptr.is_null() {
                let scale = scale_for(hwnd);
                let w = low_word(lp as usize) as f32 / scale;
                let h = high_word(lp as usize) as f32 / scale;
                (*ptr).resize(w, h);
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_MOUSEMOVE => {
            let ptr = app_ptr(hwnd);
            if !ptr.is_null() {
                let scale = scale_for(hwnd);
                (*ptr).pointer_move(
                    low_word(lp as usize) as f32 / scale,
                    high_word(lp as usize) as f32 / scale,
                );
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_LBUTTONDOWN => {
            let ptr = app_ptr(hwnd);
            if !ptr.is_null() {
                let scale = scale_for(hwnd);
                SetCapture(hwnd);
                (*ptr).pointer_down(
                    low_word(lp as usize) as f32 / scale,
                    high_word(lp as usize) as f32 / scale,
                );
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_LBUTTONUP => {
            let ptr = app_ptr(hwnd);
            if !ptr.is_null() {
                let scale = scale_for(hwnd);
                ReleaseCapture();
                (*ptr).pointer_up(
                    low_word(lp as usize) as f32 / scale,
                    high_word(lp as usize) as f32 / scale,
                );
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_MOUSEWHEEL => {
            let ptr = app_ptr(hwnd);
            if !ptr.is_null() {
                let delta = high_word(wp) as f32 / 120.0;
                let mut pt = POINT {
                    x: low_word(lp as usize),
                    y: high_word(lp as usize),
                };
                ScreenToClient(hwnd, &mut pt);
                let scale = scale_for(hwnd);
                (*ptr).wheel(delta, pt.x as f32 / scale, pt.y as f32 / scale);
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_CHAR => {
            let ptr = app_ptr(hwnd);
            if !ptr.is_null() {
                if let Some(ch) = char::from_u32(wp as u32) {
                    (*ptr).key_char(ch);
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            }
            0
        }
        WM_KEYDOWN => {
            let ptr = app_ptr(hwnd);
            if !ptr.is_null() && wp as u32 == 0x1B {
                (*ptr).escape();
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_GETMINMAXINFO => {
            let scale = scale_for(hwnd);
            let mmi = &mut *(lp as *mut MINMAXINFO);
            mmi.ptMinTrackSize.x = (340.0 * scale) as i32;
            mmi.ptMinTrackSize.y = (560.0 * scale) as i32;
            0
        }
        WM_DPICHANGED => {
            let suggested = &*(lp as *const RECT);
            SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                suggested.left,
                suggested.top,
                suggested.right - suggested.left,
                suggested.bottom - suggested.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            0
        }
        WM_ERASEBKGND => 1,
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

pub fn run() {
    let started = Instant::now();
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let app = Box::into_raw(Box::new(LiteApp::new(started)));
        (*app).phase("start");
        let hinst = GetModuleHandleW(std::ptr::null());
        let cls = windows_sys::core::w!("fcal_window");
        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wndproc),
            hInstance: hinst,
            hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
            lpszClassName: cls,
            ..std::mem::zeroed()
        };
        RegisterClassW(&wc);
        (*app).phase("class");
        let scale = GetDpiForSystem() as f32 / 96.0;
        let w = (430.0 * scale) as i32 + 16;
        let h = (820.0 * scale) as i32 + 39;
        let hwnd = CreateWindowExW(
            0,
            cls,
            windows_sys::core::w!("fcal"),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            w,
            h,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinst,
            app as *mut core::ffi::c_void,
        );
        (*app).phase("created");
        if hwnd.is_null() {
            return;
        }
        // Match the window chrome to the warm dark UI where supported.
        let dark: i32 = 1;
        let _ = DwmSetWindowAttribute(hwnd, 20, &dark as *const i32 as *const core::ffi::c_void, 4);
        let caption: u32 = 0x000C1012;
        let _ = DwmSetWindowAttribute(
            hwnd,
            35,
            &caption as *const u32 as *const core::ffi::c_void,
            4,
        );
        let border: u32 = 0x0028475A;
        let _ = DwmSetWindowAttribute(
            hwnd,
            36,
            &border as *const u32 as *const core::ffi::c_void,
            4,
        );
        ShowWindow(hwnd, SW_SHOW);
        (*app).phase("shown");
        UpdateWindow(hwnd);
        (*app).phase("updated");
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        drop(Box::from_raw(app));
    }
}
