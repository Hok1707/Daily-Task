use super::*;
impl Tracker {
    pub(super) fn table(
        &self,
        ui: &mut Ui,
        rows: &[&Ticket],
        today: NaiveDate,
    ) -> (Option<usize>, Option<(Ticket, bool)>) {
        let deployments = self.view.view == View::Deployments;
        let mut sort = None;
        let mut open = None;
        egui::Frame::new()
            .fill(ui.visuals().window_fill)
            .corner_radius(14)
            .inner_margin(8)
            .show(ui, |ui| {
                let condensed = ui.available_width() < 970.;
                egui::ScrollArea::horizontal().show(ui, |ui| {
                    let widths = [
                        108.0,
                        if condensed { 171. } else { 213. },
                        108.0,
                        105.0,
                        108.0,
                        125.0,
                        170.0,
                        96.0,
                        82.0,
                        180.0,
                    ];
                    let mut table = TableBuilder::new(ui)
                        .striped(true)
                        .auto_shrink([false, false])
                        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                        .id_salt((
                            "tickets",
                            deployments,
                            self.preferences.khmer,
                            self.page,
                            condensed,
                        ))
                        .column(Column::exact(118.0));
                    if deployments {
                        table = table.column(Column::initial(280.0).resizable(true).clip(true));
                    }
                    for width in widths {
                        table = table.column(
                            Column::initial(width)
                                .at_least(65.0)
                                .resizable(true)
                                .clip(true),
                        );
                    }
                    table
                        .header(37.0, |mut header| {
                            header.col(|ui| {
                                ui.strong(tr(ui, "Actions"));
                            });
                            if deployments {
                                header.col(|ui| {
                                    ui.strong(tr(ui, "Readiness"));
                                });
                            }
                            for (column, title) in COLUMNS.iter().enumerate() {
                                header.col(|ui| {
                                    let active = self.view.sort == column;
                                    let name = tr(ui, title);
                                    let caption = if active {
                                        RichText::new(format!("    {name}"))
                                            .color(theme::palette(ui).link)
                                    } else {
                                        RichText::new(name)
                                    };
                                    let button = ui.add(
                                        egui::Button::new(caption.strong())
                                            .frame_when_inactive(false)
                                            .truncate(),
                                    );
                                    if active {
                                        let direction = if self.view.descending {
                                            "Descending"
                                        } else {
                                            "Ascending"
                                        };
                                        let label = format!("{name}, {}", tr(ui, direction));
                                        button.widget_info(|| {
                                            egui::WidgetInfo::labeled(
                                                egui::WidgetType::Button,
                                                ui.is_enabled(),
                                                &label,
                                            )
                                        });
                                        let c = button.rect.left_center() + egui::vec2(14., 0.);
                                        let y = if self.view.descending { 3. } else { -3. };
                                        ui.painter().add(egui::Shape::convex_polygon(
                                            vec![
                                                c + egui::vec2(-4., -y),
                                                c + egui::vec2(4., -y),
                                                c + egui::vec2(0., y),
                                            ],
                                            theme::palette(ui).link,
                                            egui::Stroke::NONE,
                                        ));
                                        button.clone().on_hover_text(label);
                                    }
                                    if button.clicked() {
                                        sort = Some(column);
                                    }
                                });
                            }
                        })
                        .body(|body| {
                            body.rows(40.0, rows.len(), |mut row| {
                                let ticket = rows[row.index()];
                                row.col(|ui| {
                                    let update = ui.add(
                                        egui::Button::new(
                                            RichText::new(tr(ui, "Quick Update"))
                                                .color(theme::palette(ui).link),
                                        )
                                        .frame_when_inactive(false),
                                    );
                                    update.widget_info(|| {
                                        egui::WidgetInfo::labeled(
                                            egui::WidgetType::Button,
                                            ui.is_enabled(),
                                            format!("{} {}", tr(ui, "Quick Update"), ticket.id),
                                        )
                                    });
                                    if update.clicked() {
                                        open = Some((ticket.clone(), true));
                                    }
                                });
                                if deployments {
                                    row.col(|ui| {
                                        let text = readiness(ui, &ticket.details);
                                        ui.add(egui::Label::new(&text).truncate())
                                            .on_hover_text(&text);
                                    });
                                }
                                for (column, text) in cells(ticket).iter().enumerate() {
                                    row.col(|ui| match column {
                                        0 => {
                                            if ui
                                                .add(
                                                    egui::Button::new(
                                                        RichText::new(text)
                                                            .underline()
                                                            .color(theme::palette(ui).link),
                                                    )
                                                    .frame_when_inactive(false)
                                                    .truncate(),
                                                )
                                                .on_hover_text(text)
                                                .clicked()
                                            {
                                                open = Some((ticket.clone(), false));
                                            }
                                        }
                                        2 | 8 => {
                                            ui.label(tr(ui, text));
                                        }
                                        5 if ticket.progress < 100
                                            && ticket.due.is_some_and(|d| d < today) =>
                                        {
                                            let label = format!("{} {text}", tr(ui, "Overdue"));
                                            let due = ui.colored_label(
                                                ui.visuals().error_fg_color,
                                                format!("!  {text}"),
                                            );
                                            due.widget_info(|| {
                                                egui::WidgetInfo::labeled(
                                                    egui::WidgetType::Label,
                                                    ui.is_enabled(),
                                                    &label,
                                                )
                                            });
                                            due.on_hover_text(label);
                                        }
                                        7 => {
                                            ui.add(
                                                egui::ProgressBar::new(
                                                    f32::from(ticket.progress) / 100.0,
                                                )
                                                .desired_width(ui.available_width())
                                                .desired_height(24.)
                                                .corner_radius(6)
                                                .text(text),
                                            );
                                        }
                                        _ => {
                                            ui.add(egui::Label::new(text).truncate())
                                                .on_hover_text(text);
                                        }
                                    });
                                }
                            })
                        });
                });
            });
        (sort, open)
    }

    pub(super) fn preset_menu(&mut self, ui: &mut Ui) {
        ui.menu_button(tr(ui, "Saved Filters"), |ui| {
            ui.label(tr(ui, "Name for new or renamed filter"));
            ui.text_edit_singleline(&mut self.preset_name);
            let presets = self.document.as_ref().unwrap().presets.clone();
            let mut replacement = None;
            let name = self.preset_name.trim();
            if ui.button(tr(ui, "Save Current View")).clicked() {
                if name.is_empty()
                    || presets
                        .iter()
                        .any(|p| p.name.to_lowercase() == name.to_lowercase())
                {
                    self.notice = Some((true, "Enter a unique saved filter name.".into()));
                } else {
                    let mut updated = presets.clone();
                    updated.push(Preset {
                        name: name.into(),
                        state: self.view.clone(),
                    });
                    replacement = Some(updated);
                }
            }
            for (index, preset) in presets.iter().enumerate() {
                ui.push_id(index, |ui| {
                    ui.menu_button(&preset.name, |ui| {
                        if ui.button(tr(ui, "Apply")).clicked() {
                            self.view = preset.state.clone();
                            self.page = 0;
                            self.today_group = None;
                            ui.close();
                        }
                        if ui.button(tr(ui, "Replace with Current View")).clicked() {
                            let mut updated = presets.clone();
                            updated[index].state = self.view.clone();
                            replacement = Some(updated);
                        }
                        if ui.button(tr(ui, "Rename to Entered Name")).clicked() {
                            if name.is_empty()
                                || presets.iter().enumerate().any(|(other, p)| {
                                    other != index && p.name.to_lowercase() == name.to_lowercase()
                                })
                            {
                                self.notice =
                                    Some((true, "Enter a unique saved filter name.".into()));
                            } else {
                                let mut updated = presets.clone();
                                updated[index].name = name.into();
                                replacement = Some(updated);
                            }
                        }
                        if ui.button(tr(ui, "Delete")).clicked() {
                            let mut updated = presets.clone();
                            updated.remove(index);
                            replacement = Some(updated);
                        }
                    })
                });
            }
            if let Some(presets) = replacement {
                let mut doc = self.document.as_ref().unwrap().clone();
                doc.presets = presets;
                let result = self.save(doc);
                self.report(result, "Saved filters updated.");
                ui.close();
            }
        });
    }
}
pub(super) fn readiness(ui: &Ui, details: &Details) -> String {
    let Details::Change { checklist, .. } = details else {
        return String::new();
    };
    let remaining: Vec<_> = CHECKLIST
        .into_iter()
        .zip(checklist)
        .filter(|(_, step)| **step == Step::Pending)
        .map(|(name, _)| tr(ui, name))
        .collect();
    if remaining.is_empty() {
        tr(ui, "Ready").into()
    } else {
        format!("{}: {}", tr(ui, "Pending"), remaining.join(", "))
    }
}

pub(super) fn filter_field(ui: &mut Ui, index: usize, filter: &mut Filter, modules: &[&str]) {
    let name = COLUMNS[index];
    match index {
        2 | 3 | 8 => {
            let options = match index {
                2 => &["Incident", "Change"][..],
                3 => modules,
                _ => &["None", "Blocked", "Waiting"][..],
            };
            let selected = match filter.value.as_deref() {
                Some("") => tr(ui, "(Blank)"),
                Some(value) if index != 3 => tr(ui, value),
                Some(value) => value,
                None => tr(ui, "Any"),
            };
            ComboBox::from_label(tr(ui, name))
                .selected_text(selected)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut filter.value, None, tr(ui, "Any"));
                    for option in options {
                        ui.selectable_value(
                            &mut filter.value,
                            Some((*option).to_owned()),
                            if option.is_empty() {
                                tr(ui, "(Blank)")
                            } else if index == 3 {
                                option
                            } else {
                                tr(ui, option)
                            },
                        );
                    }
                });
        }
        4..=7 => {
            ui.horizontal_wrapped(|ui| {
                ui.label(tr(ui, name));
                if index == 5 || index == 6 {
                    ui.checkbox(&mut filter.blank, tr(ui, "Blank only"));
                }
                let hint = if index == 7 { "0–100" } else { "YYYY-MM-DD" };
                ui.add_enabled_ui(!filter.blank, |ui| {
                    for (value, bound) in [(&mut filter.min, "From"), (&mut filter.max, "To")] {
                        let label = ui.label(tr(ui, bound));
                        ui.add(
                            egui::TextEdit::singleline(value)
                                .hint_text(hint)
                                .desired_width(98.0),
                        )
                        .labelled_by(label.id);
                    }
                });
            });
        }
        _ => text_field(ui, name, &mut filter.min),
    }
}
