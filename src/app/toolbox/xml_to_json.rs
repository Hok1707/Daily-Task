use crate::{
    tools::xml_formatter::{self, Format},
    ui::i18n::tr,
};
use eframe::egui::{self, ScrollArea, TextEdit, Ui};

#[derive(Default)]
pub(super) struct Formatter {
    input: String,
    format: Format,
    result: Option<Result<String, &'static str>>,
}

impl Formatter {
    pub(super) fn show(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.heading(tr(ui, "XML to JSON"));
            let previous_format = self.format;
            ui.selectable_value(&mut self.format, Format::Readable, tr(ui, "Readable"));
            ui.selectable_value(&mut self.format, Format::Detailed, tr(ui, "Detailed"));
            if previous_format != self.format && self.result.is_some() {
                self.result = Some(xml_formatter::convert(&self.input, self.format));
            }
        });
        ui.separator();
        if ui.available_width() >= 820.0 {
            let height = (ui.available_height() - 70.0).max(100.0);
            ui.columns(2, |columns| {
                self.input_pane(&mut columns[0], height);
                self.output_pane(&mut columns[1], height);
            });
        } else {
            let height = ((ui.available_height() - 125.0) / 2.0).max(75.0);
            ScrollArea::vertical()
                .id_salt("formatter_panes")
                .show(ui, |ui| {
                    self.input_pane(ui, height);
                    ui.separator();
                    self.output_pane(ui, height);
                });
        }
    }

    fn input_pane(&mut self, ui: &mut Ui, height: f32) {
        let label = ui.label(tr(ui, "XML"));
        let edited = ScrollArea::vertical()
            .id_salt("formatter_xml")
            .max_height(height)
            .show(ui, |ui| {
                ui.add_sized(
                    [ui.available_width(), height],
                    TextEdit::multiline(&mut self.input)
                        .code_editor()
                        .lock_focus(false),
                )
                .labelled_by(label.id)
                .changed()
            })
            .inner;
        if edited {
            self.result = None;
        }
        if ui.button(tr(ui, "Convert")).clicked() {
            self.result = Some(xml_formatter::convert(&self.input, self.format));
        }
    }

    fn output_pane(&self, ui: &mut Ui, height: f32) {
        let label = ui.label(tr(ui, "JSON"));
        let mut output = match &self.result {
            Some(Ok(json)) => json.as_str(),
            _ => "",
        };
        ScrollArea::vertical()
            .id_salt("formatter_json")
            .max_height(height)
            .show(ui, |ui| {
                ui.add_sized(
                    [ui.available_width(), height],
                    TextEdit::multiline(&mut output).font(egui::TextStyle::Monospace),
                )
                .labelled_by(label.id);
            });
        if ui
            .add_enabled(!output.is_empty(), egui::Button::new(tr(ui, "Copy JSON")))
            .clicked()
        {
            ui.ctx().copy_text(output.to_owned());
        }
        if let Some(Err(error)) = self.result {
            ui.colored_label(ui.visuals().error_fg_color, tr(ui, error));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, FullOutput, Modifiers, OutputCommand, PointerButton, Pos2, RawInput, Rect};

    fn label(output: &FullOutput, text: &str) -> Pos2 {
        output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(label) if label.galley.text() == text => {
                    Some(label.visual_bounding_rect().center())
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("Missing visible label: {text}"))
    }

    fn click(pos: Pos2) -> impl Iterator<Item = Event> {
        [true, false]
            .into_iter()
            .map(move |pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            })
    }

    #[test]
    fn switching_tools_preserves_the_xml_result() {
        use super::super::{Tool, Toolbox};
        let context = egui::Context::default();
        let mut toolbox = Toolbox::new(Tool::XmlToJson);
        toolbox.xml.input = "<saved/>".into();
        let mut frame = |events| {
            context.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1160., 640.))),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    toolbox.show(ctx);
                },
            )
        };
        let output = frame(vec![]);
        let output = frame(click(label(&output, "Convert")).collect());
        frame(click(label(&output, "SQL formatter")).collect());
        let output = frame(vec![]);
        frame(click(label(&output, "XML to JSON")).collect());
        let output = frame(vec![]);
        let output = frame(click(label(&output, "Copy JSON")).collect());
        assert_eq!(
            output.platform_output.commands,
            vec![OutputCommand::CopyText("{\n  \"saved\": \"\"\n}".into())]
        );
    }

    #[test]
    fn formatter_pastes_converts_copies_and_recovers_at_both_widths() {
        for width in [640.0, 1160.0] {
            let context = egui::Context::default();
            let mut toolbox = super::super::Toolbox::new(super::super::Tool::XmlToJson);
            let mut closed = false;
            let mut frame = |events| {
                context.run(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            Pos2::ZERO,
                            egui::vec2(width, 480.0),
                        )),
                        events,
                        ..Default::default()
                    },
                    |ctx| closed = toolbox.show(ctx),
                )
            };

            let output = frame(vec![]);
            let input = label(&output, "XML") + egui::vec2(0.0, 28.0);
            let convert = label(&output, "Convert");
            let copy = label(&output, "Copy JSON");
            assert!(
                frame(click(copy).collect())
                    .platform_output
                    .commands
                    .is_empty()
            );

            frame(click(input).collect());
            frame(vec![Event::Paste("<item".into())]);
            let output = frame(click(convert).collect());
            label(&output, "Enter one well-formed XML document.");
            assert!(
                frame(click(copy).collect())
                    .platform_output
                    .commands
                    .is_empty()
            );

            frame(click(input).collect());
            frame(vec![
                Event::Key {
                    key: egui::Key::A,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::COMMAND,
                },
                Event::Paste("<item/>".into()),
            ]);
            let converted = frame(click(convert).collect());
            let output = frame(click(label(&converted, "Copy JSON")).collect());
            let expected = "{\n  \"item\": \"\"\n}".to_owned();
            assert_eq!(
                output.platform_output.commands,
                vec![OutputCommand::CopyText(expected)]
            );

            let detailed = frame(click(label(&output, "Detailed")).collect());
            let copied = frame(click(label(&detailed, "Copy JSON")).collect());
            assert_eq!(
                copied.platform_output.commands,
                vec![OutputCommand::CopyText(
                    xml_formatter::convert("<item/>", Format::Detailed).unwrap()
                )],
            );

            frame(click(input).collect());
            frame(vec![Event::Paste("x".into())]);
            let output = frame(click(copy).collect());
            assert!(output.platform_output.commands.is_empty());
            frame(click(label(&output, "Back to Tickets")).collect());
            assert!(closed);
        }
    }
}
