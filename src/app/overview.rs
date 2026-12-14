use super::*;
use crate::domain::model::Priority;

use std::cmp::Reverse;

struct Overview<'a> {
    priorities: Vec<&'a Ticket>,
    deployments: Vec<&'a Ticket>,
    recent: Vec<(&'a Ticket, NaiveDate, &'static str)>,
}

impl<'a> Overview<'a> {
    fn new(tickets: &'a [Ticket], today: NaiveDate) -> Self {
        let mut priorities = Vec::new();
        let mut deployments = Vec::new();
        let mut activity = Vec::new();
        for t in tickets {
            if t.active(today) {
                priorities.push(t);
            }
            if View::Deployments.includes(t, today) {
                deployments.push(t);
            }
            for log in &t.development_log {
                activity.push((
                    log.timestamp.timestamp(),
                    t,
                    log.timestamp.date_naive(),
                    "Development Log",
                ));
            }
            for event in &t.plan.history {
                activity.push((
                    event.recorded_at.timestamp(),
                    t,
                    event.recorded_at.date_naive(),
                    if event.rolled_back {
                        "Rolled back"
                    } else {
                        "Deployment"
                    },
                ));
            }
            if let Some(date) = t.completed_on
                && t.progress == 100
            {
                activity.push((i64::MIN, t, date, "Completed"));
            }
        }
        priorities.sort_by_key(|t| {
            (
                !t.due.is_some_and(|d| d < today),
                match t.priority {
                    Priority::Urgent => 0,
                    Priority::High => 1,
                    Priority::Normal => 2,
                    Priority::Low => 3,
                },
                t.due.unwrap_or(NaiveDate::MAX),
                t.key,
            )
        });
        deployments.sort_by_key(|t| (t.deployment, t.key));
        activity.sort_by_key(|(stamp, t, date, _)| Reverse((*date, *stamp, t.key)));
        let recent = activity
            .into_iter()
            .map(|(_, ticket, date, label)| (ticket, date, label))
            .collect();
        Self {
            priorities,
            deployments,
            recent,
        }
    }

    fn show(&self, ui: &mut Ui, today: NaiveDate, full: bool) -> Option<Ticket> {
        let mut open = None;
        let mut section = |ui: &mut Ui, index: usize| {
            let p = theme::palette(ui);
            egui::Frame::new()
                .fill(p.surface)
                .corner_radius(10)
                .inner_margin(10)
                .stroke(Stroke::new(1_f32, p.edge))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    if !full {
                        ui.set_min_height(103.);
                    }
                    ui.spacing_mut().item_spacing.y = 4.;
                    let heading = [
                        "Today’s priorities",
                        "Upcoming Deployments",
                        "Recent activity",
                    ][index];
                    ui.strong(tr(ui, heading));
                    let limit = if full { PAGE_SIZE } else { 2 };
                    let mut row = |ui: &mut Ui, t: &Ticket, caption: String| {
                        let label = format!("{}   ·   {caption}", t.id);
                        let response = ui.add(
                            egui::Button::new(RichText::new(label).color(p.link))
                                .frame_when_inactive(false)
                                .truncate(),
                        );
                        if response.on_hover_text(&t.description).clicked() {
                            open = Some(t.clone());
                        }
                    };
                    let empty = match index {
                        0 => {
                            for t in self.priorities.iter().take(limit) {
                                let reason = if t.due.is_some_and(|d| d < today) {
                                    "Overdue"
                                } else {
                                    t.priority.label()
                                };
                                row(
                                    ui,
                                    t,
                                    format!(
                                        "{} · {}",
                                        tr(ui, reason),
                                        t.description.lines().next().unwrap_or_default()
                                    ),
                                );
                            }
                            self.priorities.is_empty()
                        }
                        1 => {
                            for t in self.deployments.iter().take(limit) {
                                if let Some(d) = t.deployment {
                                    row(
                                        ui,
                                        t,
                                        format!(
                                            "{d} · {}",
                                            t.description.lines().next().unwrap_or_default()
                                        ),
                                    );
                                }
                            }
                            self.deployments.is_empty()
                        }
                        _ => {
                            for (t, d, label) in self.recent.iter().take(limit) {
                                row(ui, t, format!("{} · {d}", tr(ui, label)));
                            }
                            self.recent.is_empty()
                        }
                    };
                    if empty {
                        ui.weak(tr(
                            ui,
                            [
                                "No active tickets",
                                "No deployments scheduled",
                                "No recent activity",
                            ][index],
                        ));
                    }
                });
        };
        if full {
            for i in 0..3 {
                section(ui, i);
            }
        } else {
            ui.columns(3, |columns| {
                for (i, col) in columns.iter_mut().enumerate() {
                    section(col, i);
                }
            });
        }
        open
    }
}

impl Tracker {
    pub(super) fn highlights(&mut self, ui: &mut Ui, today: NaiveDate) {
        if let Some(doc) = &self.document
            && !doc.tickets.is_empty()
            && ui.available_height() > 416.
            && ui.available_width() > 750.
            && let Some(t) = Overview::new(&doc.tickets, today).show(ui, today, false)
        {
            self.start_editor(t, false, false);
        }
    }
    pub(super) fn overview_dialog(&mut self, ctx: &Context, today: NaiveDate) {
        if !self.overview_open {
            return;
        }
        let Some(doc) = &self.document else { return };
        let mut open = None;
        let mut close = false;
        let modal = egui::Modal::new(egui::Id::new("overview")).show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width() - 80.).min(680.));
            ui.heading(tr(ui, "Work overview"));
            egui::ScrollArea::vertical()
                .max_height(ctx.content_rect().height() - 160.)
                .show(ui, |ui| {
                    open = Overview::new(&doc.tickets, today).show(ui, today, true);
                });
            close = ui.button(tr(ui, "Close")).clicked();
        });
        if close || modal.should_close() || open.is_some() {
            self.overview_open = false;
        }
        if let Some(t) = open {
            self.start_editor(t, false, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overview_orders_active_work_and_limits_deployments_to_seven_days() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
        let mut urgent = Ticket::new(1, today);
        urgent.priority = Priority::Urgent;
        urgent.deployment = Some(today + chrono::Days::new(6));
        let mut overdue = Ticket::new(2, today.pred_opt().unwrap());
        overdue.due = Some(overdue.start);
        overdue.deployment = Some(today);
        let mut done = Ticket::new(3, today);
        done.progress = 100;
        done.completed_on = Some(today);
        done.deployment = Some(today + chrono::Days::new(7));
        let tickets = [urgent, overdue, done];
        let view = Overview::new(&tickets, today);
        assert_eq!(
            view.priorities.iter().map(|t| t.key).collect::<Vec<_>>(),
            [2, 1]
        );
        assert_eq!(
            view.deployments.iter().map(|t| t.key).collect::<Vec<_>>(),
            [2, 1]
        );
        assert_eq!(view.recent[0].0.key, 3);
    }
}
