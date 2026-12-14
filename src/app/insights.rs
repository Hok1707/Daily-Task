use super::*;
use chrono::Datelike;
use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};

#[derive(Clone, Copy)]
pub(super) enum Panel {
    Analytics,
    Security,
}

impl Panel {
    pub(super) fn title(self) -> &'static str {
        match self {
            Self::Analytics => "Analytics",
            Self::Security => "Security settings",
        }
    }
}

#[derive(Default)]
pub(super) struct Insights {
    pub(super) panel: Option<Panel>,
    checked: Option<NaiveDate>,
    retry: Option<Instant>,
    encryption_confirmation: Option<bool>,
}

impl Tracker {
    pub(super) fn daily_maintenance(&mut self, ctx: &Context, today: NaiveDate) {
        if let Some(vault) = &mut self.vault {
            vault.idle_minutes = self.preferences.security.lock_minutes;
            vault.expire_clipboard(ctx);
        }
        if self.insights.checked == Some(today)
            || self
                .insights
                .retry
                .is_some_and(|time| time.elapsed() < Duration::from_secs(60))
        {
            return;
        }
        let Some(doc) = &self.document else { return };
        if doc.tickets.is_empty()
            && doc.recycled.is_empty()
            && doc.overdue_history.is_empty()
            && doc.productivity.notes.is_empty()
            && doc.productivity.reminders.is_empty()
            && doc.productivity.schedules.is_empty()
            && doc.productivity.folders
                == crate::domain::productivity::Productivity::default().folders
        {
            return;
        }
        let observation = (!doc.overdue_history.contains_key(&today)).then(|| doc.clone());
        let result = (|| -> Result<()> {
            if let Some(updated) = observation {
                self.save(updated)?;
            }
            if self.preferences.security.daily_backups {
                self.store
                    .as_ref()
                    .ok_or("The data folder is unavailable.")?
                    .daily_backup(today, usize::from(self.preferences.security.keep))?;
            }
            Ok(())
        })();
        match result {
            Ok(()) => {
                self.insights.checked = Some(today);
                self.insights.retry = None;
            }
            Err(err) => {
                self.notice = Some((true, err.to_string()));
                self.insights.retry = Some(Instant::now());
            }
        }
    }

    pub(super) fn insights_dialog(&mut self, ctx: &Context, today: NaiveDate) {
        let Some(panel) = self.insights.panel else {
            return;
        };
        let mut close = false;
        let modal = egui::Modal::new(egui::Id::new("analytics_security")).show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width() - 80.).min(720.));
            ui.heading(tr(ui, panel.title()));
            egui::ScrollArea::vertical()
                .max_height(ctx.content_rect().height() * 0.68)
                .show(ui, |ui| match panel {
                    Panel::Security => self.security_settings(ui),
                    Panel::Analytics => {
                        if let Some(doc) = &self.document {
                            analytics(ui, doc, today);
                        }
                    }
                });
            close = ui.button(tr(ui, "Close")).clicked();
        });
        if close || modal.should_close() {
            self.insights.panel = None;
            self.insights.encryption_confirmation = None;
        }
    }

    fn security_settings(&mut self, ui: &mut Ui) {
        let mut prefs = self.preferences;
        ui.checkbox(
            &mut prefs.security.daily_backups,
            tr(ui, "Automatic daily backups"),
        );
        ui.horizontal(|ui| {
            ui.label(tr(ui, "Daily backups to keep"));
            ui.add(egui::DragValue::new(&mut prefs.security.keep).range(1..=90));
        });
        ui.horizontal(|ui| {
            ui.label(tr(ui, "Vault idle lock (minutes)"));
            ui.add(egui::DragValue::new(&mut prefs.security.lock_minutes).range(1..=30));
        });
        if prefs != self.preferences {
            match data_dir().and_then(|dir| prefs.save(&dir)) {
                Ok(()) => {
                    self.preferences = prefs;
                    self.insights.checked = None;
                }
                Err(err) => self.notice = Some((true, err.to_string())),
            }
        }
        ui.separator();
        let (Some(store), Some(doc)) = (&mut self.store, &self.document) else {
            return;
        };
        let mut encrypted = store.encrypted;
        if ui
            .checkbox(
                &mut encrypted,
                tr(ui, "Encrypt ticket storage with Windows"),
            )
            .changed()
        {
            self.insights.encryption_confirmation = Some(encrypted);
        }
        ui.label(tr(ui,"Encryption covers the live file and future backups. Restore encrypted backups with the same Windows user profile. Earlier copies and exports retain their original format."));
        if let Some(enabled) = self.insights.encryption_confirmation {
            ui.horizontal(|ui| {
                if ui
                    .button(tr(
                        ui,
                        if enabled {
                            "Enable encryption"
                        } else {
                            "Save as plain JSON"
                        },
                    ))
                    .clicked()
                {
                    if let Err(err) = store.change_encryption(doc, enabled) {
                        self.notice = Some((true, err.to_string()));
                    }
                    self.insights.encryption_confirmation = None;
                }
                if ui.button(tr(ui, "Cancel")).clicked() {
                    self.insights.encryption_confirmation = None;
                }
            });
        }
    }
}

fn analytics(ui: &mut Ui, doc: &Document, today: NaiveDate) {
    let week = today.iso_week();
    let week_count = doc
        .tickets
        .iter()
        .filter(|t| t.progress == 100)
        .filter_map(|t| t.completed_on)
        .filter(|d| d.iso_week() == week && *d <= today)
        .count();
    let month_count = doc
        .tickets
        .iter()
        .filter(|t| t.progress == 100)
        .filter_map(|t| t.completed_on)
        .filter(|d| d.year() == today.year() && d.month() == today.month() && *d <= today)
        .count();
    ui.strong(tr(ui, "Recorded completions"));
    ui.label(format!(
        "{}  {week_count}     {}  {month_count}",
        tr(ui, "This week"),
        tr(ui, "This month")
    ));
    let incidents = doc
        .tickets
        .iter()
        .filter(|t| matches!(t.details, Details::Incident { .. }))
        .count();
    ui.label(format!(
        "{}  {}     {}  {}",
        tr(ui, "Incident"),
        incidents,
        tr(ui, "Change"),
        doc.tickets.len() - incidents
    ));
    let mut modules = BTreeMap::<&str, (usize, u64)>::new();
    let mut times = Vec::new();
    let mut deployments = Vec::new();
    for ticket in &doc.tickets {
        let minutes = ticket
            .development_log
            .iter()
            .map(|e| u64::from(e.work.minutes))
            .sum::<u64>();
        let group = modules.entry(&ticket.module).or_default();
        group.0 += usize::from(ticket.progress < 100);
        group.1 += minutes;
        if minutes > 0 {
            times.push((minutes, &ticket.id));
        }
        if let Some(d) = ticket.deployment
            && (0..7).contains(&(d - today).num_days())
        {
            deployments.push((d, &ticket.id));
        }
    }
    ui.separator();
    ui.strong(tr(ui, "Module workload"));
    for (module, (open, minutes)) in modules {
        ui.label(format!(
            "{} · {open} {} · {minutes} {}",
            if module.is_empty() {
                tr(ui, "(Blank)")
            } else {
                module
            },
            tr(ui, "Open tickets"),
            tr(ui, "min")
        ));
    }
    ui.collapsing(tr(ui, "Time by ticket"), |ui| {
        times.sort_unstable_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(b.1)));
        egui::ScrollArea::vertical()
            .id_salt("analytics_time")
            .max_height(180.)
            .show_rows(ui, 22., times.len(), |ui, range| {
                for (minutes, id) in &times[range] {
                    ui.label(format!("{id} · {minutes} {}", tr(ui, "min")));
                }
            });
    });
    ui.collapsing(tr(ui, "Upcoming Deployments"), |ui| {
        deployments.sort_unstable();
        if deployments.is_empty() {
            ui.label(tr(ui, "No deployments scheduled"));
        }
        egui::ScrollArea::vertical()
            .id_salt("analytics_schedule")
            .max_height(180.)
            .show_rows(ui, 22., deployments.len(), |ui, range| {
                for (date, id) in &deployments[range] {
                    ui.label(format!("{date} · {id}"));
                }
            });
    });
    ui.separator();
    ui.strong(tr(ui, "Overdue trend"));
    for (date, count) in doc.overdue_history.iter().rev().take(14) {
        ui.label(format!("{date} · {count}"));
    }
}
