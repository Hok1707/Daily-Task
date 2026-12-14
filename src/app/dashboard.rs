#[cfg(windows)]
use super::insights::Panel;
use super::*;
use crate::{
    ui::i18n::is_khmer,
    ui::theme::{palette, primary},
};
use chrono::Datelike;
use egui::{Align, Align2, Frame, Layout, Rect, Sense, StrokeKind, containers::Sides, vec2};

impl Tracker {
    pub(super) fn header(&mut self, ui: &mut Ui, today: NaiveDate) {
        let sidebar = self.has_sidebar(ui.ctx());
        let compact = ui.available_width() < 920.0 || sidebar;
        let mut prefs = self.preferences;
        Sides::new().height(48.0).show(
            ui,
            |ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
                mark(ui, rect);
                ui.allocate_ui_with_layout(vec2(256.0, 44.0), Layout::top_down(Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(
                        RichText::new(tr(ui, "Daily Work Tracker"))
                            .size(if cfg!(windows) { 23.0 } else { 21.0 })
                            .strong(),
                    );
                    ui.label(RichText::new(display_date(ui, today)).small().weak());
                });
            },
            |ui| {
                if compact {
                    ui.spacing_mut().button_padding.x = 8.0;
                }
                let switch_to = tr(ui, if prefs.dark { "Light" } else { "Dark" });
                if ui.button(switch_to).clicked() {
                    prefs.dark = !prefs.dark;
                }
                let khmer = crate::ui::i18n::translate("Khmer");
                ComboBox::from_id_salt("language")
                    .width(92.0)
                    .selected_text(if prefs.khmer { khmer } else { "English" })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut prefs.khmer, false, "English");
                        ui.selectable_value(&mut prefs.khmer, true, khmer);
                    })
                    .response
                    .on_hover_text(tr(ui, "Language"));
                if self.document.is_some() && self.editor.is_none() && !self.vault_open {
                    ui.separator();
                    if !compact
                        && self.vault.is_some()
                        && ui.button(tr(ui, "Credential Vault")).clicked()
                    {
                        self.vault_open = true;
                    }
                    ui.menu_button(tr(ui, if compact { "Tools" } else { "Files" }), |ui| {
                        for page in productivity::Page::ALL {
                            if ui.button(tr(ui, page.label())).clicked() {
                                self.productivity.page = Some(page);
                                ui.close();
                                ui.ctx().request_repaint();
                            }
                        }
                        ui.separator();
                        if ui.button(tr(ui, "Developer Toolbox")).clicked() {
                            self.toolbox = Some(Default::default());
                            ui.close();
                            ui.ctx().request_repaint();
                        }
                        if ui.button(tr(ui, "WAR Inspector")).clicked() {
                            self.inspector = Some(Default::default());
                            ui.close();
                            ui.ctx().request_repaint();
                        }
                        #[cfg(windows)]
                        if ui.button(tr(ui, "Module settings")).clicked() {
                            self.module_draft = Some((
                                self.document.as_ref().unwrap().module_edits(),
                                String::new(),
                            ));
                            ui.close();
                        }
                        if ui.button(tr(ui, "Work overview")).clicked() {
                            self.overview_open = true;
                            ui.close();
                        }
                        for (name, bin) in [("Global search", false), ("Recycle bin", true)] {
                            if ui.button(tr(ui, name)).clicked() {
                                self.workspace.open(bin);
                                ui.close();
                            }
                        }
                        #[cfg(windows)]
                        if ui.button(tr(ui, "Deployment Center")).clicked() {
                            self.calendar = Some(super::deployment_center::Calendar::new(today));
                            ui.close();
                        }
                        #[cfg(windows)]
                        if ui.button(tr(ui, "Daily log report")).clicked() {
                            self.report_date = Some(today);
                            self.status_draft = Some(crate::domain::status_update::daily_logs(
                                &self.document.as_ref().unwrap().tickets,
                                today,
                            ));
                            ui.close();
                        }
                        #[cfg(windows)]
                        for panel in [Panel::Analytics, Panel::Security] {
                            if ui.button(tr(ui, panel.title())).clicked() {
                                self.insights.panel = Some(panel);
                                ui.close();
                            }
                        }
                        if ui.button(tr(ui, "Storage settings")).clicked() {
                            self.open_storage();
                            ui.close();
                        }
                        for (name, export) in [("Export CSV", true), ("Back Up Data", false)] {
                            if ui.button(tr(ui, name)).clicked() {
                                ui.close();
                                self.choose_output(export, today);
                            }
                        }
                        if ui.button(tr(ui, "Restore Data")).clicked() {
                            ui.close();
                            self.choose_restore();
                        }
                        if compact && self.vault.is_some() {
                            ui.separator();
                            if ui.button(tr(ui, "Credential Vault")).clicked() {
                                ui.close();
                                self.vault_open = true;
                            }
                        }
                    });
                }
            },
        );
        if prefs != self.preferences {
            self.preferences = prefs;
            prefs.apply(ui.ctx());
            if self.store.is_some() && data_dir().and_then(|dir| prefs.save(&dir)).is_err() {
                self.notice = Some((true, "Unable to save display settings.".into()));
            }
        }
        ui.add_space(4.0);
    }

    fn navigation(&mut self, ui: &mut Ui, today: NaiveDate) {
        let compact = ui.available_width() < 850.0;
        let mut view = self.view.view;
        let sidebar = self.has_sidebar(ui.ctx());
        let ((), (new_ticket, report)) = Sides::new().height(44.0).show(
            ui,
            |ui| {
                let shortcut = if cfg!(target_os = "macos") {
                    "Cmd K"
                } else {
                    "Ctrl K"
                };
                if sidebar {
                    ui.heading(tr(ui, super::sidebar::Destination::Page(view).label()));
                } else {
                    let views = [View::Today, View::All, View::Deployments];
                    ComboBox::from_id_salt("view")
                        .width(190.0)
                        .selected_text(tr(ui, view.label()))
                        .show_ui(ui, |ui| {
                            for option in views {
                                ui.selectable_value(&mut view, option, tr(ui, option.label()));
                            }
                        });
                }
                let name = if ui.ctx().content_rect().width() < 760. {
                    tr(ui, "Search").to_string()
                } else {
                    format!("{}    {shortcut}", tr(ui, "Search"))
                };
                if ui.button(name).clicked() {
                    self.workspace.open(false);
                }
            },
            |ui| {
                let new_ticket = primary(ui, &format!("+  {}", tr(ui, "New Ticket"))).clicked();
                let report = self.view.view != View::All
                    && ui
                        .button(tr(
                            ui,
                            if compact || cfg!(windows) {
                                "Status Update"
                            } else {
                                "Copy Status Update"
                            },
                        ))
                        .clicked();
                (new_ticket, report)
            },
        );
        if self.view.view != view {
            self.view = ViewState::new(view);
            self.page = 0;
            self.today_group = None;
        }
        let doc = self.document.as_ref().unwrap();
        if new_ticket {
            self.start_editor(Ticket::new(doc.next_ticket_key, today), false, true);
        } else if report {
            self.status_draft = Some(build_status_update(&doc.tickets, today));
        }
    }

    pub(super) fn dashboard(&mut self, ui: &mut Ui, today: NaiveDate) {
        self.navigation(ui, today);
        if self.view.view == View::Today {
            self.productivity_strip(ui, today);
        }
        #[cfg(windows)]
        if self.view.view == View::Deployments && ui.button(tr(ui, "Deployment Center")).clicked() {
            self.calendar = Some(super::deployment_center::Calendar::new(today));
        }
        if self.view.view == View::Today {
            let tickets = &self.document.as_ref().unwrap().tickets;
            ui.add_space(2.0);
            let light = !ui.visuals().dark_mode;
            let strip = if light {
                Frame::new()
                    .fill(palette(ui).surface)
                    .inner_margin(5)
                    .corner_radius(12)
                    .stroke(Stroke::new(1.0_f32, palette(ui).edge))
            } else {
                Frame::new()
            };
            strip.show(ui, |ui| {
                ui.horizontal(|ui| {
                    if light {
                        ui.spacing_mut().item_spacing.x = 0.;
                    }
                    let width = (ui.available_width() - 4. * ui.spacing().item_spacing.x) / 5.;
                    for (index, group) in TodayGroup::ALL.into_iter().enumerate() {
                        let count = group.count(tickets, today);
                        let selected = self.today_group == Some(group);
                        if metric(ui, width, index, group, count, selected).clicked() {
                            self.page = 0;
                            self.today_group = (!selected).then_some(group);
                        }
                    }
                });
            });
        }
        let filter_count = self
            .view
            .filters
            .iter()
            .filter(|f| f.blank || f.value.is_some() || !f.min.is_empty() || !f.max.is_empty())
            .count();
        if self.view.view == View::Today && self.today_group.is_none() && filter_count == 0 {
            self.highlights(ui, today);
        }
        ui.add_space(4.0);
        let mut sort = None;
        let mut open = None;
        let mut show_all = false;
        let mut clear_group = false;
        let mut reset = false;
        Frame::new()
            .fill(palette(ui).surface)
            .corner_radius(if ui.visuals().dark_mode { 16 } else { 12 })
            .stroke(Stroke::new(1.0_f32, palette(ui).edge))
            .inner_margin(14)
            .show(ui, |ui| {
                ui.set_min_size(ui.available_size().max(vec2(0.0, 0.0)));
                let compact = ui.available_width() < 780.0;
                let mut controls = |ui: &mut Ui| {
                    #[cfg(windows)]
                    if !compact && ui.button(tr(ui, "Analytics")).clicked() {
                        self.insights.panel = Some(Panel::Analytics);
                    }
                    self.preset_menu(ui);
                    let mut filters = tr(ui, "Filters").to_string();
                    if filter_count > 0 {
                        filters.push_str(&format!("  ({filter_count})"));
                    }
                    if ui.button(filters).clicked() {
                        self.filters_open = true;
                        self.page = 0;
                    }
                    if filter_count > 0 {
                        reset = ui
                            .button(tr(ui, if compact { "Clear" } else { "Clear Filters" }))
                            .clicked();
                    }
                };
                // Presets can change the view. Resolve the matching rows after the controls run.
                let top = ui.available_rect_before_wrap();
                let controls_area = Rect::from_min_size(top.min, vec2(top.width(), 34.0));
                let used = ui
                    .scope_builder(
                        egui::UiBuilder::new()
                            .max_rect(controls_area)
                            .layout(Layout::right_to_left(Align::Center)),
                        &mut controls,
                    )
                    .response
                    .rect;
                if reset {
                    self.view.filters = Default::default();
                    self.page = 0;
                    self.today_group = None;
                }
                let doc = self.document.as_ref().unwrap();
                let rows = scoped_rows(&doc.tickets, &self.view, today, self.today_group);
                let heading = self.today_group.map(TodayGroup::label).unwrap_or(
                    if self.view.view == View::Deployments {
                        "Next 7 days"
                    } else {
                        "Tickets"
                    },
                );
                let left = Rect::from_min_max(
                    top.min,
                    egui::pos2(used.left() - 8.0, controls_area.bottom()),
                );
                let mut title = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(left)
                        .layout(Layout::left_to_right(Align::Center)),
                );
                let label = format!("{}  ·  {}", tr(&title, heading), rows.len());
                title.add(egui::Label::new(RichText::new(label).size(17.0).strong()).truncate());
                if self.today_group.is_some() && !compact {
                    clear_group = title.button(tr(&title, "Show All Today")).clicked();
                }
                ui.separator();
                if rows.is_empty() {
                    let empty = doc.tickets.is_empty();
                    let headline = if empty {
                        "No tickets yet"
                    } else if filter_count != 0 || self.today_group.is_some() {
                        "No matching tickets"
                    } else if self.view.view == View::Deployments {
                        "No deployments scheduled"
                    } else {
                        "No tickets for today"
                    };
                    ui.vertical_centered(|ui| {
                        ui.add_space(((ui.available_height() - 142.0) * 0.4).max(0.0));
                        if ui.available_height() > 124.0 {
                            let (rect, _) =
                                ui.allocate_exact_size(vec2(60.0, 52.0), Sense::hover());
                            empty_illustration(ui, rect);
                        }
                        ui.label(RichText::new(tr(ui, headline)).size(18.0).strong());
                        if empty {
                            ui.label(
                                RichText::new(tr(ui, "Start by adding an incident or a change."))
                                    .weak(),
                            );
                        } else if self.view.view != View::All {
                            show_all = ui.button(tr(ui, "View all tickets")).clicked();
                        } else {
                            reset = ui.button(tr(ui, "Clear Filters")).clicked();
                        }
                    });
                } else {
                    let pages = rows.len().div_ceil(PAGE_SIZE);
                    self.page = self.page.min(pages - 1);
                    if pages > 1 {
                        ui.horizontal(|ui| {
                            if ui
                                .add_enabled(self.page > 0, egui::Button::new(tr(ui, "Previous")))
                                .clicked()
                            {
                                self.page -= 1;
                            }
                            ui.label(format!("{} / {}", self.page + 1, pages));
                            if ui
                                .add_enabled(
                                    self.page + 1 < pages,
                                    egui::Button::new(tr(ui, "Next")),
                                )
                                .clicked()
                            {
                                self.page += 1;
                            }
                        });
                    }
                    let start = self.page * PAGE_SIZE;
                    (sort, open) =
                        self.table(ui, &rows[start..(start + PAGE_SIZE).min(rows.len())], today);
                }
            });
        if show_all {
            self.view = ViewState::new(View::All);
            self.page = 0;
            self.today_group = None;
        }
        if reset {
            self.view.filters = Default::default();
        }
        if clear_group || reset {
            self.page = 0;
            self.today_group = None;
            ui.ctx().request_repaint();
        }
        if let Some(column) = sort {
            self.view.descending = self.view.sort == column && !self.view.descending;
            self.view.sort = column;
            self.page = 0;
        }
        if let Some((ticket, quick)) = open {
            self.start_editor(ticket, quick, quick);
        }
        #[cfg(windows)]
        self.module_settings(ui.ctx());
        if self.filters_open {
            self.filters(ui);
        }
    }

    #[cfg(windows)]
    fn module_settings(&mut self, ctx: &Context) {
        let Some((mut edits, mut error)) = self.module_draft.take() else {
            return;
        };
        let mut cancel = false;
        let mut save = false;
        egui::Modal::new(egui::Id::new("module_settings")).show(ctx, |ui| {
            ui.set_width(430.);
            ui.heading(tr(ui, "Module settings"));
            ui.label(tr(
                ui,
                "Renaming updates all matching tickets. Reassign tickets before deleting a module.",
            ));
            let add = ui
                .add_enabled(
                    edits.len() < crate::domain::document::MAX_MODULES,
                    egui::Button::new(tr(ui, "Add module")),
                )
                .on_disabled_hover_text(tr(ui, "Maximum 256 modules."))
                .clicked();
            if add {
                edits.insert(0, Default::default());
            }
            let mut remove = None;
            egui::ScrollArea::vertical()
                .max_height((ctx.content_rect().height() - 260.).clamp(100., 360.))
                .show(ui, |ui| {
                    for (index, edit) in edits.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            let field = ui.add(
                                egui::TextEdit::singleline(&mut edit.name)
                                    .char_limit(crate::domain::document::MAX_MODULE_CHARS)
                                    .desired_width(290.)
                                    .hint_text(tr(ui, "Module")),
                            );
                            if add && index == 0 {
                                field.request_focus();
                                field.scroll_to_me(Some(egui::Align::Min));
                            }
                            if ui
                                .add_enabled(!edit.in_use, egui::Button::new(tr(ui, "Delete")))
                                .on_disabled_hover_text(tr(ui, "This module is still in use."))
                                .clicked()
                            {
                                remove = Some(index);
                            }
                        });
                    }
                });
            if let Some(index) = remove {
                edits.remove(index);
            }
            if !error.is_empty() {
                ui.colored_label(ui.visuals().error_fg_color, tr(ui, &error));
            }
            ui.horizontal(|ui| {
                save = theme::primary(ui, tr(ui, "Save")).clicked();
                cancel = ui.button(tr(ui, "Cancel")).clicked();
            });
        });
        if cancel || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            return;
        }
        if save {
            let result = self
                .document
                .as_ref()
                .unwrap()
                .edited_modules(&edits)
                .and_then(|doc| self.save(doc));
            match result {
                Ok(()) => {
                    if let Some(value) = &mut self.view.module_filter_mut().value
                        && let Some(edit) = edits
                            .iter()
                            .find(|edit| edit.original.as_deref() == Some(value.as_str()))
                    {
                        edit.name.trim().clone_into(value);
                    }
                    return;
                }
                Err(err) => error = err.to_string(),
            }
        }
        self.module_draft = Some((edits, error));
    }

    fn filters(&mut self, ui: &Ui) {
        let mut modules: Vec<_> = self
            .document
            .as_ref()
            .unwrap()
            .tickets
            .iter()
            .map(|ticket| ticket.module.as_str())
            .collect();
        #[cfg(windows)]
        modules.extend(
            self.document
                .as_ref()
                .unwrap()
                .modules
                .iter()
                .map(String::as_str),
        );
        modules.push("");
        modules.sort_unstable();
        modules.dedup();
        let response = egui::Modal::new(egui::Id::new("filters")).show(ui.ctx(), |ui| {
            ui.set_width((ui.ctx().content_rect().width() - 84.0).min(600.0));
            ui.heading(tr(ui, "Filters"));
            egui::ScrollArea::vertical()
                .max_height(ui.ctx().content_rect().height() - 170.0)
                .show(ui, |ui| {
                    for (index, filter) in self.view.filters.iter_mut().enumerate() {
                        ui.push_id(index, |ui| filter_field(ui, index, filter, &modules));
                    }
                });
            ui.separator();
            ui.horizontal(|ui| {
                if primary(ui, tr(ui, "Done")).clicked() {
                    self.filters_open = false;
                }
                if ui.button(tr(ui, "Clear Filters")).clicked() {
                    self.view.filters = Default::default();
                    self.page = 0;
                    self.today_group = None;
                }
            });
        });
        if response.should_close() {
            self.filters_open = false;
        }
    }
}

fn display_date(ui: &Ui, date: NaiveDate) -> String {
    if !is_khmer(ui) {
        return date.format("%A, %B %-d, %Y").to_string();
    }
    format!(
        "{} {} {} {}",
        tr(ui, &date.format("%A").to_string()),
        date.day(),
        tr(ui, &date.format("%B").to_string()),
        date.year()
    )
}

fn mark(ui: &Ui, rect: Rect) {
    let center = rect.center();
    ui.painter().rect_filled(rect, 12, palette(ui).action);
    ui.painter().add(egui::Shape::line(
        vec![
            center + vec2(-10., 0.),
            center + vec2(-3., 7.),
            center + vec2(10., -7.),
        ],
        Stroke::new(3.5_f32, Color32::WHITE),
    ));
}

fn empty_illustration(ui: &Ui, rect: Rect) {
    let p = palette(ui);
    let painter = ui.painter();
    painter.circle_filled(rect.center(), 26., p.selected);
    let page = Rect::from_center_size(rect.center(), vec2(26., 32.));
    painter.rect(
        page,
        5,
        p.surface,
        Stroke::new(1.5_f32, p.link),
        StrokeKind::Inside,
    );
    for y in [-7., 0., 7.] {
        painter.line_segment(
            [
                rect.center() + vec2(-7., y),
                rect.center() + vec2(if y > 0. { 1. } else { 7. }, y),
            ],
            Stroke::new(2_f32, p.link),
        );
    }
}

fn metric(
    ui: &mut Ui,
    width: f32,
    index: usize,
    group: TodayGroup,
    count: usize,
    selected: bool,
) -> egui::Response {
    let p = palette(ui);
    let color = p.metrics[index];
    let label = tr(ui, group.label());
    let compact = width < 178.;
    let (rect, response) =
        ui.allocate_exact_size(vec2(width, if compact { 92. } else { 88. }), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::Button,
            ui.is_enabled(),
            selected,
            format!("{label} {count}"),
        )
    });
    let hot = response.hovered() || response.has_focus();
    let painter = ui.painter();
    let dark = ui.visuals().dark_mode;
    if !dark && index > 0 {
        painter.vline(
            rect.left(),
            rect.y_range().shrink(13.),
            Stroke::new(1.0_f32, p.edge),
        );
    }
    let tile = if dark {
        rect
    } else {
        rect.shrink2(vec2(3., 0.))
    };
    let fill = if selected {
        p.selected
    } else if hot {
        p.surface.lerp_to_gamma(p.selected, 0.45)
    } else {
        p.surface
    };
    let outline = if response.has_focus() {
        Stroke::new(2.5_f32, p.link)
    } else if selected || hot {
        Stroke::new(if selected { 2.0_f32 } else { 1. }, color)
    } else if dark {
        Stroke::new(1.0_f32, p.edge)
    } else {
        Stroke::NONE
    };
    painter.rect(
        tile,
        if dark { 15 } else { 8 },
        fill,
        outline,
        StrokeKind::Inside,
    );
    if selected {
        painter.rect_filled(
            Rect::from_center_size(tile.center_bottom() - vec2(0., 4.), vec2(32., 4.)),
            2,
            p.link,
        );
    }
    let origin = tile.min + vec2(if compact { 8. } else { 15. }, 8.);
    let center = tile.right_top() + vec2(if compact { -20. } else { -30. }, 24.);
    let count_text = count.to_string();
    let font_size = if compact && count_text.len() > 3 {
        19.
    } else {
        28.
    };
    painter.text(
        origin,
        Align2::LEFT_TOP,
        count_text,
        FontId::proportional(font_size),
        p.ink,
    );
    if dark {
        painter.circle_filled(center, 13., color.gamma_multiply(0.12));
    } else {
        let side = if compact { 26. } else { 34. };
        painter.rect_filled(
            Rect::from_center_size(center, vec2(side, side)),
            9,
            p.surface.lerp_to_gamma(color, 0.09),
        );
    }
    let stroke = Stroke::new(1.8_f32, color);
    match group {
        TodayGroup::Active => {
            painter.circle_stroke(center, 6., stroke);
            painter.circle_filled(center, 2.5, color);
        }
        TodayGroup::Overdue => {
            painter.line_segment([center - vec2(0., 7.), center + vec2(0., 1.)], stroke);
            painter.circle_filled(center + vec2(0., 5.), 1.5, color);
        }
        TodayGroup::BlockedOrWaiting => {
            for x in [-3., 3.] {
                painter.line_segment(
                    [center + vec2(x, -6.), center + vec2(x, 6.)],
                    Stroke::new(3_f32, color),
                );
            }
        }
        TodayGroup::DueToday => {
            painter.circle_stroke(center, 7., stroke);
            painter.add(egui::Shape::line(
                vec![center - vec2(0., 5.), center, center + vec2(4., 2.)],
                stroke,
            ));
        }
        TodayGroup::DeployingToday => {
            painter.arrow(center + vec2(-5., 5.), vec2(10., -10.), stroke);
        }
    }
    let label_galley = painter.layout(
        label.to_owned(),
        FontId::proportional(if compact { 13. } else { 15. }),
        p.ink,
        tile.width() - 16.,
    );
    painter.galley(
        egui::pos2(origin.x, rect.top() + if compact { 46. } else { 51. }),
        label_galley,
        p.ink,
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tr(
            ui,
            "Filter the ticket list. Counts show all of Today before column filters.",
        ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keyboard_can_select_and_clear_a_metric() {
        let ctx = Context::default();
        theme::configure(&ctx);
        ctx.set_theme(egui::Theme::Light);
        let mut selected = false;
        for (key, expected) in [
            (None, false),
            (Some(egui::Key::Enter), true),
            (Some(egui::Key::Space), false),
        ] {
            let events = key
                .into_iter()
                .map(|key| egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                })
                .collect();
            let _ = ctx.run(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        let button = metric(ui, 118., 1, TodayGroup::Overdue, 3, selected);
                        assert!(button.rect.width() >= 44. && button.rect.height() >= 44.);
                        if key.is_none() {
                            button.request_focus();
                        }
                        assert!(button.has_focus());
                        if button.clicked() {
                            selected = !selected;
                        }
                    });
                },
            );
            assert_eq!(selected, expected);
        }
    }
}
