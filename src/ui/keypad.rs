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
            Color32::from_rgb(206, 216, 228),
        ),
        Kind::Op => (
            theme::OP_KEY,
            theme::OP_KEY_EDGE,
            Color32::from_rgb(214, 232, 250),
        ),
        Kind::Accent => (
            theme::AC_KEY,
            theme::AC_KEY_EDGE,
            Color32::from_rgb(255, 226, 226),
        ),
        Kind::Equals => (theme::EQ_KEY, theme::EQ_KEY_EDGE, Color32::WHITE),
        Kind::Toggle => (
            theme::FN_KEY,
            theme::FN_KEY_EDGE,
            Color32::from_rgb(206, 216, 228),
        ),
    }
}

pub fn show(ui: &mut egui::Ui, angle: AngleMode, decimal_mode: bool) -> Option<Key> {
    let mut pressed = None;
    let gap = 5.0;
    let rows = ROWS.len() as f32;
    let avail = ui.available_size();
    let key_h = ((avail.y - gap * (rows - 1.0) - 6.0) / rows).clamp(31.0, 62.0);
    let width = avail.x.min(560.0);
    let key_w = ((width - gap * 4.0 - 6.0) / 5.0).max(38.0);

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
                                Kind::Num => 19.0,
                                Kind::Equals => 22.0,
                                _ => 14.0,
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
