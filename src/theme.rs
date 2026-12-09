use eframe::egui::{
    self, Color32, Context, FontId, Frame, Response, RichText, Stroke, TextStyle, Ui, vec2,
};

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
                canvas: [0x172746, 0x241f40, 0x0d1827, 0x0e202c].map(rgb),
                stripe: rgb(0x1f2c41),
                field: rgb(0x101a2b),
                line: rgb(0x536681),
                glass: Color32::from_rgba_unmultiplied(30, 42, 64, 206),
            }
        } else {
            Self {
                ink: rgb(0x172441),
                muted: rgb(0x53647d),
                surface: Color32::WHITE,
                edge: rgb(0xd5deef),
                link: rgb(0x2c51bd),
                selected: rgb(0xdce8ff),
                action: rgb(0x3459c9),
                metrics: [0x3057c6, 0xb52e4c, 0x94540c, 0x7044b7, 0x087669].map(rgb),
                canvas: [0xd9e8ff, 0xe9e5fb, 0xf4f7fc, 0xe5f5f7].map(rgb),
                stripe: rgb(0xf4f7fc),
                field: rgb(0xfafdff),
                line: rgb(0xa0b0c9),
                glass: Color32::from_white_alpha(180),
            }
        }
    }
}

pub fn palette(ui: &Ui) -> Palette {
    Palette::new(ui.visuals().dark_mode)
}

pub fn backdrop(ui: &Ui) {
    let rect = ui.clip_rect();
    let mut mesh = egui::Mesh::default();
    for (point, color) in [
        rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom(),
    ].into_iter().zip(palette(ui).canvas) {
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
        .stroke(Stroke::new(1.0, if ui.visuals().dark_mode {
            Color32::from_white_alpha(32)
        } else {
            Color32::from_white_alpha(230)
        }))
        .shadow(egui::epaint::Shadow {
            offset: [0, 4], blur: 16, spread: 0,
            color: Color32::from_black_alpha(if ui.visuals().dark_mode { 30 } else { 12 }),
        })
}

pub fn primary(ui: &mut Ui, text: &str) -> Response {
    let p = palette(ui);
    ui.add(egui::Button::new(RichText::new(text).strong().color(Color32::WHITE))
        .min_size(vec2(0.0, 34.0)).corner_radius(11).fill(p.action))
}

pub fn configure(context: &Context) {
    context.all_styles_mut(|style| {
        for (text, size) in [
            (TextStyle::Heading, 22.0),
            (TextStyle::Body, 15.0),
            (TextStyle::Button, 14.0),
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
        v.window_stroke = Stroke::new(1.0, p.edge);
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
        v.selection.stroke = Stroke::new(1.5, p.link);
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.edge);
        v.widgets.noninteractive.fg_stroke.color = p.ink;
        v.widgets.noninteractive.bg_fill = p.stripe;
        for (widget, fill, outline, width) in [
            (&mut v.widgets.inactive, p.surface, p.edge, 1.0),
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
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(color: Color32) -> f32 {
        let [r, g, b, _] = egui::Rgba::from(color).to_array();
        0.2126*r + 0.7152*g + 0.0722*b
    }

    #[test]
    fn both_palettes_keep_text_legible() {
        for p in [Palette::new(false), Palette::new(true)] {
            let check = |a, b| {
                let (a, b) = (luminance(a), luminance(b));
                assert!((a.max(b)+0.05)/(a.min(b)+0.05) >= 4.5);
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
