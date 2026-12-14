use super::*;

#[test]
fn dashboard_renders_at_minimum_size_in_both_languages_and_themes() {
    let date = NaiveDate::from_ymd_opt(2026, 12, 11).unwrap();
    for dark in [false, true] {
        for khmer in [false, true] {
            let ctx = Context::default();
            crate::ui::khmer::install(&ctx);
            theme::configure(&ctx);
            let prefs = Preferences {
                dark,
                khmer,
                sidebar_collapsed: false,
                #[cfg(windows)]
                security: Default::default(),
            };
            prefs.apply(&ctx);
            let mut tracker = Tracker::empty(prefs);
            tracker.document = Some(Document::default());
            for width in [640., 800., 920., 960., 1160.] {
                let size = egui::vec2(width, 480.);
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                    ..Default::default()
                };
                let _ = ctx.run(input, |ctx| {
                    tracker.sidebar(ctx, date);
                    egui::CentralPanel::default()
                        .frame(egui::Frame::central_panel(&ctx.style()).inner_margin(16))
                        .show(ctx, |ui| {
                            tracker.header(ui, date);
                            tracker.dashboard(ui, date);
                            assert_eq!(ui.visuals().dark_mode, dark);
                            assert_eq!(crate::ui::i18n::is_khmer(ui), khmer);
                            assert!(ui.min_rect().right() <= width, "{:?}", ui.min_rect());
                            let font = FontId::proportional(15.);
                            for c in tr(ui, "Daily Work Tracker").chars() {
                                assert!(ui.fonts_mut(|fonts| fonts.has_glyph(&font, c)));
                            }
                        });
                });
                tracker
                    .document
                    .as_mut()
                    .unwrap()
                    .tickets
                    .push(Ticket::new(1, date));
            }
        }
    }
}

#[test]
fn pages_limit_visible_tickets_and_clamp_after_filtering() {
    let ctx = Context::default();
    crate::ui::khmer::install(&ctx);
    let today = NaiveDate::from_ymd_opt(2026, 12, 11).unwrap();
    let mut tracker = Tracker::empty(Preferences::default());
    let mut doc = Document::default();
    for id in 1..=51 {
        let mut ticket = Ticket::new(id, today);
        ticket.id = format!("INC-{id:02}");
        doc.tickets.push(ticket);
    }
    tracker.document = Some(doc);
    for (page, expected) in [(0, 25), (1, 25), (2, 1), (3, 1)] {
        tracker.page = page;
        if page == 3 {
            tracker.view.filters[0].min = "INC-01".into();
        }
        let output = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| tracker.dashboard(ui, today));
        });
        let shown=output.shapes.iter().filter(|s|matches!(&s.shape,egui::Shape::Text(t) if t.galley.text().strip_prefix("INC-").is_some_and(|id|id.parse::<usize>().is_ok()))).count();
        assert_eq!(shown, expected);
    }
    assert_eq!(tracker.page, 0);
}

#[test]
fn note_formatting_respects_unicode_and_selected_lines() {
    let mut title = "ខ្មែរ\nDetails".to_owned();
    format_lines(&mut title, 0..5, Format::Heading);
    assert_eq!(title, "# ខ្មែរ\nDetails");
    format_lines(&mut title, 0..0, Format::Subheading);
    assert_eq!(title, "## ខ្មែរ\nDetails");
    let mut text = "ខ្មែរ\none\ntwo\nlast".to_owned();
    format_lines(&mut text, 6..14, Format::Bullets);
    assert_eq!(text, "ខ្មែរ\n- one\n- two\nlast");
    format_lines(&mut text, 6..17, Format::Numbers);
    assert_eq!(text, "ខ្មែរ\n1. one\n2. two\nlast");
    format_lines(&mut text, 1..1, Format::Code);
    assert!(text.starts_with("~~~\nខ្មែរ\n~~~\n1. one"));
    let mut empty = String::new();
    assert_eq!(format_lines(&mut empty, 0..0, Format::Code), 4);
    assert_eq!(empty, "~~~\n\n~~~");
}

#[test]
fn code_block_keeps_indent_and_uses_a_fence_longer_than_the_note() {
    assert_eq!(
        fenced_code_block("  command --flag  \n"),
        "~~~\n  command --flag  \n~~~"
    );
    assert_eq!(
        fenced_code_block("first\n~~~\nlast"),
        "~~~~\nfirst\n~~~\nlast\n~~~~"
    );
}

#[test]
fn ticket_preview_paints_markdown_without_changing_the_source() {
    let mut ticket = Ticket::new(1, NaiveDate::from_ymd_opt(2026, 12, 10).unwrap());
    let source =
        "# Investigation\n\n**ខ្មែរ**\n\n- **Restarted** the job.\n\n~~~text\nworker ready\n~~~";
    ticket.description = source.into();
    let mut cache = CommonMarkCache::default();
    let context = Context::default();
    crate::ui::khmer::install(&context);
    let output = context.run(egui::RawInput::default(), |context| {
        egui::CentralPanel::default().show(context, |ui| {
            ticket_preview(ui, &ticket, &mut cache);
        });
    });
    let text = output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::Shape::Text(text) => Some(text.galley.text()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(text.contains("Investigation"));
    assert!(text.contains("ខ្មែរ"));
    assert!(text.contains("Restarted"));
    assert!(text.contains("worker ready"));
    assert!(!text.contains("# Investigation"));
    assert_eq!(ticket.description, source);
}

#[test]
fn productivity_pages_fit_both_layouts() {
    for khmer in [false, true] {
        let ctx = Context::default();
        crate::ui::khmer::install(&ctx);
        theme::configure(&ctx);
        let prefs = Preferences {
            khmer,
            dark: khmer,
            ..Default::default()
        };
        prefs.apply(&ctx);
        let mut tracker = Tracker::empty(prefs);
        tracker.document = Some(Document::default());
        for width in [640., 1160.] {
            for page in productivity::Page::ALL {
                tracker.productivity.page = Some(page);
                let output = ctx.run(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(width, 480.),
                        )),
                        ..Default::default()
                    },
                    |ctx| {
                        tracker.productivity_screen(ctx);
                    },
                );
                let title = if khmer {
                    crate::ui::i18n::translate(page.label())
                } else {
                    page.label()
                };
                assert!(output.shapes.iter().any(|s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.text()==title && t.visual_bounding_rect().right()<=width)),"{title}");
            }
        }
    }
}

#[test]
fn productivity_save_failure_preserves_unsaved_note() {
    let mut tracker = Tracker::empty(Preferences::default());
    tracker.document = Some(Document::default());
    tracker.productivity.note.title = "Draft".into();
    tracker.apply_productivity(productivity::Action::SaveNote);
    assert!(
        tracker
            .document
            .as_ref()
            .unwrap()
            .productivity
            .notes
            .is_empty()
    );
    assert_eq!(tracker.productivity.note.title, "Draft");
    let dir = tempfile::tempdir().unwrap();
    tracker.store = Some(Store::open(dir.path()).unwrap());
    tracker.apply_productivity(productivity::Action::SaveNote);
    let doc = tracker.store.as_ref().unwrap().load().unwrap();
    assert_eq!(doc.productivity.notes[0].title, "Draft");
}

#[test]
fn productivity_navigation_has_khmer_labels() {
    for page in productivity::Page::ALL {
        assert_ne!(page.label(), crate::ui::i18n::translate(page.label()));
    }
}

#[test]
fn knowledge_link_opens_the_correct_ticket() {
    let ctx = Context::default();
    let mut tracker = Tracker::empty(Preferences::default());
    let mut doc = Document::default();
    let mut t = Ticket::new(1, Local::now().date_naive());
    t.id = "KB-123".into();
    doc.tickets.push(t);
    doc.productivity
        .notes
        .push(crate::domain::productivity::Note {
            ticket: Some(1),
            title: "Test".into(),
            ..Default::default()
        });
    tracker.document = Some(doc);
    tracker.productivity.page = Some(productivity::Page::Knowledge);
    let mut frame = |events| {
        ctx.run(
            egui::RawInput {
                events,
                ..Default::default()
            },
            |ctx| tracker.productivity_screen(ctx),
        )
    };
    let pos = frame(vec![])
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.text() == "KB-123" => {
                Some(t.visual_bounding_rect().center())
            }
            _ => None,
        })
        .unwrap();
    frame(
        [true, false]
            .map(|pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            })
            .into(),
    );
    assert!(tracker.productivity.page.is_none());
    assert_eq!(tracker.editor.unwrap().ticket.key, 1);
}

#[test]
fn resume_skips_yesterdays_paused_weekly_ticket() {
    use crate::domain::productivity::{Frequency, Schedule};
    let today = Local::now().date_naive();
    let mut tracker = Tracker::empty(Preferences::default());
    let dir = tempfile::tempdir().unwrap();
    tracker.store = Some(Store::open(dir.path()).unwrap());
    let mut doc = Document::default();
    doc.productivity.schedules.push(Schedule {
        start: today.pred_opt().unwrap(),
        frequency: Frequency::Weekly,
        paused: true,
        title: "Review".into(),
        last: None,
        resumed: None,
    });
    tracker.document = Some(doc);
    tracker.apply_productivity(productivity::Action::Pause(0));
    let mut doc = tracker.document.unwrap();
    assert!(!doc.generate(today).unwrap());
    assert!(doc.generate(today + chrono::Duration::days(6)).unwrap());
}
