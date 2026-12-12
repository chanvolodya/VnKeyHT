use egui::{
    Color32, FontData, FontDefinitions, FontFamily, FontId, Frame, Margin, RichText, Sense, Stroke,
    TextStyle, Theme, ThemePreference, Ui,
};

use crate::config;

use super::Page;

pub(super) const ACCENT: Color32 = Color32::from_rgb(47, 111, 237);
pub(super) const SIDEBAR_WIDTH: f32 = 172.0;

#[derive(Clone, Copy)]
pub(super) struct Palette {
    pub canvas: Color32,
    pub sidebar: Color32,
    pub surface: Color32,
    pub border: Color32,
    pub muted: Color32,
    pub selection: Color32,
    pub selection_text: Color32,
}

impl Palette {
    pub fn from_ui(ui: &Ui) -> Self {
        Self::for_theme(ui.ctx().theme())
    }

    pub fn for_theme(theme: Theme) -> Self {
        let [canvas, sidebar, surface, border, muted, selection, selection_text] = match theme {
            Theme::Light => [
                0xf4f6fb, 0xffffff, 0xffffff, 0xe0e6ef, 0x52617a, 0xe7eeff, 0x164cae,
            ],
            Theme::Dark => [
                0x141922, 0x191f2b, 0x202837, 0x354258, 0xaab7cd, 0x243a66, 0xcad9ff,
            ],
        }
        .map(|hex| Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8));
        Self {
            canvas,
            sidebar,
            surface,
            border,
            muted,
            selection,
            selection_text,
        }
    }

    pub fn card<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R {
        Frame::new()
            .fill(self.surface)
            .stroke(Stroke::new(1.0_f32, self.border))
            .corner_radius(10)
            .inner_margin(14)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                content(ui)
            })
            .inner
    }
}

pub(super) fn load_fonts(ctx: &egui::Context) {
    #[cfg(windows)]
    let paths = [r"C:\Windows\Fonts\segoeui.ttf"];
    #[cfg(target_os = "macos")]
    let paths = [
        "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
        "/Library/Fonts/Arial Unicode.ttf",
        "/System/Library/Fonts/Supplemental/Arial.ttf",
    ];
    #[cfg(target_os = "linux")]
    let paths = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
    ];
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    let paths: [&str; 0] = [];
    if let Some(bytes) = paths.iter().find_map(|path| std::fs::read(path).ok()) {
        let mut fonts = FontDefinitions::default();
        let name = "system_vietnamese".to_owned();
        fonts
            .font_data
            .insert(name.clone(), FontData::from_owned(bytes).into());
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, name.clone());
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .push(name);
        ctx.set_fonts(fonts);
    }
}

pub(super) fn apply(ctx: &egui::Context, theme: config::Theme) {
    ctx.set_theme(match theme {
        config::Theme::System => ThemePreference::System,
        config::Theme::Light => ThemePreference::Light,
        config::Theme::Dark => ThemePreference::Dark,
    });
    for theme in [Theme::Light, Theme::Dark] {
        let palette = Palette::for_theme(theme);
        ctx.style_mut_of(theme, |style| {
            style.spacing.item_spacing = egui::vec2(9.0, 9.0);
            style.spacing.interact_size.y = 30.0;
            style.spacing.button_padding = egui::vec2(10.0, 5.0);
            style.spacing.window_margin = Margin::same(14);
            style
                .text_styles
                .insert(TextStyle::Body, FontId::proportional(14.0));
            style
                .text_styles
                .insert(TextStyle::Button, FontId::proportional(14.0));
            style
                .text_styles
                .insert(TextStyle::Small, FontId::proportional(12.0));
            style.visuals.panel_fill = palette.canvas;
            style.visuals.window_fill = palette.surface;
            style.visuals.extreme_bg_color = palette.canvas;
            style.visuals.hyperlink_color = palette.selection_text;
            style.visuals.selection.bg_fill = ACCENT;
            style.visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
            for widget in [
                &mut style.visuals.widgets.noninteractive,
                &mut style.visuals.widgets.inactive,
                &mut style.visuals.widgets.hovered,
                &mut style.visuals.widgets.active,
                &mut style.visuals.widgets.open,
            ] {
                widget.corner_radius = 10.into();
            }
        });
    }
}

pub(super) fn nav_button(
    ui: &mut Ui,
    palette: Palette,
    page: Page,
    selected: bool,
) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 37.0), Sense::click());
    let label = page.label();
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, label)
    });
    let active = selected || response.hovered() || response.has_focus();
    if active {
        ui.painter().rect_filled(rect, 9, palette.selection);
    }
    let text = if active {
        palette.selection_text
    } else {
        ui.visuals().text_color()
    };
    let icon_origin = egui::pos2(rect.left() + 12.0, rect.center().y - 8.0);
    let icon_color = if active {
        palette.selection_text
    } else {
        palette.muted
    };
    paint_nav_icon(ui.painter(), icon_origin, page, icon_color);
    ui.painter().text(
        egui::pos2(rect.left() + 39.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        FontId::proportional(14.0),
        text,
    );
    response
}

fn paint_nav_icon(painter: &egui::Painter, origin: egui::Pos2, page: Page, color: Color32) {
    let point = |x, y| origin + egui::vec2(x, y);
    let stroke = Stroke::new(1.5_f32, color);
    let line = |x1, y1, x2, y2| painter.line_segment([point(x1, y1), point(x2, y2)], stroke);
    match page {
        Page::General => {
            for y in [4.0, 8.0, 12.0] {
                line(2.0, y, 14.0, y);
            }
        }
        Page::Macros => {
            line(3.0, 3.0, 3.0, 10.0);
            line(3.0, 10.0, 13.0, 10.0);
            line(10.0, 7.0, 13.0, 10.0);
            line(10.0, 13.0, 13.0, 10.0);
        }
        Page::Convert => {
            line(2.0, 5.0, 14.0, 5.0);
            line(11.0, 2.0, 14.0, 5.0);
            line(14.0, 5.0, 11.0, 8.0);
            line(2.0, 11.0, 14.0, 11.0);
            line(5.0, 8.0, 2.0, 11.0);
            line(2.0, 11.0, 5.0, 14.0);
        }
        Page::Apps => {
            for (x, y) in [(2.0, 2.0), (9.0, 2.0), (2.0, 9.0), (9.0, 9.0)] {
                let tile = egui::Rect::from_min_size(point(x, y), egui::vec2(5.0, 5.0));
                painter.rect_stroke(tile, 1, stroke, egui::StrokeKind::Inside);
            }
        }
        Page::Stats => {
            for (x, height) in [(2.0, 5.0), (7.0, 8.0), (12.0, 12.0)] {
                painter.rect_filled(
                    egui::Rect::from_min_size(point(x, 14.0 - height), egui::vec2(2.0, height)),
                    0,
                    color,
                );
            }
        }
        Page::About => {
            painter.circle_stroke(point(8.0, 8.0), 6.0, stroke);
            painter.circle_filled(point(8.0, 5.0), 0.8, color);
            line(8.0, 8.0, 8.0, 11.0);
        }
    }
}

pub(super) fn switch(ui: &mut Ui, label: &str, enabled: &mut bool, large: bool) -> egui::Response {
    let size = if large {
        egui::vec2(58.0, 31.0)
    } else {
        egui::vec2(43.0, 24.0)
    };
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        *enabled = !*enabled;
        response.mark_changed();
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), *enabled, label)
    });
    let position = ui.ctx().animate_bool(response.id, *enabled);
    let radius = rect.height() / 2.0;
    let off = if ui.visuals().dark_mode {
        Color32::from_rgb(91, 107, 130)
    } else {
        Color32::from_rgb(118, 133, 156)
    };
    let fill = if *enabled { ACCENT } else { off };
    ui.painter().rect_filled(rect, radius, fill);
    if response.hovered() || response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(2.0),
            radius + 2.0,
            Stroke::new(1.0_f32, ACCENT),
            egui::StrokeKind::Outside,
        );
    }
    let x = egui::lerp(rect.left() + radius..=rect.right() - radius, position);
    ui.painter()
        .circle_filled(egui::pos2(x, rect.center().y), radius - 3.5, Color32::WHITE);
    response
}

pub(super) fn option(
    ui: &mut Ui,
    palette: Palette,
    label: &str,
    description: &str,
    value: &mut bool,
    large: bool,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            changed = switch(ui, label, value, large).changed();
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.label(
                    RichText::new(label)
                        .strong()
                        .size(if large { 18.0 } else { 14.0 }),
                );
                ui.label(RichText::new(description).size(12.0).color(palette.muted));
            });
        });
    });
    changed
}

pub(super) fn primary(ui: &mut Ui, label: &str) -> egui::Response {
    ui.add(egui::Button::new(RichText::new(label).color(Color32::WHITE).strong()).fill(ACCENT))
}

pub(super) fn section(ui: &mut Ui, label: &str) {
    ui.label(RichText::new(label).size(16.0).strong());
}
