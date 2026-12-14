use eframe::egui::{
    self, Color32, Context, FontId, Frame, Response, RichText, Stroke, TextStyle, Ui, vec2,
};

use eframe::egui::{Id, Theme};
impl crate::storage::preferences::Preferences {
    pub fn apply(self, context: &Context) {
        context.set_theme(if self.dark { Theme::Dark } else { Theme::Light });
        context.data_mut(|data| data.insert_temp(Id::new("khmer_ui"), self.khmer));
        context.request_repaint();
    }
}

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub ink: Color32,
    pub muted: Color32,
    pub surface: Color32,
    pub edge: Color32,
    pub link: Color32,
    pub selected: Color32,
    pub action: Color32,
    pub metrics: [Color32; 5],
    canvas: [Color32; 4],
    stripe: Color32,
    field: Color32,
    line: Color32,
    glass: Color32,
}

impl Palette {
    fn new(dark: bool) -> Self {
        if dark {
            Self {
                ink: rgb(0xf0f4ff),
                muted: rgb(0xb2c0d7),
                surface: rgb(0x192336),
                edge: rgb(0x35445c),
                link: rgb(0xa3bdff),
                selected: rgb(0x304674),
                action: rgb(0x3d5fc6),
                metrics: [0x98bbff, 0xff9da9, 0xf5c47c, 0xc3a9ff, 0x65dac8].map(rgb),
                canvas: if cfg!(windows) {
                    [0x20252d, 0x191d24, 0x14171c, 0x1a2027]
                } else {
                    [0x172746, 0x241f40, 0x0d1827, 0x0e202c]
                }
                .map(rgb),
                stripe: rgb(0x1f2c41),
                field: rgb(0x101a2b),
                line: rgb(0x536681),
                glass: Color32::from_rgba_unmultiplied(30, 42, 64, 206),
            }
        } else {
            Self {
                ink: rgb(0x15263b),
                muted: rgb(0x495c71),
                surface: Color32::WHITE,
                edge: rgb(0xd6dfe8),
                link: rgb(0x114fab),
                selected: rgb(0xe5efff),
                action: rgb(0x1456ba),
                metrics: [0x1456ba, 0xad253e, 0x884508, 0x623eae, 0x006958].map(rgb),
                canvas: [rgb(0xf3f6f9); 4],
                stripe: rgb(0xf5f8fb),
                field: Color32::WHITE,
                line: rgb(0x687b91),
                glass: Color32::WHITE,
            }
        }
    }
}

pub fn palette(ui: &Ui) -> Palette {
    Palette::new(ui.visuals().dark_mode)
}

pub fn backdrop(ui: &Ui) {
    let rect = ui.clip_rect();
    if !ui.visuals().dark_mode {
        ui.painter().rect_filled(rect, 0, palette(ui).canvas[0]);
        return;
    }
    let mut mesh = egui::Mesh::default();
    for (point, color) in [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
    ]
    .into_iter()
    .zip(palette(ui).canvas)
    {
        mesh.colored_vertex(point, color);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(mesh));
}

pub fn glass(ui: &Ui) -> Frame {
    let p = palette(ui);
    Frame::new()
        .inner_margin(14)
        .corner_radius(18)
        .fill(p.glass)
        .stroke(Stroke::new(
            1.0_f32,
            if ui.visuals().dark_mode {
                Color32::from_white_alpha(32)
            } else {
                Color32::from_white_alpha(230)
            },
        ))
        .shadow(egui::epaint::Shadow {
            offset: [0, 4],
            blur: 16,
            spread: 0,
            color: Color32::from_black_alpha(if ui.visuals().dark_mode { 30 } else { 12 }),
        })
}

pub fn primary(ui: &mut Ui, text: &str) -> Response {
    let p = palette(ui);
    let response = ui.add(
        egui::Button::new(RichText::new(text).strong().color(Color32::WHITE))
            .min_size(vec2(0.0, 34.0))
            .corner_radius(if ui.visuals().dark_mode { 11 } else { 8 })
            .fill(p.action),
    );
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.expand(3.),
            10,
            Stroke::new(2.0_f32, p.link),
            egui::StrokeKind::Inside,
        );
    }
    response
}

pub fn configure(context: &Context) {
    context.all_styles_mut(|style| {
        for (text, size) in [
            (TextStyle::Heading, if cfg!(windows) { 25.0 } else { 22.0 }),
            (TextStyle::Body, 15.0),
            (TextStyle::Button, if cfg!(windows) { 15.0 } else { 14.0 }),
            (TextStyle::Small, 13.0),
        ] {
            style.text_styles.insert(text, FontId::proportional(size));
        }
        style.spacing.item_spacing = vec2(8.0, 8.0);
        style.spacing.button_padding = vec2(11.0, 6.0);
        style.spacing.interact_size.y = 31.0;
        style.spacing.window_margin = 18.into();
        style.spacing.menu_margin = 8.into();
        style.animation_time = 0.14;
        let v = &mut style.visuals;
        let p = Palette::new(v.dark_mode);
        v.override_text_color = Some(p.ink);
        v.weak_text_color = Some(p.muted);
        v.panel_fill = p.canvas[2];
        v.window_fill = p.surface;
        v.window_stroke = Stroke::new(1.0_f32, p.edge);
        v.window_corner_radius = 18.into();
        v.menu_corner_radius = 12.into();
        v.faint_bg_color = p.stripe;
        v.extreme_bg_color = p.field;
        v.text_edit_bg_color = Some(p.field);
        v.code_bg_color = p.stripe;
        v.hyperlink_color = p.link;
        v.error_fg_color = p.metrics[1];
        v.warn_fg_color = p.metrics[2];
        v.selection.bg_fill = p.selected;
        v.selection.stroke = Stroke::new(1.5_f32, p.link);
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.edge);
        v.widgets.noninteractive.fg_stroke.color = p.ink;
        v.widgets.noninteractive.bg_fill = p.stripe;
        for (widget, fill, outline, width) in [
            (&mut v.widgets.inactive, p.surface, p.edge, 1.0_f32),
            (&mut v.widgets.hovered, p.stripe, p.link, 1.0),
            (&mut v.widgets.active, p.selected, p.link, 1.5),
            (&mut v.widgets.open, p.selected, p.link, 1.0),
        ] {
            widget.bg_fill = p.line;
            widget.weak_bg_fill = fill;
            widget.fg_stroke.color = p.ink;
            widget.bg_stroke = Stroke::new(width, outline);
            widget.corner_radius = 9.into();
        }
        if !v.dark_mode {
            v.widgets.active.bg_stroke = Stroke::new(2.0_f32, p.link);
            v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.line);
            v.widgets.open.bg_stroke = Stroke::new(2.0_f32, p.link);
            v.selection.stroke = Stroke::new(2.0_f32, p.link);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(color: Color32) -> f32 {
        let [r, g, b, _] = egui::Rgba::from(color).to_array();
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    #[test]
    fn light_dashboard_contrast() {
        let p = Palette::new(false);
        for background in [p.surface, p.stripe, p.canvas[0], p.selected] {
            let ratio =
                |foreground| (luminance(background) + 0.05) / (luminance(foreground) + 0.05);
            assert!(ratio(p.line) >= 3.0);
            for color in [p.muted, p.link, p.ink].into_iter().chain(p.metrics) {
                assert!(ratio(color) >= 4.5, "{color:?} on {background:?}");
            }
        }
    }

    #[test]
    fn both_palettes_keep_text_legible() {
        for p in [Palette::new(false), Palette::new(true)] {
            let check = |a, b| {
                let (a, b) = (luminance(a), luminance(b));
                assert!((a.max(b) + 0.05) / (a.min(b) + 0.05) >= 4.5);
            };
            check(Color32::WHITE, p.action);
            for background in [p.surface, p.stripe, p.field, p.selected] {
                check(p.ink, background);
            }
            for color in [p.muted, p.link].into_iter().chain(p.metrics) {
                check(color, p.surface);
                check(color, p.stripe);
            }
        }
    }
}
