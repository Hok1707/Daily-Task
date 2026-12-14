mod log;
mod xml_to_json;

pub(super) use crate::tools::Tool;
use crate::tools::convert::{Draft, MAX_TEXT};
use crate::{ui::i18n::tr, ui::theme};
use eframe::egui::{self, Context, ScrollArea, TextEdit, Ui};
use std::{
    collections::HashMap,
    io::Read,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};

struct Worker<T> {
    rx: mpsc::Receiver<Result<T, String>>,
    cancel: Arc<AtomicBool>,
}
impl<T> Drop for Worker<T> {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}
impl<T: Send + 'static> Worker<T> {
    fn spawn(
        ctx: &Context,
        task: impl FnOnce(&AtomicBool) -> anyhow::Result<T> + Send + 'static,
    ) -> Self {
        let (tx, rx) = mpsc::sync_channel(1);
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = task(&flag).map_err(|e| e.to_string());
            let _ = tx.send(result);
            ctx.request_repaint();
        });
        Self { rx, cancel }
    }
    fn poll(&self, ui: &mut Ui) -> Option<Result<T, String>> {
        match self.rx.try_recv() {
            Ok(result) => Some(result),
            Err(mpsc::TryRecvError::Disconnected) => Some(Err("Processing interrupted".into())),
            Err(mpsc::TryRecvError::Empty) => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    if ui.button(tr(ui, "Cancel")).clicked() {
                        self.cancel.store(true, Ordering::Relaxed);
                    }
                });
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(120));
                None
            }
        }
    }
}

#[derive(Default)]
pub(super) struct Toolbox {
    tool: Tool,
    inspector: Option<super::inspector::Inspector>,
    xml: xml_to_json::Formatter,
    drafts: HashMap<Tool, Draft>,
    log: log::Viewer,
    hash: Option<Worker<String>>,
    file: String,
}

impl Toolbox {
    pub(super) fn new(tool: Tool) -> Self {
        Self {
            tool,
            ..Default::default()
        }
    }
    pub(super) fn show(&mut self, ctx: &Context) -> bool {
        if let Some(tool) = &mut self.inspector {
            if tool.show_with_back(ctx, "Back to Toolbox") {
                self.inspector = None;
                ctx.request_repaint();
            }
            return false;
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(&ctx.style()).inner_margin(16))
            .show(ctx, |ui| {
                theme::backdrop(ui);
                let mut back = false;
                ui.horizontal_wrapped(|ui| {
                    back = ui.button(tr(ui, "Back to Tickets")).clicked();
                    ui.heading(tr(ui, "Developer Toolbox"));
                    if ui.button(tr(ui, "WAR Inspector")).clicked() {
                        self.inspector = Some(Default::default());
                        ctx.request_repaint();
                    }
                    if ui.ctx().content_rect().width() < 902. {
                        egui::ComboBox::from_id_salt("tool_choice")
                            .width(175.)
                            .selected_text(tr(ui, self.tool.label()))
                            .show_ui(ui, |ui| {
                                for tool in Tool::ALL {
                                    ui.selectable_value(&mut self.tool, tool, tr(ui, tool.label()));
                                }
                            });
                    }
                });
                ui.separator();
                if ui.available_width() >= 870. {
                    egui::SidePanel::left("utilities")
                        .resizable(false)
                        .exact_width(176.)
                        .show_inside(ui, |ui| {
                            ScrollArea::vertical().show(ui, |ui| {
                                for tool in Tool::ALL {
                                    ui.selectable_value(&mut self.tool, tool, tr(ui, tool.label()));
                                }
                            });
                        });
                }
                ui.push_id(self.tool, |ui| match self.tool {
                    Tool::Log => self.log.show(ui),
                    Tool::XmlToJson => self.xml.show(ui),
                    _ => self.editor(ui),
                });
                back
            })
            .inner
    }
    fn editor(&mut self, ui: &mut Ui) {
        let tool = self.tool;
        let draft = self.drafts.entry(tool).or_default();
        ui.heading(tr(ui, tool.label()));
        if tool == Tool::Hash
            && let Some(job) = &self.hash
        {
            if let Some(result) = job.poll(ui) {
                draft.output = Some(result);
                self.hash = None;
            } else {
                return;
            }
        }
        let mut run = false;
        ui.horizontal_wrapped(|ui| {
            let options = (draft.alternate, draft.uppercase);
            match tool {
                Tool::Sql => {
                    ui.checkbox(&mut draft.alternate, tr(ui, "Four spaces"));
                    ui.checkbox(&mut draft.uppercase, tr(ui, "Uppercase keywords"));
                }
                Tool::Json => {
                    ui.checkbox(&mut draft.alternate, tr(ui, "Minify"));
                }
                Tool::Regex => {
                    ui.checkbox(&mut draft.alternate, tr(ui, "Ignore case"));
                }
                Tool::Compare => {
                    ui.checkbox(&mut draft.alternate, tr(ui, "Differences only"));
                }
                Tool::Base64 => {
                    ui.checkbox(&mut draft.alternate, tr(ui, "Decode"));
                }
                Tool::Timestamp => {
                    ui.checkbox(&mut draft.alternate, tr(ui, "Milliseconds"));
                }
                Tool::Hash => {
                    if ui.button(tr(ui, "Hash file")).clicked()
                        && let Some(path) = rfd::FileDialog::new().pick_file()
                    {
                        self.file = path.display().to_string();
                        draft.input.clear();
                        draft.output = None;
                        self.hash = Some(Worker::spawn(ui.ctx(), move |cancel| {
                            use sha2::{Digest, Sha256};
                            anyhow::ensure!(path.is_file(), "Choose a regular file");
                            let mut file = std::fs::File::open(path)?;
                            let mut buf = vec![0u8; 65536];
                            let mut hash = Sha256::new();
                            loop {
                                anyhow::ensure!(!cancel.load(Ordering::Relaxed), "Cancelled");
                                let n = file.read(&mut buf)?;
                                if n == 0 {
                                    break;
                                }
                                hash.update(&buf[..n]);
                            }
                            Ok(format!("{:x}", hash.finalize()))
                        }));
                    }
                }
                Tool::Xml | Tool::XmlToJson | Tool::Wsdl | Tool::Log | Tool::Uuid => {}
            }
            if options != (draft.alternate, draft.uppercase) {
                draft.output = None;
            }
            if tool != Tool::Uuid && tool != Tool::Hash && ui.button(tr(ui, "Open text")).clicked()
            {
                open_text(draft, false);
            }
            if tool == Tool::Compare && ui.button(tr(ui, "Open second")).clicked() {
                open_text(draft, true);
            }
            let action = match tool {
                Tool::Sql | Tool::Json | Tool::Xml => "Format",
                Tool::Uuid => "Generate",
                Tool::Compare => "Compare",
                Tool::Regex => "Find matches",
                Tool::Hash => "Hash text",
                Tool::Base64 if draft.alternate => "Decode",
                Tool::Base64 => "Encode",
                _ => "Convert",
            };
            run = theme::primary(ui, tr(ui, action)).clicked();
            if ui.button(tr(ui, "Clear")).clicked() {
                *draft = Draft::default();
                if tool == Tool::Hash {
                    self.file.clear();
                    self.hash = None;
                }
            }
        });
        if tool == Tool::Hash && !self.file.is_empty() {
            ui.add(egui::Label::new(&self.file).truncate());
        }
        if tool == Tool::Regex {
            ui.horizontal(|ui| {
                let label = ui.label(tr(ui, "Pattern"));
                if ui
                    .text_edit_singleline(&mut draft.second)
                    .labelled_by(label.id)
                    .changed()
                {
                    draft.output = None;
                }
            });
        }
        if tool == Tool::Timestamp {
            ui.weak(tr(ui, "Unix time or RFC 3339. Leave blank for now."));
        }
        if tool == Tool::Sql {
            ui.weak(tr(
                ui,
                "Preview only. Review dialect-specific syntax before use.",
            ));
        }
        let wide = ui.available_width() >= 680.;
        let height = if wide {
            (ui.available_height() - 64.).max(100.)
        } else {
            ((ui.available_height() - 116.) / 2.).max(90.)
        };
        let mut render = |ui: &mut Ui, output: bool| {
            if !output && tool != Tool::Uuid {
                let compare = tool == Tool::Compare;
                let h = if compare {
                    (height - 48.) / 2.
                } else if tool == Tool::Timestamp {
                    45.
                } else {
                    height
                };
                let input_changed = editor(
                    ui,
                    if compare { "Current" } else { "Input" },
                    &mut draft.input,
                    h,
                );
                let second_changed = compare && editor(ui, "New", &mut draft.second, h);
                if input_changed || second_changed {
                    draft.output = None;
                    if tool == Tool::Hash {
                        self.file.clear();
                        self.hash = None;
                    }
                }
            }
            if output {
                if run {
                    if tool == Tool::Hash {
                        self.file.clear();
                        self.hash = None;
                    }
                    draft.output = Some(draft.run(tool).map_err(|e| e.to_string()));
                }
                let label = ui
                    .horizontal(|ui| {
                        let label = ui.strong(tr(ui, "Output"));
                        if let Some(Ok(text)) = &draft.output
                            && ui.button(tr(ui, "Copy")).clicked()
                        {
                            ui.ctx().copy_text(text.clone());
                        }
                        label
                    })
                    .inner;
                match &draft.output {
                    Some(Err(message)) => {
                        ui.colored_label(ui.visuals().error_fg_color, message);
                    }
                    result => {
                        let mut value = result
                            .as_ref()
                            .and_then(|r| r.as_deref().ok())
                            .unwrap_or_default();
                        ScrollArea::vertical()
                            .id_salt("tool_output")
                            .max_height(height)
                            .show(ui, |ui| {
                                ui.add_sized(
                                    [ui.available_width(), height],
                                    TextEdit::multiline(&mut value)
                                        .font(egui::TextStyle::Monospace),
                                )
                                .labelled_by(label.id);
                            });
                    }
                }
            }
        };
        if wide && tool != Tool::Uuid {
            ui.columns(2, |columns| {
                render(&mut columns[0], false);
                render(&mut columns[1], true);
            });
        } else {
            ScrollArea::vertical().id_salt("tool_panes").show(ui, |ui| {
                render(ui, false);
                render(ui, true);
            });
        }
    }
}

fn editor(ui: &mut Ui, label: &str, text: &mut String, height: f32) -> bool {
    let heading = ui.horizontal(|ui| ui.strong(tr(ui, label))).inner;
    ScrollArea::vertical()
        .id_salt(label)
        .max_height(height)
        .show(ui, |ui| {
            ui.add_sized(
                [ui.available_width(), height],
                TextEdit::multiline(text).code_editor().lock_focus(false),
            )
            .labelled_by(heading.id)
            .changed()
        })
        .inner
}
fn open_text(draft: &mut Draft, second: bool) {
    let Some(path) = rfd::FileDialog::new().pick_file() else {
        return;
    };
    let read = || -> anyhow::Result<String> {
        anyhow::ensure!(path.is_file(), "Choose a regular file");
        let mut s = String::new();
        std::fs::File::open(path)?
            .take(MAX_TEXT as u64 + 1)
            .read_to_string(&mut s)?;
        anyhow::ensure!(s.len() <= MAX_TEXT, "Choose a UTF-8 file of up to 128 KiB.");
        Ok(s)
    };
    match read() {
        Ok(s) => {
            if second {
                draft.second = s;
            } else {
                draft.input = s;
            }
            draft.output = None;
        }
        Err(e) => draft.output = Some(Err(e.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn toolbox_renders_all_tools_and_retains_independent_drafts() {
        let ctx = Context::default();
        theme::configure(&ctx);
        crate::ui::khmer::install(&ctx);
        let mut toolbox = Toolbox::default();
        toolbox.drafts.entry(Tool::Sql).or_default().input = "select 1".into();
        for width in [640., 1160.] {
            for tool in Tool::ALL {
                toolbox.tool = tool;
                let _ = ctx.run(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(width, 480.),
                        )),
                        ..Default::default()
                    },
                    |ctx| assert!(!toolbox.show(ctx)),
                );
            }
        }
        assert_eq!(toolbox.drafts[&Tool::Sql].input, "select 1");
        assert!(toolbox.drafts[&Tool::Json].input.is_empty());
    }
}
