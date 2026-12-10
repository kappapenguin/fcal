use eframe::egui::{self, Color32, CornerRadius, Stroke, Vec2};

pub const BG: Color32 = Color32::from_rgb(18, 16, 12);
pub const PANEL: Color32 = Color32::from_rgb(33, 26, 18);
pub const DISPLAY_BG: Color32 = Color32::from_rgb(11, 9, 6);
pub const MID: Color32 = Color32::from_rgb(51, 40, 27);
pub const BORDER: Color32 = Color32::from_rgb(90, 71, 40);
pub const TEXT: Color32 = Color32::from_rgb(255, 255, 255);
pub const MUTED: Color32 = Color32::from_rgb(201, 185, 148);
pub const ACCENT: Color32 = Color32::from_rgb(217, 164, 65);
pub const BLUE: Color32 = Color32::from_rgb(181, 106, 60);
pub const RED: Color32 = Color32::from_rgb(217, 122, 90);
pub const CURVE: Color32 = Color32::from_rgb(232, 169, 79);

pub const NUM_KEY: Color32 = Color32::from_rgb(59, 47, 30);
pub const NUM_KEY_EDGE: Color32 = Color32::from_rgb(107, 83, 48);
pub const FN_KEY: Color32 = Color32::from_rgb(36, 29, 20);
pub const FN_KEY_EDGE: Color32 = Color32::from_rgb(74, 59, 37);
pub const OP_KEY: Color32 = Color32::from_rgb(43, 64, 56);
pub const OP_KEY_EDGE: Color32 = Color32::from_rgb(78, 114, 99);
pub const AC_KEY: Color32 = Color32::from_rgb(107, 42, 32);
pub const AC_KEY_EDGE: Color32 = Color32::from_rgb(154, 74, 54);
pub const EQ_KEY: Color32 = Color32::from_rgb(138, 90, 34);
pub const EQ_KEY_EDGE: Color32 = Color32::from_rgb(192, 138, 58);
pub const EQ_TEXT: Color32 = Color32::from_rgb(255, 255, 255);
pub const TOGGLE_ON: Color32 = Color32::from_rgb(74, 56, 32);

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
    style.visuals.selection.bg_fill = Color32::from_rgb(92, 66, 33);
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(70, 55, 34);
    style.visuals.widgets.active.bg_fill = Color32::from_rgb(84, 66, 40);
    style.spacing.item_spacing = Vec2::new(6.0, 6.0);
    style.spacing.button_padding = Vec2::new(6.0, 5.0);
    ctx.set_style(style);
}
