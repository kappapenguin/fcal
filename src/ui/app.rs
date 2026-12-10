use std::path::PathBuf;
use std::time::Instant;

use eframe::egui::{self, Align, Color32, Layout, Margin, RichText};

use crate::calc::calculate::{self, Calc, Panel, ValueView};
use crate::calc::expr::AngleMode;
use crate::calc::history::{self, Entry, History};
use crate::calc::num::Num;
use crate::keys::Key;
use crate::ui::display::fraction;
use crate::ui::graph_view::{self, GraphState};
use crate::ui::keypad;
use crate::ui::theme;

const EXPR_ID: &str = "fcal-expression";

pub struct FcalApp {
    input: String,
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
    want_focus: bool,
}

impl FcalApp {
    pub fn new(cc: &eframe::CreationContext<'_>, started: Instant) -> Self {
        theme::install(&cc.egui_ctx);
        let history_path = history::history_path();
        let history = History::load_from(&history_path);
        Self {
            input: String::new(),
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
            want_focus: true,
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
        let input = self.input.trim().to_string();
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
        self.want_focus = true;
    }

    fn handle_key(&mut self, key: Key) {
        match key {
            Key::Insert(text) => {
                self.input.push_str(text);
                self.error = None;
                self.want_focus = true;
            }
            Key::Back => {
                self.input.pop();
                self.want_focus = true;
            }
            Key::Clear => {
                self.input.clear();
                self.error = None;
                self.calc = None;
                self.want_focus = true;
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
                    self.input.push_str("Ans");
                }
                self.want_focus = true;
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
                            "S⇔D: decimal"
                        } else {
                            "S⇔D: fraction"
                        })
                        .size(10.0)
                        .color(theme::MUTED),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new("fcal").size(11.0).color(theme::MUTED));
                    });
                });
                ui.add_space(2.0);
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut self.input)
                        .id(egui::Id::new(EXPR_ID))
                        .font(egui::FontId::monospace(23.0))
                        .text_color(theme::TEXT)
                        .desired_width(f32::INFINITY)
                        .hint_text(RichText::new("0").color(theme::MUTED))
                        .frame(false),
                );
                if resp.changed() {
                    self.error = None;
                }
                ui.add_space(2.0);
                self.result_ui(ui);
            });
    }

    fn result_ui(&mut self, ui: &mut egui::Ui) {
        ui.set_min_height(72.0);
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
                    RichText::new("fraction · derivative · graph")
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
                        .color(Color32::from_rgb(196, 210, 226)),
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
                if self.input.trim().is_empty() {
                    graph_view::show(ui, &mut self.graph, None, None, self.angle);
                } else {
                    match calculate::parse_expression(&self.input) {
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
        let mut open = true;
        let mut chosen: Option<Entry> = None;
        egui::Window::new("History")
            .open(&mut open)
            .default_width(340.0)
            .max_height(460.0)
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
                egui::ScrollArea::vertical().show(ui, |ui| {
                    if self.history.entries.is_empty() {
                        ui.label(
                            RichText::new("no calculations yet")
                                .size(12.0)
                                .color(theme::MUTED),
                        );
                    }
                    for entry in &self.history.entries {
                        let text = RichText::new(format!("{}  =  {}", entry.expr, entry.result))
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
            self.input = entry.expr;
            self.angle = if entry.angle == "RAD" {
                AngleMode::Rad
            } else {
                AngleMode::Deg
            };
            self.evaluate();
        }
    }

    fn focus_input(&mut self, ctx: &egui::Context) {
        let id = egui::Id::new(EXPR_ID);
        ctx.memory_mut(|m| m.request_focus(id));
        if let Some(mut state) = egui::widgets::text_edit::TextEditState::load(ctx, id) {
            use egui::text::{CCursor, CCursorRange};
            state
                .cursor
                .set_char_range(Some(CCursorRange::one(CCursor::new(
                    self.input.chars().count(),
                ))));
            state.store(ctx, id);
        }
    }
}

impl eframe::App for FcalApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.startup_logged {
            self.log_startup();
        }
        let (enter, escape) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::Enter),
                i.key_pressed(egui::Key::Escape),
            )
        });
        if enter && !self.input.trim().is_empty() {
            self.evaluate();
        }
        if escape {
            self.handle_key(Key::Clear);
        }

        self.display_panel(ctx);
        if self.show_graph {
            self.graph_panel(ctx);
        }
        self.keypad_panel(ctx);
        self.history_window(ctx);

        if self.want_focus {
            self.want_focus = false;
            self.focus_input(ctx);
        }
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
                    ui.label(RichText::new("≈").size(20.0).color(theme::MUTED));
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
                if v.decimal_approx { "≈" } else { "=" },
                v.decimal
            ))
            .size(12.0)
            .color(theme::MUTED),
        );
    } else {
        let prefix = if v.decimal_approx { "≈ " } else { "" };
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
