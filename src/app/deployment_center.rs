use super::*;
use crate::domain::deployment::{Environment, adjacent_month, month_start};
use chrono::Datelike;
use std::collections::BTreeMap;

const POST: [&str; 2] = ["Smoke tests passed", "Monitoring verified"];

pub(super) struct Calendar {
    month: NaiveDate,
    day: Option<NaiveDate>,
    environment: Option<Environment>,
    page: usize,
}
impl Calendar {
    pub(super) fn new(today: NaiveDate) -> Self {
        Self {
            month: month_start(today),
            day: None,
            environment: None,
            page: 0,
        }
    }
}

impl Tracker {
    pub(super) fn deployment_center(&mut self, ctx: &Context) {
        let Some(calendar) = &mut self.calendar else {
            return;
        };
        let Some(doc) = &self.document else { return };
        let mut open = None;
        let mut close = false;
        let modal = egui::Modal::new(egui::Id::new("deployment_center")).show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width() - 72.).min(780.));
            ui.heading(tr(ui, "Deployment Center"));
            egui::ScrollArea::vertical()
                .max_height((ctx.content_rect().height() - 150.).max(180.))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for (label, next) in [("Previous", false), ("Next", true)] {
                            let target = adjacent_month(calendar.month, next);
                            if ui
                                .add_enabled(target.is_some(), egui::Button::new(tr(ui, label)))
                                .clicked()
                            {
                                calendar.month = target.unwrap();
                                calendar.day = None;
                                calendar.page = 0;
                            }
                        }
                        ui.strong(format!(
                            "{} {}",
                            tr(ui, &calendar.month.format("%B").to_string()),
                            calendar.month.year()
                        ));
                        if ui.button(tr(ui, "Today")).clicked() {
                            let today = Local::now().date_naive();
                            calendar.month = month_start(today);
                            calendar.day = Some(today);
                            calendar.page = 0;
                        }
                        let old = calendar.environment;
                        ComboBox::from_label(tr(ui, "Environment"))
                            .selected_text(tr(ui, old.map_or("Any", Environment::label)))
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut calendar.environment, None, tr(ui, "Any"));
                                for env in Environment::ALL {
                                    ui.selectable_value(
                                        &mut calendar.environment,
                                        Some(env),
                                        tr(ui, env.label()),
                                    );
                                }
                            });
                        if old != calendar.environment {
                            calendar.page = 0;
                        }
                    });
                    let mut days: BTreeMap<NaiveDate, Vec<&Ticket>> = BTreeMap::new();
                    for ticket in &doc.tickets {
                        if let Some(date) = ticket.deployment
                            && month_start(date) == calendar.month
                            && calendar
                                .environment
                                .is_none_or(|env| env == ticket.plan.environment)
                        {
                            days.entry(date).or_default().push(ticket);
                        }
                    }
                    egui::Grid::new("month_days")
                        .num_columns(7)
                        .spacing([8., 4.])
                        .show(ui, |ui| {
                            for name in ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"] {
                                ui.small(tr(ui, name));
                            }
                            ui.end_row();
                            let offset = calendar.month.weekday().num_days_from_monday();
                            for _ in 0..offset {
                                ui.label("");
                            }
                            for day in 1..=31 {
                                let Some(date) = calendar.month.with_day(day) else {
                                    break;
                                };
                                let count = days.get(&date).map_or(0, Vec::len);
                                let label = if count > 0 {
                                    format!("{day} · {count}")
                                } else {
                                    day.to_string()
                                };
                                if ui
                                    .selectable_label(calendar.day == Some(date), label)
                                    .clicked()
                                {
                                    calendar.day = Some(date);
                                    calendar.page = 0;
                                }
                                if (offset + day).is_multiple_of(7) {
                                    ui.end_row();
                                }
                            }
                        });
                    ui.separator();
                    if let Some(day) = calendar.day {
                        ui.horizontal(|ui| {
                            ui.strong(day.to_string());
                            if ui.button(tr(ui, "Show full month")).clicked() {
                                calendar.day = None;
                                calendar.page = 0;
                            }
                        });
                    }
                    let rows: Vec<_> = days
                        .iter()
                        .filter(|(d, _)| calendar.day.is_none_or(|day| day == **d))
                        .flat_map(|(_, v)| v.iter().copied())
                        .collect();
                    if rows.is_empty() {
                        ui.label(tr(ui, "No deployments scheduled"));
                    }
                    let pages = rows.len().div_ceil(PAGE_SIZE).max(1);
                    calendar.page = calendar.page.min(pages - 1);
                    if pages > 1 {
                        ui.horizontal(|ui| {
                            if ui
                                .add_enabled(
                                    calendar.page > 0,
                                    egui::Button::new(tr(ui, "Previous")),
                                )
                                .clicked()
                            {
                                calendar.page -= 1;
                            }
                            ui.label(format!("{} / {}", calendar.page + 1, pages));
                            if ui
                                .add_enabled(
                                    calendar.page + 1 < pages,
                                    egui::Button::new(tr(ui, "Next")),
                                )
                                .clicked()
                            {
                                calendar.page += 1;
                            }
                        });
                    }
                    for ticket in rows
                        .into_iter()
                        .skip(calendar.page * PAGE_SIZE)
                        .take(PAGE_SIZE)
                    {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(ticket.deployment.unwrap().to_string());
                            if ui.link(&ticket.id).clicked() {
                                open = Some(ticket.clone());
                            }
                            ui.label(tr(ui, ticket.plan.environment.label()));
                            ui.label(&ticket.plan.version);
                            if let Some(percent) = ticket.ready_percent() {
                                ui.label(format!("{} {percent}%", tr(ui, "Readiness")));
                            }
                        });
                    }
                });
            close = ui.button(tr(ui, "Close")).clicked();
        });
        if let Some(ticket) = open {
            self.start_editor(ticket, false, false);
            close = true;
        }
        if close || modal.should_close() {
            self.calendar = None;
        }
    }
}

pub(super) fn plan_fields(ui: &mut Ui, t: &mut Ticket, expanded: &mut Option<&'static str>) {
    ui.collapsing(tr(ui, "Deployment plan"), |ui| {
        ComboBox::from_label(tr(ui, "Environment"))
            .selected_text(tr(ui, t.plan.environment.label()))
            .show_ui(ui, |ui| {
                for env in Environment::ALL {
                    ui.selectable_value(&mut t.plan.environment, env, tr(ui, env.label()));
                }
            });
        text_field(ui, "Package version", &mut t.plan.version);
        note_field(ui, "SQL script", &mut t.plan.sql, expanded);
        note_field(ui, "Rollback instructions", &mut t.plan.rollback, expanded);
        ui.strong(tr(ui, "Post-deployment checks"));
        for (label, state) in POST.into_iter().zip(&mut t.plan.checks) {
            ComboBox::from_label(tr(ui, label))
                .selected_text(tr(ui, state.label()))
                .show_ui(ui, |ui| {
                    for step in [Step::Pending, Step::Done, Step::NotApplicable] {
                        ui.selectable_value(state, step, tr(ui, step.label()));
                    }
                });
        }
        ui.horizontal_wrapped(|ui| {
            for (label, rollback) in [("Record deployment", false), ("Record rollback", true)] {
                if ui
                    .add_enabled(t.deployment.is_some(), egui::Button::new(tr(ui, label)))
                    .on_disabled_hover_text(tr(ui, "Set a deployment date first."))
                    .clicked()
                {
                    t.record_deployment(rollback);
                }
            }
        });
        history(ui, t);
    });
}

fn history(ui: &mut Ui, t: &Ticket) {
    if !t.plan.history.is_empty() {
        ui.strong(tr(ui, "Deployment history"));
        for event in t.plan.history.iter().rev() {
            ui.label(format!(
                "{} · {} · {} · {} · {}",
                event.recorded_at.format("%Y-%m-%d %H:%M %:z"),
                tr(
                    ui,
                    if event.rolled_back {
                        "Rolled back"
                    } else {
                        "Deployed"
                    }
                ),
                tr(ui, event.environment.label()),
                event.version,
                event.scheduled
            ));
            for (label, step) in POST.into_iter().zip(event.checks) {
                ui.small(format!("{} · {}", tr(ui, label), tr(ui, step.label())));
            }
        }
    }
}

pub(super) fn plan_preview(ui: &mut Ui, t: &Ticket, cache: &mut CommonMarkCache) {
    if t.deployment.is_none() && t.plan == Default::default() {
        return;
    }
    ui.heading(tr(ui, "Deployment plan"));
    ui.label(format!(
        "{} · {}",
        tr(ui, t.plan.environment.label()),
        t.plan.version
    ));
    if let Some(percent) = t.ready_percent() {
        ui.label(format!("{} {percent}%", tr(ui, "Readiness")));
    }
    if !t.plan.sql.is_empty() {
        markdown_section(ui, cache, "SQL script", &fenced_code_block(&t.plan.sql));
    }
    markdown_section(ui, cache, "Rollback instructions", &t.plan.rollback);
    for (label, step) in POST.into_iter().zip(t.plan.checks) {
        ui.label(format!("{} · {}", tr(ui, label), tr(ui, step.label())));
    }
    history(ui, t);
}
