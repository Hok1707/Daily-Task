use super::sidebar::Destination;
use super::*;
#[cfg(windows)]
use crate::domain::document::TicketDraft;
use crate::domain::model::Priority;
#[cfg(windows)]
use std::time::{Duration, Instant};

#[derive(Default)]
pub(super) struct Workspace {
    pub(super) bin: Option<bool>,
    query: String,
    summaries: Vec<String>,
    focus: bool,
    page: usize,
    #[cfg(windows)]
    last_check: Option<Instant>,
    error: String,
}

impl Workspace {
    pub(super) fn open(&mut self, bin: bool) {
        self.bin = Some(bin);
        self.query.clear();
        self.focus = true;
        self.page = 0;
        self.error.clear();
        if !bin {
            self.summaries.clear();
            match history_dir().and_then(|dir| crate::storage::history::read_history(&dir)) {
                Ok(items) => self.summaries = items,
                Err(e) => self.error = e.to_string(),
            }
        }
    }
}

pub(super) fn classification(ui: &mut Ui, t: &mut Ticket) {
    ui.horizontal_wrapped(|ui| {
        ComboBox::from_label(tr(ui, "Priority"))
            .selected_text(tr(ui, t.priority.label()))
            .show_ui(ui, |ui| {
                for priority in [
                    Priority::Low,
                    Priority::Normal,
                    Priority::High,
                    Priority::Urgent,
                ] {
                    ui.selectable_value(&mut t.priority, priority, tr(ui, priority.label()));
                }
            });
        let status = t.status();
        ComboBox::from_label(tr(ui, "Status"))
            .selected_text(tr(ui, status))
            .show_ui(ui, |ui| {
                for option in [
                    "Not started",
                    "In Progress",
                    "Blocked",
                    "Waiting",
                    "Completed",
                ] {
                    if ui
                        .selectable_label(status == option, tr(ui, option))
                        .clicked()
                    {
                        t.set_status(option);
                        ui.close();
                    }
                }
            });
    });
}

impl Tracker {
    #[cfg(windows)]
    pub(super) fn recover_draft(&mut self) {
        if let Some(draft) = self.document.as_ref().and_then(|doc| doc.draft.clone()) {
            self.start_editor(draft.ticket, draft.quick, true);
            let editor = self.editor.as_mut().unwrap();
            // A recovered start date may already be an edit.
            editor.initial_start = None;
            editor.log_draft = draft.note;
            editor.work = draft.work;
            self.notice = Some((false, "Draft recovered.".into()));
        }
    }

    #[cfg(windows)]
    pub(super) fn autosave(&mut self, ctx: &Context, editor: &mut Editor) {
        const INTERVAL: Duration = Duration::from_secs(2);
        ctx.request_repaint_after(INTERVAL);
        let closing = ctx.input(|i| i.viewport().close_requested());
        if !closing
            && self
                .workspace
                .last_check
                .is_some_and(|last| last.elapsed() < INTERVAL)
        {
            return;
        }
        self.workspace.last_check = Some(Instant::now());
        let doc = self.document.as_ref().unwrap();
        let pristine = editor.work == Default::default()
            && editor.log_draft.is_empty()
            && doc.matches_original(&editor.ticket, editor.initial_start);
        let draft = (!pristine).then(|| TicketDraft {
            ticket: editor.ticket.clone(),
            note: editor.log_draft.clone(),
            work: editor.work,
            quick: editor.quick,
        });
        if doc.draft.as_deref() == draft.as_ref() {
            return;
        }
        let mut updated = doc.clone();
        updated.draft = draft.map(Box::new);
        if let Err(err) = self.save(updated) {
            editor.error = err.to_string();
            if closing {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            }
        }
    }

    pub(super) fn workspace_dialog(&mut self, ctx: &Context) {
        let Some(bin) = self.workspace.bin else {
            return;
        };
        let Some(doc) = &self.document else { return };
        let mut selected = None;
        let mut destination = None;
        let mut utility = None;
        let mut close = false;
        let modal = egui::Modal::new(egui::Id::new("ticket_workspace")).show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width() - 80.).min(680.));
            let heading = ui.heading(tr(ui, if bin { "Recycle bin" } else { "Global search" }));
            let field = ui.add(
                egui::TextEdit::singleline(&mut self.workspace.query)
                    .hint_text(tr(
                        ui,
                        if bin {
                            "Search tickets"
                        } else {
                            "Tickets, notes, deployments, tools and comparisons"
                        },
                    ))
                    .desired_width(ui.available_width()),
            );
            field.clone().labelled_by(heading.id);
            if self.workspace.focus {
                field.request_focus();
                self.workspace.focus = false;
            }
            if field.changed() {
                self.workspace.page = 0;
            }
            let query = self.workspace.query.trim().to_lowercase();
            let source = if bin { &doc.recycled } else { &doc.tickets };
            let results: Vec<_> = source
                .iter()
                .filter(|t| {
                    query.split_whitespace().all(|term| {
                        t.matches_search(term)
                            || [t.status(), t.priority.label(), t.details.label()]
                                .into_iter()
                                .any(|s| tr(ui, s).to_lowercase().contains(term))
                    })
                })
                .collect();
            let pages = results.len().div_ceil(PAGE_SIZE).max(1);
            self.workspace.page = self.workspace.page.min(pages - 1);
            if pages > 1 {
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(
                            self.workspace.page > 0,
                            egui::Button::new(tr(ui, "Previous")),
                        )
                        .clicked()
                    {
                        self.workspace.page -= 1;
                    }
                    ui.label(format!("{} / {}", self.workspace.page + 1, pages));
                    if ui
                        .add_enabled(
                            self.workspace.page + 1 < pages,
                            egui::Button::new(tr(ui, "Next")),
                        )
                        .clicked()
                    {
                        self.workspace.page += 1;
                    }
                });
            }
            let tools: Vec<_> = Destination::ALL
                .iter()
                .copied()
                .filter(|d| {
                    !bin && (*d != Destination::Vault || self.vault.is_some())
                        && (d.label().to_lowercase().contains(&query)
                            || tr(ui, d.label()).to_lowercase().contains(&query))
                })
                .collect();
            let utilities: Vec<_> = toolbox::Tool::ALL
                .into_iter()
                .filter(|t| {
                    !bin && !query.is_empty()
                        && (t.label().to_lowercase().contains(&query)
                            || tr(ui, t.label()).to_lowercase().contains(&query))
                })
                .collect();
            let summaries: Vec<_> = self
                .workspace
                .summaries
                .iter()
                .filter(|s| {
                    !bin && (s.to_lowercase().contains(&query)
                        || tr(ui, "Saved comparisons").to_lowercase().contains(&query))
                })
                .collect();
            if results.is_empty()
                && tools.is_empty()
                && utilities.is_empty()
                && summaries.is_empty()
            {
                ui.label(tr(ui, "No results"));
            }
            if !bin
                && !query.is_empty()
                && field.lost_focus()
                && ui.input(|i| i.key_pressed(egui::Key::Enter))
            {
                if let Some(ticket) = results.get(self.workspace.page * PAGE_SIZE) {
                    selected = Some(ticket.key);
                } else {
                    destination = tools.first().copied();
                    if destination.is_none() {
                        utility = utilities.first().copied();
                    }
                }
            }
            egui::ScrollArea::vertical()
                .max_height((ctx.content_rect().height() - 270.).max(90.))
                .show(ui, |ui| {
                    if !tools.is_empty() || !utilities.is_empty() {
                        ui.horizontal_wrapped(|ui| {
                            for &tool in &utilities {
                                if ui.button(tr(ui, tool.label())).clicked() {
                                    utility = Some(tool);
                                }
                            }
                            for &dest in &tools {
                                if ui.button(tr(ui, dest.label())).clicked() {
                                    destination = Some(dest);
                                }
                            }
                        });
                    }
                    if !summaries.is_empty() {
                        egui::CollapsingHeader::new(format!(
                            "{} ({})",
                            tr(ui, "Saved comparisons"),
                            summaries.len()
                        ))
                        .default_open(!query.is_empty())
                        .id_salt(("summaries", query.is_empty()))
                        .show(ui, |ui| {
                            for summary in &summaries {
                                ui.label(summary.as_str());
                            }
                        });
                    }
                    if !results.is_empty() {
                        ui.strong(format!("{} · {}", tr(ui, "Tickets"), results.len()));
                    }
                    for t in results
                        .into_iter()
                        .skip(self.workspace.page * PAGE_SIZE)
                        .take(PAGE_SIZE)
                    {
                        ui.push_id(t.key, |ui| {
                            ui.horizontal(|ui| {
                                if bin && ui.button(tr(ui, "Restore ticket")).clicked() {
                                    selected = Some(t.key);
                                }
                                if bin {
                                    ui.strong(&t.id);
                                } else if ui
                                    .button(RichText::new(&t.id).color(theme::palette(ui).link))
                                    .clicked()
                                {
                                    selected = Some(t.key);
                                }
                                ui.label(tr(ui, t.priority.label()));
                                ui.label(tr(ui, t.status()));
                                ui.add(egui::Label::new(&t.description).truncate());
                            });
                        });
                    }
                });
            if !self.workspace.error.is_empty() {
                ui.colored_label(ui.visuals().error_fg_color, tr(ui, &self.workspace.error));
            }
            close = ui.button(tr(ui, "Close")).clicked();
        });
        if let Some(key) = selected {
            if bin {
                let mut updated = doc.clone();
                match updated
                    .move_ticket(key, true)
                    .and_then(|()| self.save(updated))
                {
                    Ok(()) => self.workspace.error.clear(),
                    Err(err) => self.workspace.error = err.to_string(),
                }
            } else if let Some(t) = doc.tickets.iter().find(|t| t.key == key) {
                self.start_editor(t.clone(), false, false);
                close = true;
            }
        }
        if let Some(tool) = utility {
            self.toolbox = Some(toolbox::Toolbox::new(tool));
            close = true;
        }
        if let Some(dest) = destination {
            self.navigate(dest, Local::now().date_naive());
            close = true;
        }
        if close || modal.should_close() {
            self.workspace.bin = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enter_opens_cross_field_result_from_search() {
        let mut tracker = Tracker::empty(Preferences::default());
        let mut doc = Document::default();
        let today = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
        let mut t = Ticket::new(2, today);
        t.id = "CHG-1".into();
        t.plan.version = "Release-42".into();
        t.append_log("ទូទាត់", Default::default());
        doc.tickets = vec![Ticket::new(1, today), t];
        tracker.document = Some(doc);
        tracker.workspace.bin = Some(false);
        tracker.workspace.focus = true;
        let ctx = Context::default();
        crate::ui::khmer::install(&ctx);
        for events in [
            vec![],
            vec![egui::Event::Text("RELEASE-42 ទូទាត់".into())],
            vec![egui::Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
        ] {
            let _ = ctx.run(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| tracker.workspace_dialog(ctx),
            );
        }
        assert_eq!(tracker.editor.unwrap().ticket.key, 2);
        assert!(tracker.workspace.bin.is_none());
    }
}
