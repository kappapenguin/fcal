//! Minimal 2D drawing abstraction shared by the lightweight UI backends.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }

    pub fn cx(&self) -> f32 {
        self.x + self.w / 2.0
    }

    pub fn cy(&self) -> f32 {
        self.y + self.h / 2.0
    }

    pub fn contains(&self, p: (f32, f32)) -> bool {
        p.0 >= self.x && p.0 <= self.right() && p.1 >= self.y && p.1 <= self.bottom()
    }

    pub fn inset(&self, dx: f32, dy: f32) -> Rect {
        Rect::new(
            self.x + dx,
            self.y + dy,
            self.w - dx * 2.0,
            self.h - dy * 2.0,
        )
    }

    pub fn offset(&self, dx: f32, dy: f32) -> Rect {
        Rect::new(self.x + dx, self.y + dy, self.w, self.h)
    }
}

/// `0xRRGGBB`.
pub type Rgb = u32;

pub trait Canvas {
    fn fill_rect(&mut self, r: Rect, color: Rgb, radius: f32);
    fn stroke_rect(&mut self, r: Rect, color: Rgb, radius: f32, width: f32);
    fn line(&mut self, a: (f32, f32), b: (f32, f32), color: Rgb, width: f32);
    fn polyline(&mut self, points: &[(f32, f32)], color: Rgb, width: f32);
    /// Draws text with `top` as the top of the font cell. Returns the drawn width.
    fn text(&mut self, x: f32, top: f32, size: f32, color: Rgb, text: &str) -> f32;
    fn measure(&mut self, size: f32, text: &str) -> f32;
    fn begin_clip(&mut self, r: Rect);
    fn end_clip(&mut self);

    fn text_right(&mut self, right: f32, top: f32, size: f32, color: Rgb, text: &str) -> f32 {
        let w = self.measure(size, text);
        self.text(right - w, top, size, color, text);
        w
    }

    fn text_center(&mut self, cx: f32, top: f32, size: f32, color: Rgb, text: &str) -> f32 {
        let w = self.measure(size, text);
        self.text(cx - w / 2.0, top, size, color, text);
        w
    }
}

pub fn lighten(c: Rgb, amount: u8) -> Rgb {
    let r = (((c >> 16) & 0xFF) as u8).saturating_add(amount);
    let g = (((c >> 8) & 0xFF) as u8).saturating_add(amount);
    let b = ((c & 0xFF) as u8).saturating_add(amount);
    ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

pub fn darken(c: Rgb, amount: u8) -> Rgb {
    let r = (((c >> 16) & 0xFF) as u8).saturating_sub(amount);
    let g = (((c >> 8) & 0xFF) as u8).saturating_sub(amount);
    let b = ((c & 0xFF) as u8).saturating_sub(amount);
    ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}
