use crate::{
    tools::archive::{self, Progress, Report, Row},
    ui::i18n::tr,
    ui::theme,
};
use eframe::egui::{self, Context, RichText, ScrollArea, Ui};
use rfd::FileDialog;
use std::{
    path::PathBuf,
    sync::{Arc, atomic::Ordering::Relaxed, mpsc},
};

struct Job {
    progress: Arc<Progress>,
    receiver: mpsc::Receiver<Result<Report, String>>,
}
impl Drop for Job {
    fn drop(&mut self) {
        self.progress.cancelled.store(true, Relaxed);
    }
}
pub(super) struct Inspector {
    paths: [Option<PathBuf>; 2],
    nested: bool,
    job: Option<Job>,
    report: Option<Report>,
    filter: String,
    different: bool,
    notice: String,
    detail: Option<Detail>,
}
impl Default for Inspector {
    fn default() -> Self {
        Self {
            paths: Default::default(),
            nested: true,
            job: None,
            report: None,
            filter: String::new(),
            different: false,
            notice: String::new(),
            detail: None,
        }
    }
}
impl Inspector {
    fn start(&mut self, ctx: &Context) {
        let [Some(left), right] = self.paths.clone() else {
            return;
        };
        let nested = self.nested;
        self.report = None;
        self.notice.clear();
        let (tx, receiver) = mpsc::sync_channel(1);
        let progress = Arc::new(Progress::default());
        let worker = progress.clone();
        let ctx = ctx.clone();
        match std::thread::Builder::new()
            .name("archive-scan".into())
            .spawn(move || {
                let result = archive::scan(&left, right.as_deref(), nested, &worker)
                    .map_err(|e| format!("{e:#}"));
                let _ = tx.send(result);
                ctx.request_repaint();
            }) {
            Ok(_) => self.job = Some(Job { progress, receiver }),
            Err(e) => self.notice = e.to_string(),
        }
    }
    pub(super) fn show(&mut self, ctx: &Context) -> bool {
        self.show_with_back(ctx, "Back to Tickets")
    }
    pub(super) fn show_with_back(&mut self, ctx: &Context, back_label: &str) -> bool {
        egui::CentralPanel::default()
            .show(ctx, |ui| {
                theme::backdrop(ui);
                if let (Some(detail), Some(report)) = (&mut self.detail, &self.report) {
                    if detail.show(ui, report) {
                        self.detail = None;
                    }
                    return false;
                }
                let mut back = false;
                ui.horizontal_wrapped(|ui| {
                    back = ui.button(tr(ui, back_label)).clicked();
                    ui.heading(tr(ui, "WAR Inspector"));
                });
                ui.separator();
                ui.add_enabled_ui(self.job.is_none(), |ui| {
                    for (index, label) in ["Current", "New (optional)"].iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.add_sized([110., 22.], egui::Label::new(tr(ui, label)));
                            let path = &mut self.paths[index];
                            let mut selected = None;
                            if ui.button(tr(ui, "Archive")).clicked() {
                                selected = FileDialog::new()
                                    .add_filter(
                                        "WAR / JAR / EAR / ZIP",
                                        &["war", "jar", "ear", "zip"],
                                    )
                                    .add_filter("All", &["*"])
                                    .pick_file();
                            }
                            if ui.button(tr(ui, "Folder")).clicked() {
                                selected = FileDialog::new().pick_folder();
                            }
                            if selected.is_some()
                                || (path.is_some() && ui.button(tr(ui, "Clear")).clicked())
                            {
                                *path = selected;
                                self.report = None;
                                self.notice.clear();
                            }
                            if let Some(p) = path {
                                ui.add(egui::Label::new(p.display().to_string()).truncate())
                                    .on_hover_text(p.display().to_string());
                            }
                        });
                    }
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .checkbox(&mut self.nested, tr(ui, "Include nested archives"))
                            .changed()
                        {
                            self.report = None;
                        }
                        let label = if self.paths[1].is_some() {
                            "Compare"
                        } else {
                            "Inspect"
                        };
                        if ui
                            .add_enabled(self.paths[0].is_some(), egui::Button::new(tr(ui, label)))
                            .clicked()
                        {
                            self.start(ctx);
                        }
                        if let Some(report) = &self.report
                            && report.compare
                            && ui
                                .button(tr(ui, "Save summary"))
                                .on_hover_text(tr(ui, "Save names, time and counts locally"))
                                .clicked()
                        {
                            self.notice = match super::history_dir()
                                .and_then(|dir| report.save_summary(&dir, &self.paths))
                            {
                                Ok(()) => tr(ui, "Summary saved").into(),
                                Err(e) => e.to_string(),
                            };
                        }
                        if let Some(report) = &self.report
                            && ui.button(tr(ui, "Export CSV")).clicked()
                            && let Some(path) = FileDialog::new()
                                .add_filter("CSV", &["csv"])
                                .set_file_name("archive-report.csv")
                                .save_file()
                        {
                            let result = save_report(report, &path);
                            self.notice = match result {
                                Ok(()) => format!("Saved {}", path.display()),
                                Err(e) => format!("Choose a new report filename. {e}"),
                            };
                        }
                    });
                });
                if let Some(job) = &self.job {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(format!("{} entries read", job.progress.count.load(Relaxed)));
                        if ui.button(tr(ui, "Cancel")).clicked() {
                            job.progress.cancelled.store(true, Relaxed);
                        }
                    });
                    ctx.request_repaint_after(std::time::Duration::from_millis(150));
                    match job.receiver.try_recv() {
                        Ok(result) => {
                            self.job = None;
                            match result {
                                Ok(report) => self.report = Some(report),
                                Err(message) => self.notice = message,
                            }
                        }
                        Err(mpsc::TryRecvError::Empty) => {}
                        Err(mpsc::TryRecvError::Disconnected) => {
                            self.job = None;
                            self.notice = "Scan interrupted".into();
                        }
                    }
                }
                if !self.notice.is_empty() {
                    ui.label(&self.notice);
                }
                if let Some(report) = &self.report {
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.filter)
                                .hint_text("Filter path or .xsd")
                                .desired_width(210.),
                        );
                        if report.compare {
                            ui.checkbox(&mut self.different, tr(ui, "Differences only"));
                        }
                        ui.menu_button("SHA-256", |ui| {
                            for (label, hash) in ["Current", "New"].iter().zip(&report.hashes) {
                                if !hash.is_empty() {
                                    ui.label(*label);
                                    ui.monospace(hash);
                                }
                            }
                            if report.hashes.iter().all(String::is_empty) {
                                ui.label("Select a file to see its checksum.");
                            }
                        });
                    });
                    let query = self.filter.to_lowercase();
                    let mut counts = std::collections::BTreeMap::new();
                    let rows: Vec<_> = report
                        .rows
                        .iter()
                        .filter_map(|(key, row)| {
                            let status = row.status(report.compare);
                            *counts.entry(status).or_insert(0) += 1;
                            if self.different && status == "Identical"
                                || !query.is_empty() && !key.to_lowercase().contains(&query)
                            {
                                None
                            } else {
                                Some((key, row, status))
                            }
                        })
                        .collect();
                    ui.horizontal_wrapped(|ui| {
                        ui.strong(format!("{} / {}", rows.len(), report.rows.len()));
                        for (name, count) in counts {
                            ui.label(format!("{}  {count}", tr(ui, name)));
                        }
                    });
                    ui.separator();
                    ui.monospace("Status         Current         New   Path   ·   bytes");
                    if rows.is_empty() {
                        ui.label(if report.rows.is_empty() {
                            "No files found."
                        } else {
                            "No matching entries. Clear filters to see all files."
                        });
                    }
                    ScrollArea::vertical().id_salt("entries").show_rows(
                        ui,
                        24.,
                        rows.len(),
                        |ui, range| {
                            for i in range {
                                let (key, row, status) = rows[i];
                                let [a, b] = row.sides.each_ref().map(|s| {
                                    s.as_ref().map_or("—".into(), |e| e.size.to_string())
                                });
                                ui.horizontal(|ui| {
                                    let color = match status {
                                        "Modified" => ui.visuals().warn_fg_color,
                                        "Added" => ui.visuals().hyperlink_color,
                                        "Removed" => ui.visuals().error_fg_color,
                                        _ => ui.visuals().text_color(),
                                    };
                                    ui.label(
                                        RichText::new(format!("{status:<10}{a:>12}{b:>12}"))
                                            .monospace()
                                            .color(color),
                                    );
                                    if ui
                                        .add(
                                            egui::Button::selectable(false, key.as_str())
                                                .truncate(),
                                        )
                                        .on_hover_text(key)
                                        .clicked()
                                    {
                                        self.detail = Some(Detail::new(key, row));
                                    }
                                });
                            }
                        },
                    );
                } else if self.job.is_none() {
                    ui.add_space(20.);
                    ui.label(tr(
                        ui,
                        "Select one archive to inspect or two sources to compare.",
                    ));
                    ui.weak(
                        "WAR · JAR · EAR · ZIP   /   Read only   /   512 MiB expanded per source",
                    );
                }
                back
            })
            .inner
    }
}

struct Detail {
    key: String,
    texts: [Vec<String>; 2],
    lines: archive::Lines,
    structure: Option<Result<Vec<String>, &'static str>>,
    structured: bool,
    changed: bool,
}
impl Detail {
    fn new(key: &str, row: &Row) -> Self {
        let [a, b] = row
            .sides
            .each_ref()
            .map(|s| s.as_ref().and_then(|e| e.text()));
        let ext = key
            .rsplit('.')
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        let structure = if matches!(ext.as_str(), "xml" | "xsd" | "wsdl") {
            a.or(b)
                .map(|source| archive::changes(source, a.and(b), ext == "xsd"))
        } else {
            None
        };
        let [left, right] = [a, b].map(|t| {
            t.unwrap_or_default()
                .split_inclusive('\n')
                .take(20001)
                .collect::<Vec<_>>()
        });
        let lines = archive::align(&left, &right);
        Self {
            key: key.into(),
            texts: [left, right].map(|v| v.into_iter().map(str::to_owned).collect()),
            lines,
            structure,
            structured: false,
            changed: false,
        }
    }
    fn show(&mut self, ui: &mut Ui, report: &Report) -> bool {
        let Some(row) = report.rows.get(&self.key) else {
            return true;
        };
        let mut close = false;
        ui.horizontal_wrapped(|ui| {
            close = ui.button(tr(ui, "Back to results")).clicked();
            ui.strong(row.status(report.compare));
            if self.structure.is_some() {
                ui.selectable_value(&mut self.structured, false, tr(ui, "Text"));
                ui.selectable_value(&mut self.structured, true, tr(ui, "Structure"));
            }
            if !self.structured && report.compare {
                ui.checkbox(&mut self.changed, tr(ui, "Differences only"));
            }
        });
        ui.add(egui::Label::new(&self.key).truncate())
            .on_hover_text(&self.key);
        for (name, entry) in ["Current", "New"].iter().zip(&row.sides) {
            if let Some(e) = entry {
                ui.horizontal(|ui| {
                    ui.label(format!("{name} · {} bytes", e.size));
                    if let Some(text) = e.text() {
                        if ui.small_button(tr(ui, "Copy text")).clicked() {
                            ui.ctx().copy_text(text.to_owned());
                        }
                    } else {
                        ui.weak("Binary or over 1 MiB");
                    }
                    ui.add(egui::Label::new(RichText::new(&e.hash).monospace()).truncate())
                        .on_hover_text(&e.hash);
                });
            }
        }
        ui.separator();
        if self.structured
            && let Some(info) = &self.structure
        {
            ui.weak("Local declarations only. Review hints do not establish compatibility.");
            match info {
                Err(e) => {
                    ui.label(*e);
                }
                Ok(items) if items.is_empty() => {
                    ui.label("No structural changes detected. Check text for ordering or formatting changes.");
                }
                Ok(items) => {
                    ScrollArea::both().id_salt("schema").show_rows(
                        ui,
                        22.,
                        items.len(),
                        |ui, range| {
                            for i in range {
                                ui.monospace(&items[i]);
                            }
                        },
                    );
                }
            }
            return close;
        }
        let [a, b] = &self.texts;
        if a.len().saturating_mul(b.len()) > 2_000_000 {
            ui.weak("Large comparison · lines matched by number");
        }
        if a.len() > 20000 || b.len() > 20000 {
            ui.label("Preview limited to 20,001 lines.");
        }
        let rows: Vec<_> = self
            .lines
            .iter()
            .filter(|(i, j)| !self.changed || i.map(|x| &a[x]) != j.map(|x| &b[x]))
            .collect();
        let width = if report.compare {
            ui.available_width() / 2. - 8.
        } else {
            ui.available_width() - 8.
        };
        ui.horizontal(|ui| {
            ui.add_sized([width, 20.], egui::Label::new("Current"));
            if report.compare {
                ui.label("New");
            }
        });
        ScrollArea::vertical()
            .id_salt(("text", &self.key))
            .show_rows(ui, 21., rows.len(), |ui, range| {
                for k in range {
                    let &(i, j) = rows[k];
                    let changed = report.compare && i.map(|x| &a[x]) != j.map(|x| &b[x]);
                    ui.horizontal(|ui| {
                        for (index, (line, text)) in [(i, a), (j, b)].into_iter().enumerate() {
                            if index == 1 && !report.compare {
                                break;
                            }
                            if let Some(n) = line {
                                let value = text[n].trim_end_matches(['\r', '\n']);
                                let mut label =
                                    RichText::new(format!("{:>5}  {value}", n + 1)).monospace();
                                if changed {
                                    label = label.background_color(
                                        if index == 0 {
                                            ui.visuals().error_fg_color
                                        } else {
                                            ui.visuals().hyperlink_color
                                        }
                                        .gamma_multiply(0.25),
                                    );
                                }
                                ui.add_sized(
                                    [width, 20.],
                                    egui::Label::new(label).truncate().halign(egui::Align::Min),
                                )
                                .on_hover_text(value);
                            } else {
                                ui.allocate_space(egui::vec2(width, 20.));
                            }
                        }
                    });
                }
            });
        close
    }
}

fn save_report(report: &Report, path: &std::path::Path) -> anyhow::Result<()> {
    anyhow::ensure!(
        path.extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("csv")),
        "Use a .csv extension"
    );
    let mut tmp = tempfile::NamedTempFile::new_in(
        path.parent().unwrap_or_else(|| std::path::Path::new(".")),
    )?;
    report.csv(&mut tmp)?;
    tmp.persist_noclobber(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inspect_and_compare_schema_at_minimum_width() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let old = dir.path().join("old");
        let new = dir.path().join("new");
        for (folder, value) in [(&old, 0), (&new, 1)] {
            std::fs::create_dir(folder)?;
            std::fs::write(
                folder.join("order.xsd"),
                format!(r#"<schema><element name="order" minOccurs="{value}"/></schema>"#),
            )?;
        }
        let ctx = Context::default();
        crate::ui::khmer::install(&ctx);
        let mut tool = Inspector {
            paths: [Some(old.clone()), Some(new.clone())],
            ..Default::default()
        };
        let render = |tool: &mut Inspector| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(640., 480.),
                )),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                assert!(!tool.show(ctx));
            });
        };
        render(&mut tool);
        tool.start(&ctx);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while tool.job.is_some() && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(5));
            render(&mut tool);
        }
        let report = tool.report.as_ref().expect("completed comparison");
        let csv = dir.path().join("report.csv");
        save_report(report, &csv)?;
        assert!(save_report(report, &csv).is_err());
        assert!(std::fs::read_to_string(csv)?.contains("Modified"));
        let detail = Detail::new("order.xsd", &report.rows["order.xsd"]);
        assert_eq!(
            detail.structure.as_ref().unwrap().as_ref().unwrap().len(),
            1
        );
        tool.detail = Some(detail);
        render(&mut tool);
        tool.detail.as_mut().unwrap().structured = true;
        render(&mut tool);
        Ok(())
    }
}
