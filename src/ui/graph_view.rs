use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, RichText, Sense, Shape, Stroke, Vec2,
};

use crate::calc::expr::{AngleMode, Expr};
use crate::calc::format;
use crate::calc::graph;
use crate::ui::theme;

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

impl GraphState {
    pub fn reset(&mut self) {
        *self = Self::default();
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
        format::format_real(v)
    }
}

pub fn show(
    ui: &mut egui::Ui,
    state: &mut GraphState,
    expr: Option<&Expr>,
    error: Option<&str>,
    angle: AngleMode,
) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("GRAPH")
                .size(11.0)
                .color(theme::MUTED)
                .strong(),
        );
        match (expr, error) {
            (Some(e), _) => {
                ui.label(
                    RichText::new(format!("y = {}", format::expr_to_string(e)))
                        .monospace()
                        .size(13.0)
                        .color(theme::CURVE),
                );
            }
            (None, Some(err)) => {
                ui.label(RichText::new(err).size(13.0).color(theme::RED));
            }
            (None, None) => {
                ui.label(
                    RichText::new("enter a function of x")
                        .size(13.0)
                        .color(theme::MUTED),
                );
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.small_button("Reset").clicked() {
                state.reset();
            }
            if ui.small_button("Fit Y").clicked() {
                state.auto_y = true;
            }
            if ui.small_button("+").on_hover_text("zoom in").clicked() {
                zoom_about(state, 0.75, None);
            }
            if ui.small_button("−").on_hover_text("zoom out").clicked() {
                zoom_about(state, 1.35, None);
            }
        });
    });

    let avail = ui.available_size();
    let height = avail.y.max(120.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(avail.x, height), Sense::click_and_drag());

    if resp.dragged() {
        let d = resp.drag_delta();
        let x_span = state.x_max - state.x_min;
        let y_span = state.y_max - state.y_min;
        state.x_min -= d.x as f64 / rect.width() as f64 * x_span;
        state.x_max -= d.x as f64 / rect.width() as f64 * x_span;
        if d.y.abs() > 0.0 {
            state.y_min += d.y as f64 / rect.height() as f64 * y_span;
            state.y_max += d.y as f64 / rect.height() as f64 * y_span;
            state.auto_y = false;
        }
    }

    if resp.hovered() {
        let (scroll, pinch) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
        let mut factor = (-scroll as f64 * 0.0018).exp();
        if pinch != 1.0 {
            factor /= pinch as f64;
        }
        if (factor - 1.0).abs() > 1e-3 {
            let anchor = resp.hover_pos().map(|p| {
                let x = state.x_min
                    + (p.x - rect.left()) as f64 / rect.width() as f64
                        * (state.x_max - state.x_min);
                let y = state.y_max
                    - (p.y - rect.top()) as f64 / rect.height() as f64
                        * (state.y_max - state.y_min);
                (x, y)
            });
            zoom_about(state, factor, anchor);
        }
    }

    let samples = expr.map(|e| graph::sample(e, angle, state.x_min, state.x_max, 900));
    if state.auto_y {
        if let Some(s) = &samples {
            if let Some((lo, hi)) = graph::fit_y(&s.points) {
                state.y_min = lo;
                state.y_max = hi;
            }
        }
    }
    if state.y_max <= state.y_min {
        state.y_min = -1.0;
        state.y_max = 1.0;
    }
    if state.x_max <= state.x_min {
        state.x_min = -1.0;
        state.x_max = 1.0;
    }

    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, CornerRadius::same(10), theme::DISPLAY_BG);

    let x_span = state.x_max - state.x_min;
    let y_span = state.y_max - state.y_min;
    let to_screen = |x: f64, y: f64| -> Pos2 {
        Pos2::new(
            rect.left() + ((x - state.x_min) / x_span) as f32 * rect.width(),
            rect.bottom() - ((y - state.y_min) / y_span) as f32 * rect.height(),
        )
    };

    let x_step = graph::nice_step(x_span / 8.0);
    let y_step = graph::nice_step(y_span / 6.0);
    let grid_stroke = Stroke::new(1.0_f32, Color32::from_rgb(28, 33, 42));
    let label_font = FontId::monospace(10.0);
    let label_color = Color32::from_rgb(104, 116, 133);
    let mut gx = (state.x_min / x_step).ceil() * x_step;
    while gx <= state.x_max && gx.is_finite() {
        let sx = to_screen(gx, 0.0).x;
        painter.line_segment(
            [Pos2::new(sx, rect.top()), Pos2::new(sx, rect.bottom())],
            grid_stroke,
        );
        if gx.abs() > x_step * 0.01 {
            painter.text(
                Pos2::new(sx, rect.bottom() - 3.0),
                Align2::CENTER_BOTTOM,
                tick_label(gx, x_step),
                label_font.clone(),
                label_color,
            );
        }
        gx += x_step;
    }
    let mut gy = (state.y_min / y_step).ceil() * y_step;
    while gy <= state.y_max && gy.is_finite() {
        let sy = to_screen(0.0, gy).y;
        painter.line_segment(
            [Pos2::new(rect.left(), sy), Pos2::new(rect.right(), sy)],
            grid_stroke,
        );
        if gy.abs() > y_step * 0.01 {
            painter.text(
                Pos2::new(rect.left() + 4.0, sy),
                Align2::LEFT_CENTER,
                tick_label(gy, y_step),
                label_font.clone(),
                label_color,
            );
        }
        gy += y_step;
    }

    let axis_stroke = Stroke::new(1.2_f32, Color32::from_rgb(70, 82, 100));
    if state.y_min < 0.0 && state.y_max > 0.0 {
        let y = to_screen(0.0, 0.0).y;
        painter.line_segment(
            [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
            axis_stroke,
        );
    }
    if state.x_min < 0.0 && state.x_max > 0.0 {
        let x = to_screen(0.0, 0.0).x;
        painter.line_segment(
            [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
            axis_stroke,
        );
    }

    if let Some(s) = &samples {
        let stroke = Stroke::new(1.8_f32, theme::CURVE);
        let mut segment: Vec<Pos2> = Vec::new();
        let mut last_y: Option<f64> = None;
        let break_out = y_span * 50.0;
        for (x, y) in &s.points {
            let Some(y) = y else {
                if segment.len() >= 2 {
                    painter.add(Shape::line(std::mem::take(&mut segment), stroke));
                } else {
                    segment.clear();
                }
                last_y = None;
                continue;
            };
            let jump = last_y.map(|py| (y - py).abs() > break_out).unwrap_or(false);
            if jump || *y < state.y_min - break_out || *y > state.y_max + break_out {
                if segment.len() >= 2 {
                    painter.add(Shape::line(std::mem::take(&mut segment), stroke));
                } else {
                    segment.clear();
                }
            }
            segment.push(to_screen(*x, *y));
            last_y = Some(*y);
        }
        if segment.len() >= 2 {
            painter.add(Shape::line(segment, stroke));
        }
    }

    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0_f32, theme::BORDER),
        egui::StrokeKind::Inside,
    );
}

fn zoom_about(state: &mut GraphState, factor: f64, anchor: Option<(f64, f64)>) {
    if !factor.is_finite() || factor <= 0.0 {
        return;
    }
    let (ax, ay) = anchor.unwrap_or((
        (state.x_min + state.x_max) / 2.0,
        (state.y_min + state.y_max) / 2.0,
    ));
    state.x_min = ax + (state.x_min - ax) * factor;
    state.x_max = ax + (state.x_max - ax) * factor;
    if !state.auto_y {
        state.y_min = ay + (state.y_min - ay) * factor;
        state.y_max = ay + (state.y_max - ay) * factor;
    }
}
