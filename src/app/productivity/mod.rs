use super::*;
use crate::domain::productivity::{AlertId, Frequency, Note, Reminder, Schedule, duration};
use chrono::{NaiveDateTime, Timelike};
use std::time::{Duration, Instant};
mod folders;
mod notes;
mod planning;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Page {
    Knowledge,
    Recurring,
    Reminders,
    Timer,
}
impl Page {
    pub(super) const ALL: [Self; 4] = [
        Self::Knowledge,
        Self::Recurring,
        Self::Reminders,
        Self::Timer,
    ];
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Knowledge => "Knowledge Base",
            Self::Recurring => "Recurring Tasks",
            Self::Reminders => "Reminders",
            Self::Timer => "Work Timer",
        }
    }
}
#[derive(Default)]
pub(super) struct State {
    pub(super) page: Option<Page>,
    pub(super) note: Note,
    editing: Option<usize>,
    pub(super) writing: bool,
    preview: bool,
    cache: CommonMarkCache,
    folder: String,
    folder_edit: Option<folders::FolderEdit>,
    query: String,
    favorites: bool,
    schedule: String,
    first: Option<NaiveDate>,
    frequency: Frequency,
    reminder: String,
    at: Option<NaiveDateTime>,
    ticket: Option<u64>,
    error: Option<String>,
    retry: Option<Instant>,
    confirm: Option<Action>,
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Action {
    OpenTicket(u64),
    SaveFolder,
    RemoveFolder,
    SaveNote,
    RemoveNote(usize),
    Favorite(usize),
    Schedule,
    Pause(usize),
    RemoveSchedule(usize),
    Remind,
    Respond(AlertId, bool),
    Start(u64),
    Toggle,
    Stop,
    Discard,
}
impl Tracker {
    pub(super) fn apply_productivity(&mut self, action: Action) {
        if let Action::OpenTicket(key) = action {
            if let Some(t) = self
                .document
                .as_ref()
                .and_then(|doc| doc.tickets.iter().find(|t| t.key == key))
                .cloned()
            {
                self.productivity.page = None;
                self.start_editor(t, false, false);
            }
            return;
        }
        let Some(mut doc) = self.document.clone() else {
            return;
        };
        let now = Local::now();
        let mut selected = None;
        let result = (|| -> Result<()> {
            let state = &self.productivity;
            let p = &mut doc.productivity;
            match action {
                Action::OpenTicket(_) => return Ok(()),
                Action::SaveFolder => {
                    let edit = state.folder_edit.as_ref().ok_or("Folder unavailable.")?;
                    selected = Some(p.save_folder(&edit.original, &edit.parent, &edit.name)?);
                }
                Action::RemoveFolder => {
                    p.remove_folder(&state.folder)?;
                }
                Action::SaveNote => {
                    if state.note.title.trim().is_empty() {
                        return Err("Enter a title.".into());
                    }
                    if let Some(i) = state.editing {
                        p.retain_category(i);
                        p.notes[i] = state.note.clone()
                    } else {
                        p.notes.push(state.note.clone())
                    }
                }
                Action::RemoveNote(i) => {
                    p.retain_category(i);
                    p.notes.remove(i);
                }
                Action::Favorite(i) => p.notes[i].favorite = !p.notes[i].favorite,
                Action::Schedule => {
                    p.schedules.push(Schedule {
                        title: state.schedule.trim().into(),
                        start: state.first.unwrap_or(now.date_naive()),
                        frequency: state.frequency,
                        paused: false,
                        last: None,
                        resumed: None,
                    });
                    doc.generate(now.date_naive())?;
                }
                Action::Pause(i) => {
                    let schedule = &mut p.schedules[i];
                    schedule.paused = !schedule.paused;
                    if !schedule.paused {
                        schedule.resumed = Some(now.date_naive());
                    }
                }
                Action::RemoveSchedule(i) => {
                    p.schedules.remove(i);
                }
                Action::Remind => p.reminders.push(Reminder {
                    title: state.reminder.trim().into(),
                    at: state.at.ok_or("Choose a date.")?,
                }),
                Action::Respond(id, snooze) => doc.respond(
                    id,
                    snooze.then(|| now.naive_local() + chrono::Duration::minutes(10)),
                ),
                Action::Start(key) => doc.start_timer(key, now.timestamp())?,
                Action::Toggle => p
                    .timer
                    .as_mut()
                    .ok_or("No active timer.")?
                    .toggle(now.timestamp()),
                Action::Stop => doc.stop_timer(now.timestamp())?,
                Action::Discard => p.timer = None,
            }
            self.save(doc)
        })();
        let state = &mut self.productivity;
        state.confirm = None;
        state.error = result.err().map(|e| e.to_string());
        if state.error.is_none() {
            match action {
                Action::SaveFolder => {
                    if let Some(path) = selected {
                        state.folder = path;
                    }
                    state.folder_edit = None;
                }
                Action::RemoveFolder => state.folder.clear(),
                Action::SaveNote => {
                    if !crate::domain::productivity::folders::in_folder(
                        &state.note.category,
                        &state.folder,
                    ) {
                        state.folder = state.note.category.clone();
                    }
                    state.reset_note();
                }
                Action::RemoveNote(_) => state.reset_note(),
                Action::Schedule => {
                    state.schedule.clear();
                    state.first = None;
                }
                Action::Remind => {
                    state.reminder.clear();
                    state.at = None;
                }
                _ => {}
            }
        }
    }
    pub(super) fn productivity_tick(&mut self, ctx: &Context, today: NaiveDate) {
        let Some(doc) = &self.document else { return };
        if self.editor.is_none()
            && self.file_action.is_none()
            && doc.needs_generation(today)
            && self
                .productivity
                .retry
                .is_none_or(|t| t.elapsed() >= Duration::from_secs(60))
        {
            let mut updated = doc.clone();
            let result = (|| -> Result<()> {
                if updated.generate(today)? {
                    self.save(updated)?
                }
                Ok(())
            })();
            self.productivity.retry = result.err().map(|e| {
                self.notice = Some((true, e.to_string()));
                Instant::now()
            });
        }
        let Some(doc) = &self.document else { return };
        let now = Local::now();
        let alerts = doc.alerts(now.naive_local());
        if !alerts.is_empty() && self.productivity.page != Some(Page::Reminders) {
            egui::TopBottomPanel::top("reminder_banner").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.strong(format!("{} · {}", tr(ui, "Reminders"), alerts.len()));
                    if self.editor.is_none()
                        && self.toolbox.is_none()
                        && self.inspector.is_none()
                        && !self.vault_open
                        && self.file_action.is_none()
                        && ui.button(tr(ui, "Review")).clicked()
                    {
                        self.productivity.page = Some(Page::Reminders);
                    }
                    if !self.vault_open {
                        ui.add(egui::Label::new(alerts[0].title).truncate());
                    }
                });
            });
        }
    }
    pub(super) fn productivity_strip(&mut self, ui: &mut Ui, today: NaiveDate) {
        let Some(doc) = &self.document else { return };
        let p = &doc.productivity;
        ui.horizontal_wrapped(|ui| {
            for (page, count) in [
                (Page::Knowledge, p.notes.len()),
                (Page::Recurring, p.schedules.len()),
                (
                    Page::Reminders,
                    doc.alerts(Local::now().naive_local()).len(),
                ),
            ] {
                if ui
                    .link(format!("{} · {count}", tr(ui, page.label())))
                    .clicked()
                {
                    self.productivity.page = Some(page)
                }
            }
            let value = if let Some(t) = &p.timer {
                if t.since.is_some() {
                    ui.ctx().request_repaint_after(Duration::from_secs(1));
                }
                duration(t.elapsed(Local::now().timestamp()))
            } else {
                format!("{} min", doc.logged_minutes(today))
            };
            if ui
                .link(format!("{} · {value}", tr(ui, "Work Timer")))
                .clicked()
            {
                self.productivity.page = Some(Page::Timer)
            }
        });
    }
    pub(super) fn productivity_screen(&mut self, ctx: &Context) {
        let Some(doc) = &self.document else { return };
        let state = &mut self.productivity;
        let Some(mut page) = state.page else { return };
        let mut action = None;
        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(&ctx.style()).inner_margin(16))
            .show(ctx, |ui| {
                theme::backdrop(ui);
                ui.horizontal_wrapped(|ui| {
                    if ui.button(tr(ui, "Back to Tickets")).clicked() {
                        state.page = None;
                        state.confirm = None;
                        ctx.request_repaint();
                    }
                    for choice in Page::ALL {
                        if ui
                            .selectable_value(&mut page, choice, tr(ui, choice.label()))
                            .changed()
                        {
                            state.page = Some(page);
                            state.confirm = None;
                            state.error = None;
                        }
                    }
                });
                ui.separator();
                ui.heading(tr(ui, page.label()));
                if let Some(error) = &state.error {
                    ui.colored_label(ui.visuals().error_fg_color, tr(ui, error));
                }
                if let Some(confirm) = state.confirm {
                    ui.horizontal_wrapped(|ui| {
                        ui.strong(tr(ui, "Remove this item?"));
                        if confirm == Action::RemoveFolder {
                            ui.label(&state.folder);
                        }
                        if ui.button(tr(ui, "Confirm")).clicked() {
                            action = Some(confirm)
                        }
                        if ui.button(tr(ui, "Cancel")).clicked() {
                            state.confirm = None
                        }
                    });
                } else {
                    egui::ScrollArea::vertical()
                        .id_salt(page.label())
                        .show(ui, |ui| {
                            action = match page {
                                Page::Knowledge => state.knowledge(ui, doc),
                                Page::Recurring => state.recurring(ui, doc),
                                Page::Reminders => state.reminders(ui, doc),
                                Page::Timer => state.timer(ui, doc),
                            };
                        });
                }
            });
        if let Some(action) = action {
            self.apply_productivity(action);
            ctx.request_repaint();
        }
    }
}

fn ticket_picker(ui: &mut Ui, doc: &Document, selected: &mut Option<u64>) {
    let label = ui.label(tr(ui, "Ticket"));
    let name = doc
        .tickets
        .iter()
        .find(|t| Some(t.key) == *selected)
        .map_or(tr(ui, "Select ticket"), |t| t.id.as_str());
    ComboBox::from_id_salt("ticket")
        .width(200.)
        .selected_text(name)
        .show_ui(ui, |ui| {
            ui.selectable_value(selected, None, tr(ui, "Select ticket"));
            for t in &doc.tickets {
                ui.selectable_value(selected, Some(t.key), &t.id);
            }
        })
        .response
        .labelled_by(label.id);
}
fn remove(ui: &mut Ui, confirm: &mut Option<Action>, action: Action) {
    if ui.button(tr(ui, "Remove")).clicked() {
        *confirm = Some(action);
        ui.ctx().request_repaint();
    }
}
