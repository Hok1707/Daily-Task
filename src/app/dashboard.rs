use super::*;
use crate::{i18n::is_khmer, theme::{glass, palette, primary}};
use chrono::Datelike;
use egui::{Align, Align2, Frame, Layout, Rect, Sense, StrokeKind, containers::Sides, vec2};

impl Tracker {
    pub(super) fn header(&mut self, ui: &mut Ui, today: NaiveDate) {
        let compact = ui.available_width() < 820.0;
        let mut prefs = self.preferences;
        Sides::new().height(48.0).show(ui, |ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
            mark(ui, rect);
            ui.allocate_ui_with_layout(vec2(256.0, 44.0), Layout::top_down(Align::Min), |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(RichText::new(tr(ui, "Daily Work Tracker")).size(21.0).strong());
                ui.label(RichText::new(display_date(ui, today)).small().weak());
            });
        }, |ui| {
            if compact {
                ui.spacing_mut().button_padding.x = 8.0;
            }
            let switch_to = tr(ui, if prefs.dark { "Light" } else { "Dark" });
            if theme_button(ui, switch_to, prefs.dark, compact).clicked() {
                prefs.dark = !prefs.dark;
            }
            let khmer = crate::khmer::shape(crate::i18n::translate("Khmer"));
            ComboBox::from_id_salt("language")
                .width(92.0)
                .selected_text(if prefs.khmer { khmer } else { "English" })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut prefs.khmer, false, "English");
                    ui.selectable_value(&mut prefs.khmer, true, khmer);
                }).response.on_hover_text(tr(ui, "Language"));
            if self.document.is_some() && self.editor.is_none() && !self.vault_open {
                ui.separator();
                if !compact && self.vault.is_some() && ui.button(tr(ui, "Credential Vault")).clicked() {
                    self.vault_open = true;
                }
                ui.menu_button(tr(ui, if compact { "Tools" } else { "Files" }), |ui| {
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
        });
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
        let compact = ui.available_width() < 790.0;
        let mut view = self.view.view;
        let ((), (new_ticket, report)) = Sides::new().height(44.0).show(ui, |ui| {
            let views = [View::Today, View::All, View::Deployments];
            if compact {
                ComboBox::from_id_salt("view")
                    .width(190.0)
                    .selected_text(tr(ui, view.label()))
                    .show_ui(ui, |ui| {
                        for option in views {
                            ui.selectable_value(&mut view, option, tr(ui, option.label()));
                        }
                    });
            } else {
                glass(ui).inner_margin(4).corner_radius(14).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    for option in views {
                        let selected = view == option;
                        let label = RichText::new(tr(ui, option.label()));
                        let label = if selected { label.strong().color(palette(ui).link) } else { label };
                        if ui.selectable_label(selected, label).clicked() {
                            view = option;
                        }
                    }
                });
            }
        }, |ui| {
            let new_ticket = primary(ui, &format!("+  {}", tr(ui, "New Ticket"))).clicked();
            let report = self.view.view != View::All && ui.button(tr(ui, if compact {
                "Status Update"
            } else {
                "Copy Status Update"
            })).clicked();
            (new_ticket, report)
        });
        if self.view.view != view {
            self.view = ViewState::new(view);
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
            let tickets = &self.document.as_ref().unwrap().tickets;
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                let width = ((ui.available_width() - 4.0 * ui.spacing().item_spacing.x) / 5.0).floor();
                for (index, group) in TodayGroup::ALL.into_iter().enumerate() {
                    let count = group.count(tickets, today);
                    let selected = self.today_group == Some(group);
                    if metric(ui, width, index, group, count, selected).clicked() {
                        self.today_group = (!selected).then_some(group);
                    }
                }
            });
        }
        ui.add_space(4.0);
        let filter_count = self.view.filters.iter().filter(|f| {
            f.blank || f.value.is_some() || !f.min.is_empty() || !f.max.is_empty()
        }).count();
        let mut sort = None;
        let mut open = None;
        let mut show_all = false;
        let mut clear_group = false;
        let mut reset = false;
        Frame::new().fill(palette(ui).surface).corner_radius(16)
            .stroke(Stroke::new(1.0, palette(ui).edge)).inner_margin(14).show(ui, |ui| {
                ui.set_min_size(ui.available_size().max(vec2(0.0, 0.0)));
                let compact = ui.available_width() < 780.0;
                let mut controls = |ui: &mut Ui| {
                    self.preset_menu(ui);
                    let mut filters = tr(ui, "Filters").to_string();
                    if filter_count > 0 {
                        filters.push_str(&format!("  ({filter_count})"));
                    }
                    if ui.button(filters).clicked() {
                        self.filters_open = true;
                    }
                    if filter_count > 0 {
                        reset = ui.button(tr(ui, if compact { "Clear" } else { "Clear Filters" })).clicked();
                    }
                };
                // Presets can change the view. Resolve the matching rows after the controls run.
                let top = ui.available_rect_before_wrap();
                let controls_area = Rect::from_min_size(top.min, vec2(top.width(), 34.0));
                let used = ui.scope_builder(egui::UiBuilder::new().max_rect(controls_area)
                    .layout(Layout::right_to_left(Align::Center)), &mut controls).response.rect;
                if reset {
                    self.view.filters = Default::default();
                    self.today_group = None;
                }
                let doc = self.document.as_ref().unwrap();
                let rows = scoped_rows(&doc.tickets, &self.view, today, self.today_group);
                let heading = self.today_group.map(TodayGroup::label).unwrap_or(
                    if self.view.view == View::Deployments { "Next 7 days" } else { "Tickets" }
                );
                let left = Rect::from_min_max(top.min, egui::pos2(used.left()-8.0, controls_area.bottom()));
                let mut title = ui.new_child(egui::UiBuilder::new().max_rect(left).layout(Layout::left_to_right(Align::Center)));
                let label = format!("{}  ·  {}", tr(&title, heading), rows.len());
                title.add(egui::Label::new(RichText::new(label).size(17.0).strong()).truncate());
                if self.today_group.is_some() && !compact {
                    clear_group = title.small_button(tr(&title, "Show All Today")).clicked();
                }
                ui.separator();
                if rows.is_empty() {
                    let empty = doc.tickets.is_empty();
                    let headline = if empty { "No tickets yet" }
                        else if filter_count != 0 || self.today_group.is_some() { "No matching tickets" }
                        else if self.view.view == View::Deployments { "No deployments scheduled" }
                        else { "No tickets for today" };
                    ui.vertical_centered(|ui| {
                        ui.add_space(((ui.available_height() - 142.0) * 0.4).max(0.0));
                        if ui.available_height() > 124.0 {
                            let (rect, _) = ui.allocate_exact_size(vec2(60.0, 52.0), Sense::hover());
                            empty_illustration(ui, rect);
                        }
                        ui.label(RichText::new(tr(ui, headline)).size(18.0).strong());
                        if empty {
                            ui.label(RichText::new(tr(ui, "Start by adding an incident or a change.")).weak());
                        } else if self.view.view != View::All {
                            show_all = ui.button(tr(ui, "View all tickets")).clicked();
                        } else {
                            reset = ui.button(tr(ui, "Clear Filters")).clicked();
                        }
                    });
                } else {
                    (sort, open) = self.table(ui, &rows, today);
                }
            });
        if show_all {
            self.view = ViewState::new(View::All);
            self.today_group = None;
        }
        if reset {
            self.view.filters = Default::default();
        }
        if clear_group || reset {
            self.today_group = None;
            ui.ctx().request_repaint();
        }
        if let Some(column) = sort {
            self.view.descending = self.view.sort == column && !self.view.descending;
            self.view.sort = column;
        }
        if let Some((ticket, quick)) = open {
            self.start_editor(ticket, quick, quick);
        }
        if self.filters_open {
            self.filters(ui);
        }
    }

    fn filters(&mut self, ui: &Ui) {
        let mut modules: Vec<_> = self.document.as_ref().unwrap().tickets.iter()
            .map(|ticket| ticket.module.as_str()).collect();
        modules.push("");
        modules.sort_unstable();
        modules.dedup();
        let response = egui::Modal::new(egui::Id::new("filters")).show(ui.ctx(), |ui| {
            ui.set_width((ui.ctx().content_rect().width() - 84.0).min(600.0));
            ui.heading(tr(ui, "Filters"));
            egui::ScrollArea::vertical().max_height(ui.ctx().content_rect().height() - 170.0).show(ui, |ui| {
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
                    self.today_group = None;
                }
            });
        });
        if response.should_close() {
            self.filters_open = false;
        }
    }
}
