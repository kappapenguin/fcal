use std::path::PathBuf;
use std::time::Instant;

use crate::calc::calculate::{self, Calc, Panel, ValueView};
use crate::calc::expr::AngleMode;
use crate::calc::graph;
use crate::calc::history::{self, Entry, History};
use crate::calc::num::Num;
use crate::edit::Editor;
use crate::keys::{Key, KeyDef, Kind, Label, NUMERIC_ROW, ROWS};
use crate::mathfmt;
use crate::ui_lite::canvas::{darken, lighten, Canvas, Rect, Rgb};

const BG: Rgb = 0x12100C;
const PANEL: Rgb = 0x211A12;
const DISPLAY_BG: Rgb = 0x0B0906;
const MID: Rgb = 0x33281B;
const BORDER: Rgb = 0x5A4728;
const TEXT: Rgb = 0xFFFFFF;
const MUTED: Rgb = 0xC9B994;
const ACCENT: Rgb = 0xD9A441;
const RED: Rgb = 0xD97A5A;
const CURVE: Rgb = 0xE8A94F;
const NUM_KEY: Rgb = 0x3B2F1E;
const NUM_KEY_EDGE: Rgb = 0x6B5330;
const FN_KEY: Rgb = 0x241D14;
const FN_KEY_EDGE: Rgb = 0x4A3B25;
const OP_KEY: Rgb = 0x2B4038;
const OP_KEY_EDGE: Rgb = 0x4E7263;
const AC_KEY: Rgb = 0x6B2A20;
const AC_KEY_EDGE: Rgb = 0x9A4A36;
const EQ_KEY: Rgb = 0x8A5A22;
const EQ_KEY_EDGE: Rgb = 0xC08A3A;
const EQ_TEXT: Rgb = 0xFFFFFF;

const DISPLAY_H: f32 = 216.0;
const EXPR_Y: f32 = 30.0;
const EXPR_H: f32 = 76.0;
const RESULT_TOP: f32 = 112.0;
const GAP: f32 = 5.0;
const PAD: f32 = 8.0;
const DIVIDER_GAP: f32 = 10.0;
const ROW_H: f32 = 26.0;
const HIST_W: f32 = 360.0;
const HIST_H: f32 = 460.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GraphBtn {
    Fit,
    Reset,
    ZoomIn,
    ZoomOut,
}

pub struct GraphState {
    pub x_min: f64,
    pub x_max: f64,
    pub y_min: f64,
    pub y_max: f64,
    pub auto_y: bool,
}

impl Default for GraphState {
    fn default() -> Self {
        Self {
            x_min: -10.0,
            x_max: 10.0,
            y_min: -6.0,
            y_max: 6.0,
            auto_y: true,
        }
    }
}

/// Latest typesetting layout cached between frames so pointer hits can map
/// back into caret positions without re-measuring.
struct DisplayView {
    layout: mathfmt::DisplayLayout,
    x: f32,
    baseline: f32,
    shift: f32,
}

/// Hit-testable keypad geometry for the current window size.
struct KeyGrid {
    keys: Vec<(Rect, KeyDef)>,
    x0: f32,
    w: f32,
    divider_y: Option<f32>,
}

/// Adapter exposing Canvas measure to the mathfmt layout engine.
struct CanvasMetrics<'a, C: Canvas> {
    c: &'a mut C,
}

impl<C: Canvas> mathfmt::Metrics for CanvasMetrics<'_, C> {
    fn width(&mut self, size: f32, text: &str) -> f32 {
        self.c.measure(size, text)
    }
}

pub struct LiteApp {
    editor: Editor,
    display_view: Option<DisplayView>,
    angle: AngleMode,
    decimal_mode: bool,
    ans: Option<Num>,
    calc: Option<Calc>,
    error: Option<String>,
    history: History,
    history_path: PathBuf,
    history_loaded: bool,
    show_history: bool,
    show_graph: bool,
    graph: GraphState,
    hover: Option<Key>,
    pressed: Option<Key>,
    history_scroll: f32,
    dragging_graph: bool,
    drag_last: (f32, f32),
    mouse: (f32, f32),
    w: f32,
    h: f32,
    started: Instant,
    pub(crate) startup_logged: bool,
}

impl LiteApp {
    pub fn new(started: Instant) -> Self {
        let history_path = history::history_path();
        Self {
            editor: Editor::new(),
            display_view: None,
            angle: AngleMode::Deg,
            decimal_mode: false,
            ans: None,
            calc: None,
            error: None,
            history: History::default(),
            history_path,
            history_loaded: false,
            show_history: false,
            show_graph: false,
            graph: GraphState::default(),
            hover: None,
            pressed: None,
            history_scroll: 0.0,
            dragging_graph: false,
            drag_last: (0.0, 0.0),
            mouse: (-1.0, -1.0),
            w: 430.0,
            h: 820.0,
            started,
            startup_logged: false,
        }
    }

    pub fn resize(&mut self, w: f32, h: f32) {
        self.w = w.max(200.0);
        self.h = h.max(300.0);
    }

    pub fn phase(&self, label: &str) {
        if let Some(path) = std::env::var_os("FCAL_PHASE_LOG") {
            use std::io::Write;
            if let Ok(mut f) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
            {
                let _ = writeln!(
                    f,
                    "{} {:.2}",
                    label,
                    self.started.elapsed().as_secs_f64() * 1000.0
                );
            }
        }
    }

    fn ensure_history(&mut self) {
        if self.history_loaded {
            return;
        }
        self.history = History::load_from(&self.history_path);
        self.history_loaded = true;
    }

    pub fn after_first_paint(&mut self) {
        if self.startup_logged {
            return;
        }
        self.startup_logged = true;
        if let Some(path) = std::env::var_os("FCAL_STARTUP_LOG") {
            let ms = self.started.elapsed().as_secs_f64() * 1000.0;
            let _ = std::fs::write(path, format!("{ms:.2}\n"));
        }
        // Keep the first frame free of disk I/O; history is only needed after this.
        self.ensure_history();
    }

    fn graph_height(&self) -> f32 {
        if !self.show_graph {
            return 0.0;
        }
        let available = (self.h - DISPLAY_H - 230.0).max(140.0);
        (self.h * 0.32).clamp(170.0, 320.0).min(available)
    }

    fn keypad_rect(&self) -> Rect {
        Rect::new(
            0.0,
            DISPLAY_H,
            self.w,
            (self.h - DISPLAY_H - self.graph_height()).max(120.0),
        )
    }

    fn graph_panel_rect(&self) -> Option<Rect> {
        if !self.show_graph {
            return None;
        }
        let gh = self.graph_height();
        Some(Rect::new(0.0, self.h - gh, self.w, gh))
    }

    fn history_rect(&self) -> Option<Rect> {
        if !self.show_history {
            return None;
        }
        let w = HIST_W.min(self.w - 16.0);
        let h = HIST_H.min(self.h - 40.0);
        Some(Rect::new((self.w - w) / 2.0, (self.h - h) / 2.0, w, h))
    }

    fn key_grid(&self) -> KeyGrid {
        let kp = self.keypad_rect();
        let grid_w = (kp.w - PAD * 2.0).clamp(160.0, 560.0);
        let rows = ROWS.len() as f32;
        let avail_h = (kp.h - PAD * 2.0 - GAP * (rows - 1.0) - DIVIDER_GAP).max(120.0);
        let total_weight: f32 = ROWS.iter().map(|row| row.weight).sum();
        let unit = avail_h / total_weight;
        let x0 = kp.x + (kp.w - grid_w) / 2.0;
        let mut y = kp.y + PAD;
        let mut keys = Vec::with_capacity(44);
        let mut divider_y = None;
        for (r, row) in ROWS.iter().enumerate() {
            if r == NUMERIC_ROW {
                divider_y = Some(y + DIVIDER_GAP * 0.5);
                y += DIVIDER_GAP;
            }
            let cols = row.keys.len() as f32;
            let key_w = ((grid_w - GAP * (cols - 1.0)) / cols).max(24.0);
            let key_h = unit * row.weight;
            for (col, def) in row.keys.iter().enumerate() {
                keys.push((
                    Rect::new(x0 + col as f32 * (key_w + GAP), y, key_w, key_h),
                    *def,
                ));
            }
            y += key_h + GAP;
        }
        KeyGrid {
            keys,
            x0,
            w: grid_w,
            divider_y,
        }
    }

    fn key_rects(&self) -> Vec<(Rect, KeyDef)> {
        self.key_grid().keys
    }

    fn graph_header_buttons(&self, panel: Rect) -> [(Rect, GraphBtn); 4] {
        let y = panel.y + 4.0;
        let h = 20.0;
        let rx = panel.right() - 8.0;
        let zoom_w = 24.0;
        let plus = Rect::new(rx - zoom_w, y, zoom_w, h);
        let minus = Rect::new(plus.x - zoom_w - 4.0, y, zoom_w, h);
        let fit = Rect::new(minus.x - 34.0 - 4.0, y, 34.0, h);
        let reset = Rect::new(fit.x - 46.0 - 4.0, y, 46.0, h);
        [
            (fit, GraphBtn::Fit),
            (reset, GraphBtn::Reset),
            (plus, GraphBtn::ZoomIn),
            (minus, GraphBtn::ZoomOut),
        ]
    }

    fn graph_plot_rect(&self, panel: Rect) -> Rect {
        Rect::new(
            panel.x + PAD,
            panel.y + 28.0,
            panel.w - PAD * 2.0,
            panel.h - 28.0 - PAD,
        )
    }

    fn graph_expr(&self) -> Result<Option<crate::calc::expr::Expr>, String> {
        if self.editor.trim().is_empty() {
            return Ok(None);
        }
        calculate::parse_expression(self.editor.trim()).map(Some)
    }

    // ---------------------------------------------------------------- input

    pub fn pointer_move(&mut self, x: f32, y: f32) {
        self.mouse = (x, y);
        if self.dragging_graph {
            if let Some(panel) = self.graph_panel_rect() {
                let plot = self.graph_plot_rect(panel);
                if plot.h > 0.0 {
                    let dx = x - self.drag_last.0;
                    let dy = y - self.drag_last.1;
                    let xs = self.graph.x_max - self.graph.x_min;
                    let ys = self.graph.y_max - self.graph.y_min;
                    self.graph.x_min -= dx as f64 / plot.w as f64 * xs;
                    self.graph.x_max -= dx as f64 / plot.w as f64 * xs;
                    if dy.abs() > 0.01 {
                        self.graph.y_min += dy as f64 / plot.h as f64 * ys;
                        self.graph.y_max += dy as f64 / plot.h as f64 * ys;
                        self.graph.auto_y = false;
                    }
                }
            }
            self.drag_last = (x, y);
        }
        self.hover = self
            .key_rects()
            .into_iter()
            .find(|(r, _)| r.contains((x, y)))
            .map(|(_, def)| def.key);
    }

    pub fn pointer_down(&mut self, x: f32, y: f32) {
        self.mouse = (x, y);
        self.hover = None;

        if let Some(hist) = self.history_rect() {
            if hist.contains((x, y)) {
                self.handle_history_click(hist, x, y);
                return;
            }
            self.show_history = false;
        }

        if (EXPR_Y..=EXPR_Y + EXPR_H).contains(&y) {
            if let Some(view) = &self.display_view {
                let index = view
                    .layout
                    .caret_at(x - view.x - view.shift, y - view.baseline);
                self.editor.set_caret(index);
                return;
            }
        }

        if let Some(panel) = self.graph_panel_rect() {
            for (rect, btn) in self.graph_header_buttons(panel) {
                if rect.contains((x, y)) {
                    match btn {
                        GraphBtn::Fit => self.graph.auto_y = true,
                        GraphBtn::Reset => self.graph = GraphState::default(),
                        GraphBtn::ZoomIn => self.zoom_graph(0.75, None),
                        GraphBtn::ZoomOut => self.zoom_graph(1.35, None),
                    }
                    return;
                }
            }
            let plot = self.graph_plot_rect(panel);
            if plot.contains((x, y)) {
                self.dragging_graph = true;
                self.drag_last = (x, y);
                return;
            }
        }

        for (rect, def) in self.key_rects() {
            if rect.contains((x, y)) {
                self.pressed = Some(def.key);
                self.hover = Some(def.key);
                return;
            }
        }
    }

    pub fn pointer_up(&mut self, x: f32, y: f32) {
        self.dragging_graph = false;
        if let Some(key) = self.pressed.take() {
            let hit = self
                .key_rects()
                .into_iter()
                .find(|(r, def)| r.contains((x, y)) && def.key == key);
            if let Some((_, def)) = hit {
                self.handle_key(def.key);
            }
        }
        self.hover = self
            .key_rects()
            .into_iter()
            .find(|(r, _)| r.contains((x, y)))
            .map(|(_, def)| def.key);
    }

    pub fn wheel(&mut self, dy: f32, x: f32, y: f32) {
        if let Some(hist) = self.history_rect() {
            if hist.contains((x, y)) {
                let list_h = hist.h - 48.0;
                let max = (self.history.entries.len() as f32 * ROW_H - list_h).max(0.0);
                self.history_scroll = (self.history_scroll - dy * 0.6).clamp(0.0, max);
                return;
            }
        }
        if let Some(panel) = self.graph_panel_rect() {
            let plot = self.graph_plot_rect(panel);
            if plot.contains((x, y)) {
                let factor = (-dy as f64 * 0.0018).exp();
                let anchor = (
                    self.graph.x_min
                        + (x - plot.x) as f64 / plot.w as f64
                            * (self.graph.x_max - self.graph.x_min),
                    self.graph.y_max
                        - (y - plot.y) as f64 / plot.h as f64
                            * (self.graph.y_max - self.graph.y_min),
                );
                self.zoom_graph(factor, Some(anchor));
            }
        }
    }

    pub fn key_char(&mut self, ch: char) {
        match ch {
            '\r' | '\n' => self.evaluate(),
            '\u{8}' => self.backspace(),
            '\u{1b}' => self.clear(),
            '=' => self.evaluate(),
            c if !c.is_control() => {
                self.editor.insert(&c.to_string());
                self.error = None;
            }
            _ => {}
        }
    }

    pub fn backspace(&mut self) {
        self.editor.backspace();
    }

    pub fn key_down(&mut self, vk: u32) {
        match vk {
            0x25 => {
                self.editor.move_left();
            }
            0x27 => {
                self.editor.move_right();
            }
            0x24 => {
                self.editor.home();
            }
            0x23 => {
                self.editor.end();
            }
            0x2E => {
                self.editor.delete();
            }
            0x1B => self.clear(),
            _ => {}
        }
    }

    pub fn enter(&mut self) {
        self.evaluate();
    }

    pub fn escape(&mut self) {
        self.clear();
    }

    fn handle_history_click(&mut self, hist: Rect, x: f32, y: f32) {
        let close = Rect::new(hist.right() - 48.0, hist.y + 8.0, 40.0, 20.0);
        let clear = Rect::new(hist.right() - 104.0, hist.y + 8.0, 48.0, 20.0);
        if close.contains((x, y)) {
            self.show_history = false;
            return;
        }
        if clear.contains((x, y)) {
            self.history.clear();
            self.history.save_to(&self.history_path);
            self.history_scroll = 0.0;
            return;
        }
        let list_top = hist.y + 40.0;
        let list_h = hist.h - 48.0;
        if y >= list_top && y <= list_top + list_h {
            let idx = ((y - list_top + self.history_scroll) / ROW_H) as usize;
            if let Some(entry) = self.history.entries.get(idx).cloned() {
                self.editor.set_text(entry.expr);
                self.angle = if entry.angle == "RAD" {
                    AngleMode::Rad
                } else {
                    AngleMode::Deg
                };
                self.show_history = false;
                self.evaluate();
            }
        }
    }

    fn zoom_graph(&mut self, factor: f64, anchor: Option<(f64, f64)>) {
        if !factor.is_finite() || factor <= 0.0 {
            return;
        }
        let (ax, ay) = anchor.unwrap_or((
            (self.graph.x_min + self.graph.x_max) / 2.0,
            (self.graph.y_min + self.graph.y_max) / 2.0,
        ));
        self.graph.x_min = ax + (self.graph.x_min - ax) * factor;
        self.graph.x_max = ax + (self.graph.x_max - ax) * factor;
        if !self.graph.auto_y {
            self.graph.y_min = ay + (self.graph.y_min - ay) * factor;
            self.graph.y_max = ay + (self.graph.y_max - ay) * factor;
        }
    }

    fn handle_key(&mut self, key: Key) {
        match key {
            Key::Insert(text) => {
                self.editor.insert(text);
                self.error = None;
            }
            Key::Back => {
                self.editor.backspace();
            }
            Key::Clear => self.clear(),
            Key::Eval => self.evaluate(),
            Key::ToggleAngle => {
                self.angle = self.angle.toggled();
                if self.calc.is_some() {
                    self.evaluate();
                }
            }
            Key::ToggleDecimal => self.decimal_mode = !self.decimal_mode,
            Key::ToggleGraph => {
                self.show_graph = !self.show_graph;
                if self.show_graph {
                    self.graph.auto_y = true;
                    self.error = None;
                }
            }
            Key::ToggleHistory => {
                self.ensure_history();
                self.show_history = !self.show_history;
            }
            Key::Ans => {
                if self.ans.is_some() {
                    self.editor.insert("Ans");
                }
            }
        }
    }

    fn clear(&mut self) {
        self.editor.clear();
        self.calc = None;
        self.error = None;
    }

    fn evaluate(&mut self) {
        self.ensure_history();
        let input = self.editor.trim().to_string();
        if input.is_empty() {
            return;
        }
        match calculate::calculate(input.as_str(), self.angle, self.ans) {
            Ok(calc) => {
                if let Some(v) = calc.value {
                    self.ans = Some(v);
                }
                let entry = Entry {
                    expr: input,
                    result: calc.summary(),
                    angle: self.angle.label().to_string(),
                    ts: history::now_ts(),
                };
                self.history.push(entry);
                self.history.save_to(&self.history_path);
                self.calc = Some(calc);
                self.error = None;
            }
            Err(err) => self.error = Some(err),
        }
    }

    // ----------------------------------------------------------------- draw

    pub fn draw<C: Canvas>(&mut self, c: &mut C) {
        let (w, h) = (self.w, self.h);
        c.fill_rect(Rect::new(0.0, 0.0, w, h), BG, 0.0);
        self.draw_display(c);
        if self.show_graph {
            self.draw_graph(c);
        }
        self.draw_keypad(c);
        if self.show_history {
            self.draw_history(c);
        }
    }

    fn draw_display<C: Canvas>(&mut self, c: &mut C) {
        let w = self.w;
        c.fill_rect(Rect::new(0.0, 0.0, w, DISPLAY_H), DISPLAY_BG, 0.0);
        c.line((0.0, DISPLAY_H - 1.0), (w, DISPLAY_H - 1.0), BORDER, 2.0);

        let badge = Rect::new(12.0, 8.0, 46.0, 20.0);
        c.fill_rect(badge, MID, 6.0);
        c.text_center(
            badge.cx(),
            badge.y + (badge.h - 10.0 * 1.3) / 2.0,
            10.0,
            TEXT,
            self.angle.label(),
        );
        c.text(
            66.0,
            12.0,
            10.0,
            MUTED,
            if self.decimal_mode {
                "S⇔D: decimal"
            } else {
                "S⇔D: fraction"
            },
        );
        c.text_right(w - 12.0, 12.0, 10.0, TEXT, "fcal");

        // Expression block: typesetting layout with caret.
        let expr = Rect::new(12.0, EXPR_Y, w - 24.0, EXPR_H);
        let baseline = expr.y + expr.h * 0.58;
        let mut size = 26.0;
        let layout = loop {
            let mut metrics = CanvasMetrics { c };
            let l = mathfmt::layout(self.editor.text(), size, &mut metrics);
            if l.height <= expr.h || size <= 16.0 {
                break l;
            }
            size -= 1.0;
        };
        // Choose the horizontal shift so the caret stays visible.
        let caret_index = self.editor.caret();
        let caret = layout.caret(caret_index);
        let min_shift = expr.w - layout.width - 4.0;
        let mut shift = if layout.width <= expr.w {
            0.0
        } else {
            (expr.w - 4.0 - caret.x).min(0.0).max(min_shift)
        };
        if shift.is_nan() {
            shift = 0.0;
        }
        self.display_view = Some(DisplayView {
            layout: layout.clone(),
            x: expr.x,
            baseline,
            shift,
        });

        c.begin_clip(expr);
        if self.editor.is_empty() {
            c.text(expr.x + 8.0, baseline - 0.45 * 26.0, 26.0, 0x8A7A5E, "0");
            c.end_clip();
        } else {
            for op in &layout.ops {
                match op {
                    mathfmt::Op::Text {
                        x,
                        top,
                        size: s,
                        text,
                    } => {
                        c.text(expr.x + shift + x, baseline + top, *s, TEXT, text);
                    }
                    mathfmt::Op::Line { x0, x1, y, width } => {
                        c.line(
                            (expr.x + shift + x0, baseline + y),
                            (expr.x + shift + x1, baseline + y),
                            ACCENT,
                            *width,
                        );
                    }
                }
            }
            // Caret.
            let cx = expr.x + shift + caret.x;
            c.line(
                (cx, baseline + caret.top),
                (cx, baseline + caret.bottom()),
                ACCENT,
                2.0,
            );
            c.end_clip();
        }

        if let Some(err) = &self.error {
            c.text_right(w - 14.0, RESULT_TOP, 16.0, RED, err);
            c.text_right(w - 14.0, RESULT_TOP + 26.0, 10.0, MUTED, "AC clears");
            return;
        }
        let Some(calc) = &self.calc else {
            c.text_right(
                w - 14.0,
                DISPLAY_H - 22.0,
                12.0,
                MUTED,
                "fraction · derivative · graph",
            );
            return;
        };
        let right = w - 14.0;
        let decimal_mode = self.decimal_mode;
        match &calc.panel {
            Panel::Value(v) => {
                let used = draw_value_block(c, v, decimal_mode, right, RESULT_TOP, false);
                if let Some(hint) = &v.pi_hint {
                    c.text_right(
                        right,
                        RESULT_TOP + used + 2.0,
                        12.0,
                        MUTED,
                        &format!("= {hint}"),
                    );
                }
            }
            Panel::Derivative(d) => {
                let header = match &d.at {
                    Some(at) => format!("d/dx({})   x = {}", d.original, at.point),
                    None => format!("d/dx({})", d.original),
                };
                c.text_right(right, RESULT_TOP, 11.0, MUTED, &header);
                c.text_right(
                    right,
                    RESULT_TOP + 16.0,
                    17.0,
                    0xF2F2F2,
                    &format!("f'(x) = {}", d.derivative),
                );
                if let Some(at) = &d.at {
                    if let (Some((num, den)), false) = (&at.value.fraction, decimal_mode) {
                        let nw = c.measure(20.0, num);
                        let dw = c.measure(20.0, den);
                        let bar_w = nw.max(dw) + 6.0;
                        let center = right - bar_w / 2.0;
                        c.text(center - nw / 2.0, RESULT_TOP + 32.0, 20.0, TEXT, num);
                        c.line(
                            (right - bar_w, RESULT_TOP + 58.0),
                            (right, RESULT_TOP + 58.0),
                            ACCENT,
                            1.0,
                        );
                        c.text(center - dw / 2.0, RESULT_TOP + 61.0, 20.0, TEXT, den);
                    } else {
                        let prefix = if at.value.decimal_approx { "≈ " } else { "" };
                        c.text_right(
                            right,
                            RESULT_TOP + 34.0,
                            26.0,
                            TEXT,
                            &format!("{prefix}{}", at.value.decimal),
                        );
                        if let Some((num, den)) = &at.value.fraction {
                            c.text_right(
                                right,
                                RESULT_TOP + 70.0,
                                12.0,
                                MUTED,
                                &format!(
                                    "{} {num}/{den}",
                                    if at.value.decimal_approx { "≈" } else { "=" }
                                ),
                            );
                        }
                    }
                }
            }
        }
    }

    fn draw_keypad<C: Canvas>(&mut self, c: &mut C) {
        let mouse = self.mouse;
        let grid = self.key_grid();
        if let Some(dy) = grid.divider_y {
            c.line(
                (grid.x0 + 2.0, dy),
                (grid.x0 + grid.w - 2.0, dy),
                BORDER,
                1.0,
            );
        }
        for (rect, def) in grid.keys {
            let label = if def.key == Key::ToggleAngle {
                Label::Text(self.angle.label())
            } else {
                def.label
            };
            let (base, edge, text_color) = key_palette(def.kind);
            let is_hover = rect.contains(mouse) && self.hover == Some(def.key);
            let is_pressed = self.pressed == Some(def.key) && rect.contains(mouse);
            let fill = if is_pressed {
                darken(base, 18)
            } else if is_hover {
                lighten(base, 14)
            } else {
                base
            };
            let r = if is_pressed {
                rect.offset(0.0, 1.0)
            } else {
                rect
            };
            c.fill_rect(r, fill, 9.0);
            let accent = def.key == Key::ToggleDecimal && self.decimal_mode;
            c.stroke_rect(
                r,
                if accent { ACCENT } else { edge },
                9.0,
                if accent { 1.6 } else { 1.0 },
            );
            if !is_pressed {
                let tint = if def.kind == Kind::Equals {
                    0xF0D48A
                } else {
                    lighten(fill, 16)
                };
                c.line(
                    (r.x + 8.0, r.y + 1.0),
                    (r.right() - 8.0, r.y + 1.0),
                    tint,
                    1.0,
                );
                c.line(
                    (r.x + 8.0, r.bottom() - 1.0),
                    (r.right() - 8.0, r.bottom() - 1.0),
                    darken(fill, 14),
                    1.0,
                );
            }
            let size = match def.kind {
                Kind::Num => (r.h * 0.34).clamp(15.0, 30.0),
                Kind::Equals => (r.h * 0.40).clamp(18.0, 34.0),
                Kind::Toggle => (r.h * 0.27).clamp(9.0, 13.0),
                _ => (r.h * 0.28).clamp(10.0, 18.0),
            };
            match label {
                Label::Text(text) => {
                    c.text_center(
                        r.cx(),
                        r.y + (r.h - size * 1.3) / 2.0,
                        size,
                        text_color,
                        text,
                    );
                }
                Label::Fraction(num, den) => {
                    draw_fraction_key(c, r, size, text_color, num, den);
                }
            }
        }
    }

    fn draw_graph<C: Canvas>(&mut self, c: &mut C) {
        let Some(panel) = self.graph_panel_rect() else {
            return;
        };
        c.fill_rect(panel, BG, 0.0);
        c.line((panel.x, panel.y), (panel.right(), panel.y), BORDER, 1.0);

        c.text(panel.x + 10.0, panel.y + 8.0, 10.0, MUTED, "GRAPH");
        match self.graph_expr() {
            Ok(Some(expr)) => {
                c.begin_clip(Rect::new(
                    panel.x + 54.0,
                    panel.y + 6.0,
                    panel.w - 240.0,
                    20.0,
                ));
                c.text(
                    panel.x + 72.0,
                    panel.y + 7.0,
                    12.0,
                    TEXT,
                    &format!("y = {}", crate::calc::format::expr_to_string(&expr)),
                );
                c.end_clip();
            }
            Ok(None) => {
                c.text(
                    panel.x + 72.0,
                    panel.y + 7.0,
                    12.0,
                    MUTED,
                    "enter a function of x",
                );
            }
            Err(err) => {
                c.text(panel.x + 72.0, panel.y + 7.0, 12.0, RED, &err);
            }
        }
        for (rect, btn) in self.graph_header_buttons(panel) {
            let label = match btn {
                GraphBtn::Fit => "Fit",
                GraphBtn::Reset => "Reset",
                GraphBtn::ZoomIn => "+",
                GraphBtn::ZoomOut => "−",
            };
            c.fill_rect(rect, FN_KEY, 5.0);
            c.stroke_rect(rect, FN_KEY_EDGE, 5.0, 1.0);
            c.text_center(rect.cx(), rect.y + 4.0, 11.0, TEXT, label);
        }

        let plot = self.graph_plot_rect(panel);
        c.fill_rect(plot, DISPLAY_BG, 8.0);
        c.begin_clip(plot);

        let expr = self.graph_expr().ok().flatten();
        let samples = expr
            .as_ref()
            .map(|e| graph::sample(e, self.angle, self.graph.x_min, self.graph.x_max, 800));
        if self.graph.auto_y {
            if let Some(s) = &samples {
                if let Some((lo, hi)) = graph::fit_y(&s.points) {
                    self.graph.y_min = lo;
                    self.graph.y_max = hi;
                }
            }
        }
        if self.graph.y_max <= self.graph.y_min {
            self.graph.y_min = -1.0;
            self.graph.y_max = 1.0;
        }
        if self.graph.x_max <= self.graph.x_min {
            self.graph.x_min = -1.0;
            self.graph.x_max = 1.0;
        }

        let xs = (self.graph.x_max - self.graph.x_min) as f32;
        let ys = (self.graph.y_max - self.graph.y_min) as f32;
        let to_px = |x: f64, y: f64| -> (f32, f32) {
            (
                plot.x + ((x - self.graph.x_min) / xs as f64) as f32 * plot.w,
                plot.bottom() - ((y - self.graph.y_min) / ys as f64) as f32 * plot.h,
            )
        };

        let x_step = graph::nice_step(xs as f64 / 8.0) as f32;
        let y_step = graph::nice_step(ys as f64 / 6.0) as f32;
        let mut gx = (self.graph.x_min as f32 / x_step).ceil() * x_step;
        while gx <= self.graph.x_max as f32 {
            let sx = to_px(gx as f64, 0.0).0;
            c.line((sx, plot.y), (sx, plot.bottom()), 0x2A2116, 1.0);
            if gx.abs() > x_step * 0.01 && sx > plot.x + 14.0 && sx < plot.right() - 14.0 {
                c.text_center(
                    sx,
                    plot.bottom() - 13.0,
                    9.0,
                    0x8A7554,
                    &tick_label(gx as f64, x_step as f64),
                );
            }
            gx += x_step;
        }
        let mut gy = (self.graph.y_min as f32 / y_step).ceil() * y_step;
        while gy <= self.graph.y_max as f32 {
            let sy = to_px(0.0, gy as f64).1;
            c.line((plot.x, sy), (plot.right(), sy), 0x2A2116, 1.0);
            if gy.abs() > y_step * 0.01 {
                c.text(
                    plot.x + 4.0,
                    sy - 5.0,
                    9.0,
                    0x8A7554,
                    &tick_label(gy as f64, y_step as f64),
                );
            }
            gy += y_step;
        }
        if self.graph.y_min < 0.0 && self.graph.y_max > 0.0 {
            let y = to_px(0.0, 0.0).1;
            c.line((plot.x, y), (plot.right(), y), 0x6B5330, 1.0);
        }
        if self.graph.x_min < 0.0 && self.graph.x_max > 0.0 {
            let x = to_px(0.0, 0.0).0;
            c.line((x, plot.y), (x, plot.bottom()), 0x6B5330, 1.0);
        }

        if let Some(s) = &samples {
            let mut seg: Vec<(f32, f32)> = Vec::new();
            let mut last_y: Option<f64> = None;
            let break_out = (ys * 50.0) as f64;
            for (x, y) in &s.points {
                let Some(y) = y else {
                    if seg.len() >= 2 {
                        c.polyline(&seg, CURVE, 1.5);
                    }
                    seg.clear();
                    last_y = None;
                    continue;
                };
                let jump = last_y.map(|py| (y - py).abs() > break_out).unwrap_or(false);
                if jump || *y < self.graph.y_min - break_out || *y > self.graph.y_max + break_out {
                    if seg.len() >= 2 {
                        c.polyline(&seg, CURVE, 1.5);
                    }
                    seg.clear();
                }
                seg.push(to_px(*x, *y));
                last_y = Some(*y);
            }
            if seg.len() >= 2 {
                c.polyline(&seg, CURVE, 1.5);
            }
        }
        c.end_clip();
        c.stroke_rect(plot, BORDER, 8.0, 1.0);
    }

    fn draw_history<C: Canvas>(&mut self, c: &mut C) {
        self.ensure_history();
        let Some(hist) = self.history_rect() else {
            return;
        };
        let shadow = hist.offset(3.0, 3.0);
        c.fill_rect(shadow, 0x050302, 10.0);
        c.fill_rect(hist, PANEL, 10.0);
        c.stroke_rect(hist, BORDER, 10.0, 1.0);
        c.text(hist.x + 12.0, hist.y + 12.0, 11.0, MUTED, "HISTORY");
        c.text(
            hist.x + 70.0,
            hist.y + 12.0,
            10.0,
            MUTED,
            &format!("{} entries", self.history.entries.len()),
        );
        let clear = Rect::new(hist.right() - 104.0, hist.y + 8.0, 48.0, 20.0);
        let close = Rect::new(hist.right() - 48.0, hist.y + 8.0, 40.0, 20.0);
        c.fill_rect(clear, MID, 4.0);
        c.text_center(clear.cx(), clear.y + 4.0, 10.0, TEXT, "Clear");
        c.fill_rect(close, MID, 4.0);
        c.text_center(close.cx(), close.y + 4.0, 10.0, TEXT, "Close");
        c.line(
            (hist.x + 8.0, hist.y + 34.0),
            (hist.right() - 8.0, hist.y + 34.0),
            BORDER,
            1.0,
        );

        let list = Rect::new(hist.x + 8.0, hist.y + 40.0, hist.w - 16.0, hist.h - 48.0);
        c.begin_clip(list);
        if self.history.entries.is_empty() {
            c.text(
                list.x + 4.0,
                list.y + 8.0,
                12.0,
                MUTED,
                "no calculations yet",
            );
        }
        let hovered_idx = if list.contains(self.mouse) {
            let idx = ((self.mouse.1 - list.y + self.history_scroll) / ROW_H) as usize;
            if idx < self.history.entries.len() {
                Some(idx)
            } else {
                None
            }
        } else {
            None
        };
        for (i, entry) in self.history.entries.iter().enumerate() {
            let y = list.y + i as f32 * ROW_H - self.history_scroll;
            if y + ROW_H < list.y || y > list.bottom() {
                continue;
            }
            if Some(i) == hovered_idx {
                c.fill_rect(Rect::new(list.x, y, list.w, ROW_H), MID, 4.0);
            }
            let text = format!("{}  =  {}", entry.expr, entry.result);
            c.text(list.x + 6.0, y + 6.0, 12.0, TEXT, &text);
        }
        c.end_clip();
    }
}

fn draw_value_block<C: Canvas>(
    c: &mut C,
    v: &ValueView,
    decimal_mode: bool,
    right: f32,
    top: f32,
    compact: bool,
) -> f32 {
    let show_fraction = v.fraction.is_some() && !decimal_mode;
    if show_fraction {
        let (num, den) = v.fraction.as_ref().expect("checked");
        let num_size = if compact { 20.0 } else { 27.0 };
        let den_size = if compact { 20.0 } else { 27.0 };
        let dec_size = 12.0;
        let nw = c.measure(num_size, num);
        let dw = c.measure(den_size, den);
        let bar_y = top + num_size * 1.3 + 3.0;
        let bar_w = nw.max(dw) + 6.0;
        let center = right - bar_w / 2.0;
        c.text(center - nw / 2.0, top, num_size, TEXT, num);
        c.line((right - bar_w, bar_y), (right, bar_y), ACCENT, 1.2);
        c.text(center - dw / 2.0, bar_y + 3.0, den_size, TEXT, den);
        let dec_y = bar_y + 3.0 + den_size * 1.3 + 2.0;
        let prefix = if v.decimal_approx { "≈" } else { "=" };
        c.text_right(
            right,
            dec_y,
            dec_size,
            MUTED,
            &format!("{prefix} {}", v.decimal),
        );
        dec_y + dec_size * 1.3
    } else {
        let prefix = if v.decimal_approx { "≈ " } else { "" };
        let size = if compact { 28.0 } else { 34.0 };
        c.text_right(right, top, size, TEXT, &format!("{prefix}{}", v.decimal));
        if decimal_mode {
            if let Some((num, den)) = &v.fraction {
                c.text_right(
                    right,
                    top + size * 1.3 + 2.0,
                    12.0,
                    MUTED,
                    &format!("= {num}/{den}"),
                );
                return size * 1.3 + 18.0;
            }
        }
        size * 1.3
    }
}

fn tick_label(v: f64, step: f64) -> String {
    if step >= 1.0 {
        format!("{}", v.round() as i64)
    } else if step >= 0.1 {
        format!("{v:.1}")
    } else if step >= 0.01 {
        format!("{v:.2}")
    } else {
        crate::calc::format::format_real(v)
    }
}

fn key_palette(kind: Kind) -> (Rgb, Rgb, Rgb) {
    match kind {
        Kind::Num => (NUM_KEY, NUM_KEY_EDGE, TEXT),
        Kind::Fn => (FN_KEY, FN_KEY_EDGE, 0xFFFFFF),
        Kind::Op => (OP_KEY, OP_KEY_EDGE, 0xFFFFFF),
        Kind::Accent => (AC_KEY, AC_KEY_EDGE, 0xFFFFFF),
        Kind::Equals => (EQ_KEY, EQ_KEY_EDGE, EQ_TEXT),
        Kind::Toggle => (FN_KEY, FN_KEY_EDGE, 0xFFFFFF),
    }
}

/// Draws a key cap label as a stacked fraction instead of flat `a/b` text.
fn draw_fraction_key<C: Canvas>(c: &mut C, r: Rect, size: f32, color: Rgb, num: &str, den: &str) {
    let size = size.min(r.h * 0.25);
    let nw = c.measure(size, num);
    let dw = c.measure(size, den);
    let bar_w = (nw.max(dw) + 12.0).max(18.0);
    let bar_y = r.cy();
    c.text_center(r.cx(), bar_y - 3.0 - size * 1.28, size, color, num);
    c.line(
        (r.cx() - bar_w / 2.0, bar_y),
        (r.cx() + bar_w / 2.0, bar_y),
        color,
        1.4,
    );
    c.text_center(r.cx(), bar_y + 3.0, size, color, den);
}
