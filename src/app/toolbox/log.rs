use super::Worker;
use crate::tools::log::{Filter, Index, LEVELS, PAGE};
use crate::ui::i18n::tr;
use eframe::egui::{self, RichText, Ui};
use std::path::PathBuf;
#[derive(Default)]
pub(super) struct Viewer {
    path: Option<PathBuf>,
    filter: Filter,
    job: Option<Worker<Index>>,
    index: Option<Index>,
    page: usize,
    rows: Vec<(u64, String)>,
    error: String,
}

impl Viewer {
    fn start(&mut self, ui: &Ui) {
        let Some(path) = self.path.clone() else {
            return;
        };
        let filter = self.filter.clone();
        self.error.clear();
        self.rows.clear();
        self.index = None;
        self.job = Some(Worker::spawn(ui.ctx(), move |cancel| {
            Index::scan(path, filter, cancel)
        }));
    }
    fn load(&mut self, page: usize) {
        if let Some(index) = &mut self.index {
            match index.page(page) {
                Ok(rows) => {
                    self.rows = rows;
                    self.page = page;
                    self.error.clear();
                }
                Err(e) => {
                    self.error = e.to_string();
                    self.rows.clear();
                }
            }
        }
    }
    pub fn show(&mut self, ui: &mut Ui) {
        let mut scan = false;
        ui.add_enabled_ui(self.job.is_none(), |ui| {
            ui.horizontal(|ui| {
                if ui.button(tr(ui, "Open log")).clicked()
                    && let Some(path) = rfd::FileDialog::new().pick_file()
                {
                    self.path = Some(path);
                    scan = true;
                }
                if let Some(path) = &self.path {
                    ui.add(egui::Label::new(path.display().to_string()).truncate())
                        .on_hover_text(path.display().to_string());
                } else {
                    ui.weak(tr(ui, "Open a UTF-8 log to search it locally."));
                }
            });
            let before = self.filter.clone();
            ui.horizontal_wrapped(|ui| {
                let label = ui.label(tr(ui, "Search"));
                let field = ui
                    .add(egui::TextEdit::singleline(&mut self.filter.query).desired_width(200.))
                    .labelled_by(label.id);
                scan |= field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                egui::ComboBox::from_id_salt("level")
                    .selected_text(tr(ui, LEVELS[self.filter.level]))
                    .show_ui(ui, |ui| {
                        for (i, name) in LEVELS.iter().enumerate() {
                            ui.selectable_value(&mut self.filter.level, i, tr(ui, name));
                        }
                    });
                ui.checkbox(&mut self.filter.sensitive, tr(ui, "Match case"));
                scan |= ui
                    .add_enabled(
                        self.path.is_some(),
                        egui::Button::new(tr(ui, "Search / Refresh")),
                    )
                    .clicked();
            });
            if before != self.filter {
                self.index = None;
                self.rows.clear();
                self.error.clear();
                scan |= before.query == self.filter.query;
            }
        });
        if scan {
            self.start(ui);
        }
        if let Some(job) = &self.job
            && let Some(result) = job.poll(ui)
        {
            self.job = None;
            match result {
                Ok(index) => {
                    self.index = Some(index);
                    self.load(0);
                }
                Err(e) => self.error = e,
            }
        }
        if !self.error.is_empty() {
            ui.colored_label(ui.visuals().error_fg_color, &self.error);
        }
        let Some(index) = &self.index else { return };
        let last = index.matches.len().saturating_sub(1) / PAGE;
        let mut page = self.page;
        ui.horizontal_wrapped(|ui| {
            ui.strong(format!(
                "{} / {} {}",
                index.matches.len(),
                index.lines,
                tr(ui, "lines")
            ));
            if ui
                .add_enabled(page > 0, egui::Button::new(tr(ui, "First")))
                .clicked()
            {
                page = 0;
            }
            if ui
                .add_enabled(page > 0, egui::Button::new(tr(ui, "Previous")))
                .clicked()
            {
                page = page.saturating_sub(1);
            }
            ui.label(format!("{} / {}", page + 1, last + 1));
            if ui
                .add_enabled(page < last, egui::Button::new(tr(ui, "Next")))
                .clicked()
            {
                page += 1;
            }
            if ui
                .add_enabled(page < last, egui::Button::new(tr(ui, "Last")))
                .clicked()
            {
                page = last;
            }
            if !self.rows.is_empty() && ui.button(tr(ui, "Copy page")).clicked() {
                ui.ctx().copy_text(
                    self.rows
                        .iter()
                        .map(|(_, s)| s.as_str())
                        .collect::<Vec<_>>()
                        .join("\n"),
                );
            }
        });
        if page != self.page {
            self.load(page);
        }
        ui.separator();
        ui.spacing_mut().interact_size.y = 22.;
        ui.spacing_mut().item_spacing.y = 3.;
        egui::ScrollArea::both().id_salt(("log", page)).show_rows(
            ui,
            22.,
            self.rows.len(),
            |ui, range| {
                for (n, line) in &self.rows[range] {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("{n:>7}")).monospace().weak());
                        let mut label = RichText::new(line).monospace();
                        if line.contains("ERROR") || line.contains("FATAL") {
                            label = label.color(ui.visuals().error_fg_color);
                        } else if line.contains("WARN") {
                            label = label.color(ui.visuals().warn_fg_color);
                        }
                        ui.add(egui::Label::new(label).extend().selectable(true));
                    });
                }
            },
        );
    }
}
