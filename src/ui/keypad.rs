use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Layout, Pos2, RichText, Sense, Stroke, StrokeKind,
    Vec2,
};

use crate::calc::expr::AngleMode;
use crate::keys::{Key, Kind, Label, NUMERIC_ROW, ROWS};
use crate::ui::theme;

/// Space kept clear under the keypad. Android draws edge-to-edge, so the
/// system navigation bar needs its own gap; the desktop window only needs a
/// little breathing room.
#[cfg(target_os = "android")]
const BOTTOM_PAD: f32 = 48.0;
#[cfg(not(target_os = "android"))]
const BOTTOM_PAD: f32 = 8.0;

fn palette(kind: Kind) -> (Color32, Color32, Color32) {
    match kind {
        Kind::Num => (theme::NUM_KEY, theme::NUM_KEY_EDGE, theme::TEXT),
        Kind::Fn => (
            theme::FN_KEY,
            theme::FN_KEY_EDGE,
            Color32::from_rgb(255, 255, 255),
        ),
        Kind::Op => (
            theme::OP_KEY,
            theme::OP_KEY_EDGE,
            Color32::from_rgb(255, 255, 255),
        ),
        Kind::Accent => (
            theme::AC_KEY,
            theme::AC_KEY_EDGE,
            Color32::from_rgb(255, 255, 255),
        ),
        Kind::Equals => (theme::EQ_KEY, theme::EQ_KEY_EDGE, theme::EQ_TEXT),
        Kind::Toggle => (
            theme::FN_KEY,
            theme::FN_KEY_EDGE,
            Color32::from_rgb(255, 255, 255),
        ),
    }
}

fn key_font(kind: Kind, key_h: f32) -> f32 {
    match kind {
        Kind::Num => (key_h * 0.34).clamp(16.0, 30.0),
        Kind::Equals => (key_h * 0.40).clamp(18.0, 34.0),
        Kind::Toggle => (key_h * 0.27).clamp(10.0, 14.0),
        _ => (key_h * 0.28).clamp(11.0, 19.0),
    }
}

/// Colours for a custom-painted key cap.
struct CapStyle {
    fill: Color32,
    edge: Color32,
    color: Color32,
    on: bool,
}

/// Paints a stacked fraction on a key cap (numerator over a rule over
/// denominator) and reports clicks like a regular button.
fn fraction_key(
    ui: &mut egui::Ui,
    size: Vec2,
    style: CapStyle,
    num: &str,
    den: &str,
) -> egui::Response {
    let CapStyle {
        fill,
        edge,
        color,
        on,
    } = style;
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let fill = if resp.is_pointer_button_down_on() {
        fill.gamma_multiply(0.84)
    } else if resp.hovered() {
        fill.gamma_multiply(1.18)
    } else {
        fill
    };
    let radius = CornerRadius::same(9);
    let painter = ui.painter();
    painter.rect_filled(rect, radius, fill);
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(
            if on { 1.6_f32 } else { 1.0_f32 },
            if on { theme::ACCENT } else { edge },
        ),
        StrokeKind::Inside,
    );

    let font = FontId::proportional((rect.height() * 0.26).clamp(10.0, 20.0));
    let g1 = ui.fonts(|f| f.layout_no_wrap(num.to_owned(), font.clone(), color));
    let g2 = ui.fonts(|f| f.layout_no_wrap(den.to_owned(), font.clone(), color));
    let center = rect.center();
    let bar_w = (g1.size().x.max(g2.size().x) + 12.0).max(18.0);
    let bar_y = center.y;
    painter.galley(
        Pos2::new(center.x - g1.size().x / 2.0, bar_y - 4.0 - g1.size().y),
        g1,
        color,
    );
    painter.line_segment(
        [
            Pos2::new(center.x - bar_w / 2.0, bar_y),
            Pos2::new(center.x + bar_w / 2.0, bar_y),
        ],
        Stroke::new(1.4_f32, color),
    );
    painter.galley(
        Pos2::new(center.x - g2.size().x / 2.0, bar_y + 4.0),
        g2,
        color,
    );
    resp
}

pub fn show(ui: &mut egui::Ui, angle: AngleMode, decimal_mode: bool) -> Option<Key> {
    let mut pressed = None;
    let gap = 5.0;
    let divider_h = 10.0;
    let total_weight: f32 = ROWS.iter().map(|row| row.weight).sum();
    let avail = ui.available_size();
    let avail_h = (avail.y - BOTTOM_PAD).max(120.0);
    let reserved = gap * ROWS.len() as f32 + divider_h;
    // Keep the numeric pad rows tall enough for touch (>= 42pt), like the
    // old fixed-height layout. Function rows stay shallow by design.
    let unit = ((avail_h - reserved) / total_weight).max(42.0 / 1.32);
    let grid_w = avail.x.min(560.0);

    ui.with_layout(Layout::top_down(Align::Center), |ui| {
        ui.spacing_mut().item_spacing = Vec2::new(0.0, gap);
        for (r, row) in ROWS.iter().enumerate() {
            if r == NUMERIC_ROW {
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(grid_w, divider_h), Sense::hover());
                ui.painter().hline(
                    rect.x_range(),
                    rect.center().y,
                    Stroke::new(1.0_f32, theme::BORDER),
                );
            }
            let cols = row.keys.len() as f32;
            let key_w = (grid_w - gap * (cols - 1.0)) / cols;
            let key_h = unit * row.weight;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for def in row.keys {
                    let (fill, edge, text_color) = palette(def.kind);
                    let on = def.key == Key::ToggleDecimal && decimal_mode;
                    let clicked = match def.label {
                        Label::Fraction(num, den) => fraction_key(
                            ui,
                            Vec2::new(key_w, key_h),
                            CapStyle {
                                fill,
                                edge,
                                color: text_color,
                                on,
                            },
                            num,
                            den,
                        )
                        .clicked(),
                        Label::Text(text) => {
                            let text = if def.key == Key::ToggleAngle {
                                angle.label()
                            } else {
                                text
                            };
                            let mut button = egui::Button::new(
                                RichText::new(text)
                                    .size(key_font(def.kind, key_h))
                                    .color(text_color)
                                    .strong(),
                            )
                            .fill(fill)
                            .stroke(Stroke::new(1.0_f32, edge))
                            .corner_radius(CornerRadius::same(9))
                            .min_size(Vec2::new(key_w, key_h));
                            if on {
                                button = button.stroke(Stroke::new(1.5_f32, theme::ACCENT));
                            }
                            ui.add_sized([key_w, key_h], button).clicked()
                        }
                    };
                    if clicked {
                        pressed = Some(def.key);
                    }
                }
            });
        }
    });
    pressed
}
