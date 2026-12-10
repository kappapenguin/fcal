use eframe::egui::{self, Color32, CornerRadius, Stroke, Vec2};

pub const BG: Color32 = Color32::from_rgb(14, 16, 21);
pub const PANEL: Color32 = Color32::from_rgb(22, 26, 33);
pub const DISPLAY_BG: Color32 = Color32::from_rgb(10, 12, 16);
pub const MID: Color32 = Color32::from_rgb(34, 40, 50);
pub const BORDER: Color32 = Color32::from_rgb(45, 52, 64);
pub const TEXT: Color32 = Color32::from_rgb(232, 238, 246);
pub const MUTED: Color32 = Color32::from_rgb(140, 152, 168);
pub const ACCENT: Color32 = Color32::from_rgb(255, 159, 67);
pub const BLUE: Color32 = Color32::from_rgb(74, 158, 255);
pub const RED: Color32 = Color32::from_rgb(232, 84, 84);
pub const CURVE: Color32 = Color32::from_rgb(255, 176, 84);

// Key palette: graphite body, light numerals.
pub const NUM_KEY: Color32 = Color32::from_rgb(52, 59, 72);
pub const NUM_KEY_EDGE: Color32 = Color32::from_rgb(72, 81, 97);
pub const FN_KEY: Color32 = Color32::from_rgb(30, 35, 44);
pub const FN_KEY_EDGE: Color32 = Color32::from_rgb(48, 55, 67);
pub const OP_KEY: Color32 = Color32::from_rgb(35, 55, 76);
pub const OP_KEY_EDGE: Color32 = Color32::from_rgb(55, 80, 108);
pub const AC_KEY: Color32 = Color32::from_rgb(122, 46, 46);
pub const AC_KEY_EDGE: Color32 = Color32::from_rgb(160, 66, 66);
pub const EQ_KEY: Color32 = Color32::from_rgb(28, 92, 168);
pub const EQ_KEY_EDGE: Color32 = Color32::from_rgb(60, 130, 214);
pub const TOGGLE_ON: Color32 = Color32::from_rgb(92, 66, 24);

pub fn install(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::dark();
    style.visuals.panel_fill = BG;
    style.visuals.window_fill = PANEL;
    style.visuals.extreme_bg_color = DISPLAY_BG;
    style.visuals.faint_bg_color = MID;
    style.visuals.override_text_color = Some(TEXT);
    style.visuals.window_corner_radius = CornerRadius::same(12);
    style.visuals.menu_corner_radius = CornerRadius::same(10);
    style.visuals.selection.bg_fill = Color32::from_rgb(44, 80, 130);
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(58, 66, 80);
    style.visuals.widgets.active.bg_fill = Color32::from_rgb(70, 78, 92);
    style.spacing.item_spacing = Vec2::new(6.0, 6.0);
    style.spacing.button_padding = Vec2::new(6.0, 5.0);
    ctx.set_style(style);
}
