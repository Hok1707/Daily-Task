use eframe::egui::{Context, FontData, FontDefinitions};
pub fn install(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "Khmer".into(),
        FontData::from_static(include_bytes!("../../assets/NotoSansKhmer.ttf")).into(),
    );
    for family in fonts.families.values_mut() {
        family.push("Khmer".into());
    }
    ctx.set_fonts(fonts);
}

#[cfg(test)]
#[test]
fn typing_khmer_keeps_cursor_slots_and_shapes_the_cluster() {
    use eframe::egui::{self, FontId, RawInput};
    let ctx = Context::default();
    install(&ctx);
    let mut value = String::new();
    for events in [vec![], vec![egui::Event::Text("ខ្មែរ".into())]] {
        let _ = ctx.run(
            RawInput {
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let edit = egui::TextEdit::multiline(&mut value)
                        .font(FontId::proportional(20.0))
                        .show(ui);
                    edit.response.request_focus();
                    if !value.is_empty() {
                        let row = &edit.galley.rows[0];
                        assert_eq!(row.glyphs.len(), 5);
                        // HarfBuzz with Noto Sans Khmer gives 1211 font units at 1000 units/em.
                        assert!((row.size.x - 24.22).abs() < 1.0, "{}", row.size.x);
                        assert_eq!(row.visuals.mesh.vertices.len(), 16);
                    }
                });
            },
        );
    }
    assert_eq!(value, "ខ្មែរ");
}

#[cfg(test)]
#[test]
fn ellipsis_preserves_khmer_clusters_at_multiple_scales() {
    use eframe::egui::{
        Color32, FontId, RawInput,
        text::{LayoutJob, TextWrapping},
    };
    for scale in [1.0, 1.25, 2.0] {
        let ctx = Context::default();
        install(&ctx);
        ctx.set_pixels_per_point(scale);
        let _ = ctx.run(RawInput::default(), |ctx| {
            ctx.fonts_mut(|fonts| {
                let mut checked = 0;
                for width in 16..90 {
                    let mut job = LayoutJob::simple(
                        "ខ្មែរខ្មែរខ្មែរ".into(),
                        FontId::proportional(20.0),
                        Color32::WHITE,
                        width as f32,
                    );
                    job.wrap = TextWrapping::truncate_at_width(width as f32);
                    let galley = fonts.layout_job(job);
                    if galley.elided {
                        let glyphs = &galley.rows[0].glyphs;
                        assert_eq!(glyphs.last().unwrap().chr, '…');
                        let visible: String =
                            glyphs[..glyphs.len() - 1].iter().map(|g| g.chr).collect();
                        assert!(
                            ["", "ខ្មែ", "ខ្មែរ", "ខ្មែរខ្មែ", "ខ្មែរខ្មែរ", "ខ្មែរខ្មែរខ្មែ"]
                                .contains(&visible.as_str()),
                            "partial cluster at {scale}x, width {width}: {visible}"
                        );
                        checked += 1;
                    }
                }
                assert!(checked > 0);
            });
        });
    }
}
