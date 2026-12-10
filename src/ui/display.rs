use eframe::egui::{self, Color32, FontId, Pos2, Sense, Stroke, Vec2};

/// Draws a textbook-style stacked fraction, right-aligned by the caller's layout.
pub fn fraction(ui: &mut egui::Ui, num: &str, den: &str, size: f32, color: Color32) {
    let font = FontId::proportional(size);
    let g1 = ui.fonts(|f| f.layout_no_wrap(num.to_owned(), font.clone(), color));
    let g2 = ui.fonts(|f| f.layout_no_wrap(den.to_owned(), font.clone(), color));
    let bar_w = g1.size().x.max(g2.size().x).max(30.0) + 12.0;
    let height = g1.size().y + g2.size().y + 12.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(bar_w, height), Sense::hover());
    let painter = ui.painter();
    let cx = rect.center().x;
    let top = rect.top() + 1.0;
    painter.galley(Pos2::new(cx - g1.size().x / 2.0, top), g1.clone(), color);
    let bar_y = top + g1.size().y + 4.0;
    painter.line_segment(
        [
            Pos2::new(rect.left() + 6.0, bar_y),
            Pos2::new(rect.right() - 6.0, bar_y),
        ],
        Stroke::new(1.5_f32, color),
    );
    painter.galley(Pos2::new(cx - g2.size().x / 2.0, bar_y + 4.0), g2, color);
}

pub fn hint(ui: &mut egui::Ui, text: impl Into<String>) {
    ui.label(
        egui::RichText::new(text.into())
            .size(11.0)
            .color(crate::ui::theme::MUTED),
    );
}
