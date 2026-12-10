use std::path::PathBuf;
use std::time::Instant;

use eframe::egui::{self, Align, Color32, Layout, Margin, RichText, Sense};

use crate::calc::calculate::{self, Calc, Panel, ValueView};
use crate::calc::expr::AngleMode;
use crate::calc::history::{self, Entry, History};
use crate::calc::num::Num;
use crate::edit::Editor;
use crate::keys::{Key, SD_LABEL};
use crate::mathfmt;
use crate::ui::display::fraction;
use crate::ui::graph_view::{self, GraphState};
use crate::ui::keypad;
use crate::ui::theme;

/// Adapter exposing egui fonts to the mathfmt layout engine.
struct EguiMetrics<'a> {
    ctx: &'a egui::Context,
}

impl mathfmt::Metrics for EguiMetrics<'_> {
    fn width(&mut self, size: f32, text: &str) -> f32 {
        self.ctx.fonts(|f| {
            f.layout_no_wrap(
                text.to_owned(),
                egui::FontId::proportional(size),
                Color32::WHITE,
            )
            .size()
            .x
        })
    }
}

pub struct FcalApp {
    editor: Editor,
    angle: AngleMode,
    decimal_mode: bool,
    ans: Option<Num>,
    calc: Option<Calc>,
    error: Option<String>,
    history: History,
    history_path: PathBuf,
    show_history: bool,
    show_graph: bool,
    graph: GraphState,
    started: Instant,
    startup_logged: bool,
}

impl FcalApp {
    pub fn new(cc: &eframe::CreationContext<'_>, started: Instant) -> Self {
        theme::install(&cc.egui_ctx);
        let history_path = history::history_path();
        let history = History::load_from(&history_path);
        Self {
            editor: Editor::new(),
            angle: AngleMode::Deg,
            decimal_mode: false,
            ans: None,
            calc: None,
            error: None,
            history,
            history_path,
            show_history: false,
            show_graph: false,
            graph: GraphState::default(),
            started,
            startup_logged: false,
        }
    }

    fn log_startup(&mut self) {
        self.startup_logged = true;
        let ms = self.started.elapsed().as_secs_f64() * 1000.0;
        if let Some(path) = std::env::var_os("FCAL_STARTUP_LOG") {
            let _ = std::fs::write(path, format!("{ms:.2}\n"));
        }
    }

    fn evaluate(&mut self) {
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
            Err(err) => {
                self.error = Some(err);
            }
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
                self.error = None;
            }
            Key::Clear => {
                self.editor.clear();
                self.error = None;
                self.calc = None;
            }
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
                }
            }
            Key::ToggleHistory => self.show_history = !self.show_history,
            Key::Ans => {
                if self.ans.is_some() {
                    self.editor.insert("Ans");
                    self.error = None;
                }
            }
        }
    }

    fn display_panel(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("fcal-display")
            .frame(
                egui::Frame::default()
                    .fill(theme::DISPLAY_BG)
                    .inner_margin(Margin::symmetric(12, 8)),
            )
            .show(ctx, |ui| {
                // Safe-area padding for the Android status bar.
                ui.add_space(28.0);
                ui.horizontal(|ui| {
                    let badge =
                        egui::Button::new(RichText::new(self.angle.label()).size(11.0).strong())
                            .fill(theme::MID)
                            .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
                            .corner_radius(egui::CornerRadius::same(6));
                    if ui
                        .add(badge)
                        .on_hover_text("angle mode (DEG/RAD)")
                        .clicked()
                    {
                        self.handle_key(Key::ToggleAngle);
                    }
                    ui.label(
                        RichText::new(if self.decimal_mode {
                            format!("{SD_LABEL}: decimal")
                        } else {
                            format!("{SD_LABEL}: fraction")
                        })
                        .size(10.0)
                        .color(theme::MUTED),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new("fcal").size(11.0).color(theme::MUTED));
                    });
                });
                ui.add_space(2.0);

                // Expression block: typeset layout with touch caret.
                let expr_w = ui.available_width();
                let expr_h = 72.0_f32.min((ui.available_height() * 0.42).max(44.0));
                let mut size = 24.0_f32;
                let mut layout =
                    mathfmt::layout(self.editor.text(), size, &mut EguiMetrics { ctx });
                while layout.height > expr_h && size > 16.0 {
                    size -= 1.0;
                    layout = mathfmt::layout(self.editor.text(), size, &mut EguiMetrics { ctx });
                }
                let baseline = expr_h * 0.58;
                let caret_index = self.editor.caret();
                let caret = layout.caret(caret_index);
                let min_shift = expr_w - layout.width - 4.0;
                let mut shift = if layout.width <= expr_w {
                    0.0
                } else {
                    (expr_w - 4.0 - caret.x).min(0.0).max(min_shift)
                };
                if shift.is_nan() {
                    shift = 0.0;
                }

                let (resp, painter) =
                    ui.allocate_painter(egui::Vec2::new(expr_w, expr_h), Sense::click_and_drag());
                let rect = resp.rect;
                let painter = painter.with_clip_rect(rect);

                let inner_origin_x = rect.left();
                let inner_origin_y = rect.top();
                if self.editor.is_empty() {
                    painter.text(
                        egui::Pos2::new(rect.left() + 8.0, rect.top() + expr_h * 0.58 - 12.0),
                        egui::Align2::LEFT_TOP,
                        "0",
                        egui::FontId::proportional(24.0),
                        theme::MUTED,
                    );
                } else {
                    for op in &layout.ops {
                        match op {
                            mathfmt::Op::Text {
                                x,
                                top,
                                size: s,
                                text,
                            } => {
                                painter.text(
                                    egui::Pos2::new(
                                        inner_origin_x + shift + x,
                                        inner_origin_y + baseline + top,
                                    ),
                                    egui::Align2::LEFT_TOP,
                                    text,
                                    egui::FontId::proportional(*s),
                                    theme::TEXT,
                                );
                            }
                            mathfmt::Op::Line { x0, x1, y, width } => {
                                painter.line_segment(
                                    [
                                        egui::Pos2::new(
                                            inner_origin_x + shift + x0,
                                            inner_origin_y + baseline + y,
                                        ),
                                        egui::Pos2::new(
                                            inner_origin_x + shift + x1,
                                            inner_origin_y + baseline + y,
                                        ),
                                    ],
                                    egui::Stroke::new(*width, theme::ACCENT),
                                );
                            }
                        }
                    }
                    let cx = inner_origin_x + shift + caret.x;
                    painter.line_segment(
                        [
                            egui::Pos2::new(cx, inner_origin_y + baseline + caret.top),
                            egui::Pos2::new(cx, inner_origin_y + baseline + caret.bottom()),
                        ],
                        egui::Stroke::new(2.0_f32, theme::ACCENT),
                    );
                }

                if resp.clicked() || resp.dragged() {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        let index = layout.caret_at(
                            pos.x - inner_origin_x - shift,
                            pos.y - (inner_origin_y + baseline),
                        );
                        self.editor.set_caret(index);
                    }
                }

                ui.add_space(2.0);
                self.result_ui(ui, ctx.screen_rect().height());
            });
    }

    fn result_ui(&mut self, ui: &mut egui::Ui, screen_h: f32) {
        let min_h = (screen_h * 0.13).clamp(88.0, 108.0);
        ui.set_min_height(min_h);
        if let Some(err) = &self.error {
            ui.with_layout(Layout::top_down(Align::Max), |ui| {
                ui.label(RichText::new(err).size(16.0).color(theme::RED));
                ui.label(RichText::new("AC clears").size(10.0).color(theme::MUTED));
            });
            return;
        }
        let Some(calc) = &self.calc else {
            ui.with_layout(Layout::top_down(Align::Max), |ui| {
                ui.label(
                    RichText::new("fraction \u{b7} derivative \u{b7} graph")
                        .size(12.0)
                        .color(theme::MUTED),
                );
            });
            return;
        };
        let decimal_mode = self.decimal_mode;
        ui.with_layout(Layout::top_down(Align::Max), |ui| match &calc.panel {
            Panel::Value(v) => value_lines(ui, v, decimal_mode),
            Panel::Derivative(d) => {
                ui.label(
                    RichText::new(format!("d/dx({})", d.original))
                        .monospace()
                        .size(12.0)
                        .color(theme::MUTED),
                );
                ui.label(
                    RichText::new(format!("f'(x) = {}", d.derivative))
                        .monospace()
                        .size(17.0)
                        .color(Color32::from_rgb(242, 242, 242)),
                );
                if let Some(at) = &d.at {
                    value_lines(ui, &at.value, decimal_mode);
                    ui.label(
                        RichText::new(format!("at x = {}", at.point))
                            .size(11.0)
                            .color(theme::MUTED),
                    );
                }
            }
        });
    }

    fn graph_panel(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("fcal-graph")
            .resizable(true)
            .default_height(280.0)
            .height_range(150.0..=640.0)
            .frame(
                egui::Frame::default()
                    .fill(theme::BG)
                    .inner_margin(Margin::symmetric(10, 6)),
            )
            .show(ctx, |ui| {
                if self.editor.trim().is_empty() {
                    graph_view::show(ui, &mut self.graph, None, None, self.angle);
                } else {
                    match calculate::parse_expression(self.editor.trim()) {
                        Ok(expr) => {
                            graph_view::show(ui, &mut self.graph, Some(&expr), None, self.angle);
                        }
                        Err(err) => {
                            graph_view::show(ui, &mut self.graph, None, Some(&err), self.angle);
                        }
                    }
                }
            });
    }

    fn keypad_panel(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(
                egui::Frame::default()
                    .fill(theme::BG)
                    .inner_margin(Margin::symmetric(8, 8)),
            )
            .show(ctx, |ui| {
                if let Some(key) = keypad::show(ui, self.angle, self.decimal_mode) {
                    self.handle_key(key);
                }
            });
    }

    fn history_window(&mut self, ctx: &egui::Context) {
        if !self.show_history {
            return;
        }
        let screen = ctx.screen_rect();
        let win_w = 340.0_f32.min(screen.width() - 24.0);
        let win_h = 460.0_f32.min(screen.height() - 40.0);
        let mut open = true;
        let mut chosen: Option<Entry> = None;
        egui::Window::new("History")
            .open(&mut open)
            .default_width(win_w)
            .default_height(win_h)
            .max_height(win_h)
            .resizable(true)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("Clear").clicked() {
                        self.history.clear();
                        self.history.save_to(&self.history_path);
                    }
                    ui.label(
                        RichText::new(format!("{} entries", self.history.entries.len()))
                            .size(11.0)
                            .color(theme::MUTED),
                    );
                });
                ui.separator();
                egui::ScrollArea::vertical()
                    .max_height(win_h - 40.0)
                    .show(ui, |ui| {
                        if self.history.entries.is_empty() {
                            ui.label(
                                RichText::new("no calculations yet")
                                    .size(12.0)
                                    .color(theme::MUTED),
                            );
                        }
                        for entry in &self.history.entries {
                            let text =
                                RichText::new(format!("{}  =  {}", entry.expr, entry.result))
                                    .monospace()
                                    .size(13.0);
                            if ui.selectable_label(false, text).clicked() {
                                chosen = Some(entry.clone());
                            }
                        }
                    });
            });
        self.show_history = open;
        if let Some(entry) = chosen {
            self.editor.set_text(entry.expr);
            self.angle = if entry.angle == "RAD" {
                AngleMode::Rad
            } else {
                AngleMode::Deg
            };
            self.evaluate();
        }
    }
}

impl eframe::App for FcalApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.startup_logged {
            self.log_startup();
        }

        let mut keys = Vec::new();
        let mut texts = Vec::new();
        ctx.input(|i| {
            for event in &i.events {
                match event {
                    egui::Event::Text(t) => texts.push(t.to_owned()),
                    egui::Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } => {
                        if *modifiers != egui::Modifiers::NONE {
                            continue;
                        }
                        keys.push(*key);
                    }
                    _ => {}
                }
            }
        });
        for t in texts {
            self.editor.insert(&t);
            self.error = None;
        }
        for key in keys {
            match key {
                egui::Key::Backspace => {
                    self.editor.backspace();
                    self.error = None;
                }
                egui::Key::Delete => {
                    self.editor.delete();
                    self.error = None;
                }
                egui::Key::ArrowLeft => {
                    self.editor.move_left();
                }
                egui::Key::ArrowRight => {
                    self.editor.move_right();
                }
                egui::Key::Home => {
                    self.editor.home();
                }
                egui::Key::End => {
                    self.editor.end();
                }
                egui::Key::Enter => self.evaluate(),
                egui::Key::Escape => {
                    self.handle_key(Key::Clear);
                }
                _ => {}
            }
        }

        self.display_panel(ctx);
        if self.show_graph {
            self.graph_panel(ctx);
        }
        self.keypad_panel(ctx);
        self.history_window(ctx);
    }
}

fn value_lines(ui: &mut egui::Ui, v: &ValueView, decimal_mode: bool) {
    let show_fraction = v.fraction.is_some() && !decimal_mode;
    if show_fraction {
        let (n, d) = v.fraction.as_ref().expect("checked above");
        if v.fraction_approx {
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    fraction(ui, n, d, 26.0, theme::TEXT);
                    ui.label(RichText::new("\u{2248}").size(20.0).color(theme::MUTED));
                });
            });
        } else {
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    fraction(ui, n, d, 26.0, theme::TEXT);
                });
            });
        }
        ui.label(
            RichText::new(format!(
                "{} {}",
                if v.decimal_approx { "\u{2248}" } else { "=" },
                v.decimal
            ))
            .size(12.0)
            .color(theme::MUTED),
        );
    } else {
        let prefix = if v.decimal_approx { "\u{2248} " } else { "" };
        ui.label(
            RichText::new(format!("{prefix}{}", v.decimal))
                .monospace()
                .size(34.0)
                .color(theme::TEXT),
        );
        if decimal_mode {
            if let Some((n, d)) = &v.fraction {
                ui.label(
                    RichText::new(format!("= {n}/{d}"))
                        .size(12.0)
                        .color(theme::MUTED),
                );
            }
        }
    }
    if let Some(hint) = &v.pi_hint {
        ui.label(
            RichText::new(format!("= {hint}"))
                .size(12.0)
                .color(theme::MUTED),
        );
    }
}
