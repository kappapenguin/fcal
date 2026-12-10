use eframe::egui::{self, Align, Color32, CornerRadius, Layout, RichText, Stroke, Vec2};

use crate::calc::expr::AngleMode;
use crate::keys::{Key, Kind, ROWS};
use crate::ui::theme;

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

pub fn show(ui: &mut egui::Ui, angle: AngleMode, decimal_mode: bool) -> Option<Key> {
    let mut pressed = None;
    let gap = 5.0;
    let rows = ROWS.len() as f32;
    let avail = ui.available_size();
    let avail_h = (avail.y - 28.0).max(120.0);
    let key_h = ((avail_h - gap * (rows - 1.0) - 6.0) / rows).clamp(42.0, 96.0);
    let width = avail.x.min(560.0);
    let key_w = ((width - gap * 4.0 - 6.0) / 5.0).max(38.0);
    let num_font = (key_h * 0.30).clamp(19.0, 30.0);
    let eq_font = (key_h * 0.34).clamp(22.0, 34.0);
    let fn_font = (key_h * 0.21).clamp(14.0, 20.0);

    ui.with_layout(Layout::top_down(Align::Center), |ui| {
        ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
        for row in ROWS.iter() {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for def in row.iter() {
                    let label = if def.key == Key::ToggleAngle {
                        angle.label()
                    } else {
                        def.label
                    };
                    let (fill, edge, text_color) = palette(def.kind);
                    let on = def.key == Key::ToggleDecimal && decimal_mode;
                    let mut button = egui::Button::new(
                        RichText::new(label)
                            .size(match def.kind {
                                Kind::Num => num_font,
                                Kind::Equals => eq_font,
                                _ => fn_font,
                            })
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
                    if ui.add_sized([key_w, key_h], button).clicked() {
                        pressed = Some(def.key);
                    }
                }
            });
        }
    });
    pressed
}
