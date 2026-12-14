use super::*;

impl State {
    pub(super) fn recurring(&mut self, ui: &mut Ui, doc: &Document) -> Option<Action> {
        let mut action = None;
        ui.label(tr(ui, "Each occurrence creates a ticket due that day."));
        text_field(ui, "Task", &mut self.schedule);
        ui.horizontal_wrapped(|ui| {
            let label = ui.label(tr(ui, "First date"));
            ui.add(DatePickerButton::new(
                self.first.get_or_insert_with(|| Local::now().date_naive()),
            ))
            .labelled_by(label.id);
            for f in [Frequency::Daily, Frequency::Weekly, Frequency::Monthly] {
                ui.selectable_value(&mut self.frequency, f, tr(ui, f.label()));
            }
            if ui
                .add_enabled(
                    !self.schedule.trim().is_empty(),
                    egui::Button::new(tr(ui, "Add schedule")),
                )
                .clicked()
            {
                action = Some(Action::Schedule);
            }
        });
        ui.separator();
        for (i, s) in doc.productivity.schedules.iter().enumerate() {
            ui.push_id(i, |ui| {
                ui.strong(&s.title);
                ui.horizontal_wrapped(|ui| {
                    ui.label(tr(ui, s.frequency.label()));
                    ui.label(format!("{} {}", tr(ui, "First date"), s.start));
                    if let Some(last) = s.last {
                        ui.weak(format!("{} {last}", tr(ui, "Last created")));
                    }
                    if ui
                        .button(tr(ui, if s.paused { "Resume" } else { "Pause" }))
                        .clicked()
                    {
                        action = Some(Action::Pause(i));
                    }
                    remove(ui, &mut self.confirm, Action::RemoveSchedule(i));
                });
                ui.separator();
            });
        }
        action
    }

    pub(super) fn reminders(&mut self, ui: &mut Ui, doc: &Document) -> Option<Action> {
        let mut action = None;
        let now = Local::now().naive_local();
        ui.label(tr(
            ui,
            "Local time. Missed reminders appear when you reopen the app.",
        ));
        text_field(ui, "Reminder", &mut self.reminder);
        let at = self
            .at
            .get_or_insert_with(|| now + chrono::Duration::minutes(10));
        let (mut date, mut hour, mut minute) = (at.date(), at.hour(), at.minute());
        ui.horizontal_wrapped(|ui| {
            ui.add(DatePickerButton::new(&mut date));
            let h = ui.label(tr(ui, "Hour"));
            ui.add(egui::DragValue::new(&mut hour).range(0..=23))
                .labelled_by(h.id);
            let m = ui.label(tr(ui, "Minute"));
            ui.add(egui::DragValue::new(&mut minute).range(0..=59))
                .labelled_by(m.id);
            if ui
                .add_enabled(
                    !self.reminder.trim().is_empty(),
                    egui::Button::new(tr(ui, "Add reminder")),
                )
                .clicked()
            {
                action = Some(Action::Remind)
            }
        });
        self.at = date.and_hms_opt(hour, minute, 0);
        ui.separator();
        let alerts = doc.alerts(now);
        ui.heading(format!("{} · {}", tr(ui, "Due now"), alerts.len()));
        for alert in alerts {
            ui.horizontal_wrapped(|ui| {
                if alert.at.date() < now.date() {
                    ui.colored_label(ui.visuals().error_fg_color, tr(ui, "Overdue"));
                }
                ui.strong(alert.title);
                ui.label(alert.at.format("%Y-%m-%d %H:%M").to_string());
                if ui.button(tr(ui, "Snooze 10 min")).clicked() {
                    action = Some(Action::Respond(alert.id, true));
                }
                if ui.button(tr(ui, "Dismiss")).clicked() {
                    action = Some(Action::Respond(alert.id, false));
                }
            });
        }
        ui.separator();
        ui.heading(tr(ui, "Upcoming"));
        for (i, r) in doc
            .productivity
            .reminders
            .iter()
            .enumerate()
            .filter(|(_, r)| r.at > now)
        {
            ui.horizontal_wrapped(|ui| {
                ui.label(r.at.format("%Y-%m-%d %H:%M").to_string());
                ui.strong(&r.title);
                remove(
                    ui,
                    &mut self.confirm,
                    Action::Respond(AlertId::Custom(i), false),
                );
            });
        }
        for t in doc.tickets.iter().filter(|t| t.progress < 100) {
            if let Some(date) = t.due.filter(|d| *d > now.date()) {
                ui.label(format!("{date} · {}", t.id));
            }
        }
        for (at, id) in doc.snoozed(now) {
            ui.label(format!("{} · {id}", at.format("%Y-%m-%d %H:%M")));
        }
        action
    }

    pub(super) fn timer(&mut self, ui: &mut Ui, doc: &Document) -> Option<Action> {
        let mut action = None;
        let now = Local::now();
        let today = now.date_naive();
        if let Some(t) = &doc.productivity.timer {
            let running = t.since.is_some();
            if running {
                ui.ctx().request_repaint_after(Duration::from_secs(1));
            }
            if let Some(ticket) = doc.tickets.iter().find(|k| k.key == t.key) {
                ui.strong(&ticket.id);
                ui.label(&ticket.description);
            }
            ui.label(
                RichText::new(duration(t.elapsed(now.timestamp())))
                    .monospace()
                    .size(36.),
            );
            ui.horizontal_wrapped(|ui| {
                if ui
                    .button(tr(ui, if running { "Pause" } else { "Resume" }))
                    .clicked()
                {
                    action = Some(Action::Toggle)
                }
                if ui.button(tr(ui, "Stop and log")).clicked() {
                    action = Some(Action::Stop)
                }
                if ui.button(tr(ui, "Discard")).clicked() {
                    self.confirm = Some(Action::Discard);
                }
            });
            ui.weak(tr(ui, "Time is rounded up to whole minutes on stop."));
        } else if doc.tickets.is_empty() {
            ui.label(tr(ui, "Create a ticket to start timing."));
        } else {
            ui.horizontal_wrapped(|ui| {
                ticket_picker(ui, doc, &mut self.ticket);
                if let Some(key) = self.ticket
                    && doc.tickets.iter().any(|t| t.key == key)
                    && ui.button(tr(ui, "Start timer")).clicked()
                {
                    action = Some(Action::Start(key));
                }
            });
        }
        ui.separator();
        let minutes = doc.logged_minutes(today);
        ui.heading(format!(
            "{} · {} h {:02} min",
            tr(ui, "Logged today"),
            minutes / 60,
            minutes % 60
        ));
        for ticket in &doc.tickets {
            for e in ticket.development_log.iter().rev().filter(|e| {
                e.work.minutes > 0 && e.timestamp.with_timezone(&Local).date_naive() == today
            }) {
                ui.horizontal_wrapped(|ui| {
                    ui.strong(&ticket.id);
                    ui.label(
                        e.timestamp
                            .with_timezone(&Local)
                            .format("%H:%M")
                            .to_string(),
                    );
                    ui.label(format!("{} min", e.work.minutes));
                    ui.weak(tr(ui, e.work.category.label()));
                });
            }
        }
        action
    }
}
