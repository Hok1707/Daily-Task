use crate::{
    export::write_csv,
    model::{CHECKLIST, Details, Flag, Step, Ticket},
    status_update::build_status_update,
    store::{Document, Result, Store, write_atomic},
    vault::{self, VaultScreen},
    views::{COLUMNS, Filter, Preset, TodayGroup, View, ViewState, cells, scoped_rows},
};
use chrono::{Local, NaiveDate};
use eframe::egui::{self, Color32, ComboBox, Context, FontId, RichText, Stroke, TextStyle, Ui};
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};
use egui_extras::{Column, DatePickerButton, TableBuilder};
use rfd::FileDialog;
use std::path::PathBuf;

const INK: Color32 = Color32::from_rgb(15, 23, 42);
const MUTED: Color32 = Color32::from_rgb(71, 85, 105);
const CANVAS: Color32 = Color32::from_rgb(237, 240, 253);
const SURFACE: Color32 = Color32::WHITE;
const STRIPE: Color32 = Color32::from_rgb(241, 244, 252);
const BORDER: Color32 = Color32::from_rgb(108, 127, 146);
const ACCENT: Color32 = Color32::from_rgb(61, 59, 138);
const SELECTED: Color32 = Color32::from_rgb(224, 228, 255);
const ERROR: Color32 = Color32::from_rgb(153, 27, 27);
const WARNING: Color32 = Color32::from_rgb(133, 66, 14);

fn paint_backdrop(ui: &Ui) {
    let rect = ui.clip_rect();
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), Color32::from_rgb(216, 226, 255));
    mesh.colored_vertex(rect.right_top(), Color32::from_rgb(237, 224, 249));
    mesh.colored_vertex(rect.right_bottom(), Color32::from_rgb(217, 236, 249));
    mesh.colored_vertex(rect.left_bottom(), CANVAS);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(mesh));
}

fn glass_frame() -> egui::Frame {
    egui::Frame::new()
        .inner_margin(12)
        .corner_radius(18)
        .fill(Color32::from_white_alpha(176))
        .stroke(Stroke::new(1.0_f32, Color32::from_white_alpha(235)))
        .shadow(egui::epaint::Shadow {
            offset: [0, 3],
            blur: 12,
            spread: 0,
            color: Color32::from_rgba_unmultiplied(39, 48, 100, 32),
        })
}

fn apply_theme(context: &Context) {
    context.set_theme(egui::Theme::Light);
    context.style_mut(|style| {
        for (text, size) in [
            (TextStyle::Heading, 23.0),
            (TextStyle::Body, 15.0),
            (TextStyle::Button, 14.0),
            (TextStyle::Small, 13.0),
        ] {
            style.text_styles.insert(text, FontId::proportional(size));
        }
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.interact_size.y = 28.0;
        let visuals = &mut style.visuals;
        visuals.override_text_color = Some(INK);
        visuals.weak_text_color = Some(MUTED);
        visuals.panel_fill = CANVAS;
        visuals.window_fill = SURFACE;
        visuals.window_stroke = Stroke::new(1.0_f32, BORDER);
        visuals.window_corner_radius = 16.into();
        visuals.menu_corner_radius = 12.into();
        visuals.faint_bg_color = STRIPE;
        visuals.extreme_bg_color = STRIPE;
        visuals.text_edit_bg_color = Some(SURFACE);
        visuals.hyperlink_color = ACCENT;
        visuals.error_fg_color = ERROR;
        visuals.warn_fg_color = WARNING;
        visuals.selection.bg_fill = SELECTED;
        visuals.selection.stroke = Stroke::new(1.5_f32, ACCENT);
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
        for (widget, fill, outline) in [
            (&mut visuals.widgets.inactive, SURFACE, BORDER),
            (&mut visuals.widgets.hovered, STRIPE, ACCENT),
            (&mut visuals.widgets.active, SELECTED, ACCENT),
            (&mut visuals.widgets.open, SELECTED, ACCENT),
        ] {
            widget.bg_fill = fill;
            widget.weak_bg_fill = fill;
            widget.bg_stroke = Stroke::new(widget.bg_stroke.width.max(1.0), outline);
            widget.corner_radius = 9.into();
        }
    });
}

struct Editor {
    ticket: Ticket,
    quick: bool,
    editing: bool,
    preview: bool,
    expanded_note: Option<&'static str>,
    markdown_cache: CommonMarkCache,
    change_type: Option<bool>,
    error: String,
}

enum FileAction {
    Export(PathBuf),
    Backup(PathBuf),
    Restore(PathBuf, Document),
}

pub struct Tracker {
    store: Option<Store>,
    document: Option<Document>,
    view: ViewState,
    today_group: Option<TodayGroup>,
    filters_open: bool,
    preset_name: String,
    editor: Option<Editor>,
    status_draft: Option<String>,
    file_action: Option<FileAction>,
    notice: Option<(bool, String)>,
    vault: Option<VaultScreen>,
    vault_open: bool,
}

impl Tracker {
    pub fn new(context: &eframe::CreationContext<'_>) -> Self {
        apply_theme(&context.egui_ctx);
        let mut app = Self {
            store: None,
            document: None,
            view: ViewState::new(View::Today),
            today_group: None,
            filters_open: false,
            preset_name: String::new(),
            editor: None,
            status_draft: None,
            file_action: None,
            notice: None,
            vault: None,
            vault_open: false,
        };
        let directory = data_dir().and_then(|dir| {
            let store = Store::open(&dir)?;
            app.vault = Some(VaultScreen::new(dir.join(vault::FILE_NAME)));
            Ok::<_, Box<dyn std::error::Error>>(store)
        });
        match directory {
            Ok(store) => {
                match store.load() {
                    Ok(document) => app.document = Some(document),
                    Err(error) => {
                        app.notice = Some((
                            true,
                            format!(
                                "Could not load tracker data. Choose a backup to recover. {error}"
                            ),
                        ))
                    }
                }
                app.store = Some(store);
            }
            Err(error) => app.notice = Some((true, error.to_string())),
        }
        app
    }

    fn save(&mut self, document: Document) -> Result<()> {
        self.store
            .as_ref()
            .ok_or("The data folder is unavailable.")?
            .save(&document)?;
        self.document = Some(document);
        Ok(())
    }

    fn report(&mut self, result: Result<()>, success: &str) {
        self.notice = Some(match result {
            Ok(()) => (false, success.into()),
            Err(error) => (true, error.to_string()),
        });
    }

    fn start_editor(&mut self, ticket: Ticket, quick: bool, editing: bool) {
        self.editor = Some(Editor {
            ticket,
            quick,
            editing,
            preview: false,
            expanded_note: None,
            markdown_cache: CommonMarkCache::default(),
            change_type: None,
            error: String::new(),
        });
    }

    fn save_ticket(&mut self, mut ticket: Ticket) -> Result<()> {
        let mut document = self
            .document
            .as_ref()
            .ok_or("No tracker data is loaded.")?
            .clone();
        ticket.id = ticket.id.trim().to_owned();
        ticket.module = ticket.module.trim().to_owned();
        if ticket.progress == 100 {
            ticket.flag = Flag::None;
        }
        ticket.validate(&document.tickets)?;
        if let Some(existing) = document
            .tickets
            .iter_mut()
            .find(|old| old.key == ticket.key)
        {
            *existing = ticket;
        } else {
            document.next_ticket_key = document
                .next_ticket_key
                .checked_add(1)
                .ok_or("No more ticket keys are available.")?;
            document.tickets.push(ticket);
        }
        self.save(document)
    }

    fn choose_restore(&mut self) {
        let Some(store) = &self.store else {
            return;
        };
        if let Some(path) = FileDialog::new()
            .add_filter("JSON backup", &["json"])
            .pick_file()
        {
            match store.read_backup(&path) {
                Ok(document) => self.file_action = Some(FileAction::Restore(path, document)),
                Err(error) => self.notice = Some((true, format!("Cannot open backup. {error}"))),
            }
        }
    }

    fn file_dialog(&mut self, context: &Context, today: NaiveDate) {
        let Some(action) = self.file_action.take() else {
            return;
        };
        let (verb, path) = match &action {
            FileAction::Export(path) | FileAction::Backup(path) => ("Replace file", path),
            FileAction::Restore(path, _) => ("Restore data", path),
        };
        let mut confirmed = false;
        let mut cancel = context.input(|i| i.key_pressed(egui::Key::Escape));
        egui::Modal::new(egui::Id::new("file_confirmation")).show(context, |ui| {
            ui.heading(verb);
            ui.label(path.display().to_string());
            ui.label(if matches!(action, FileAction::Restore(..)) {
                "This replaces your current tickets and saved filters. A recovery copy is saved first."
            } else { "The selected file already exists." });
            ui.horizontal(|ui| {
                confirmed = ui.button(verb).clicked();
                cancel |= ui.button("Cancel").clicked();
            });
        });
        if confirmed {
            self.run_file_action(action, today);
        } else if !cancel {
            self.file_action = Some(action);
        }
    }

    fn run_file_action(&mut self, action: FileAction, today: NaiveDate) {
        let Some(store) = &self.store else {
            return;
        };
        match action {
            FileAction::Export(path) => {
                let result = store.check_target(&path).and_then(|()| {
                    let doc = self.document.as_ref().ok_or("No tracker data is loaded.")?;
                    let rows = scoped_rows(&doc.tickets, &self.view, today, self.today_group);
                    write_atomic(&path, |file| write_csv(file, &rows))
                });
                self.report(result, "CSV exported.");
            }
            FileAction::Backup(path) => {
                let result = store.backup(&path);
                self.report(result, "Backup saved.");
            }
            FileAction::Restore(_, document) => {
                let result = store.restore(&document);
                if result.is_ok() {
                    self.document = Some(document);
                    self.view = ViewState::new(View::Today);
                    self.today_group = None;
                    self.preset_name.clear();
                }
                self.report(result, "Backup restored.");
            }
        }
    }

    fn choose_output(&mut self, export: bool, today: NaiveDate) {
        let (extension, name) = if export {
            ("csv", "tickets.csv")
        } else {
            ("json", "work-tracker-backup.json")
        };
        if let Some(path) = FileDialog::new()
            .add_filter(extension, &[extension])
            .set_file_name(name)
            .save_file()
        {
            let exists = path.exists();
            let action = if export {
                FileAction::Export(path)
            } else {
                FileAction::Backup(path)
            };
            if exists {
                self.file_action = Some(action);
            } else {
                self.run_file_action(action, today);
            }
        }
    }

    fn toolbar(&mut self, ui: &mut Ui, today: NaiveDate) {
        ui.horizontal_wrapped(|ui| {
            for view in [View::Today, View::All, View::Deployments] {
                if ui
                    .selectable_label(self.view.view == view, view.label())
                    .clicked()
                    && self.view.view != view
                {
                    self.view = ViewState::new(view);
                    self.today_group = None;
                }
            }
        });
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            let doc = self.document.as_ref().unwrap();
            if ui
                .add(
                    egui::Button::new(RichText::new("New Ticket").strong().color(SURFACE))
                        .fill(ACCENT)
                        .corner_radius(14),
                )
                .clicked()
            {
                self.start_editor(Ticket::new(doc.next_ticket_key, today), false, true);
            }
            if ui.button("Filters").clicked() {
                self.filters_open = !self.filters_open;
            }
            if ui.button("Clear Filters").clicked() {
                self.view.filters = Default::default();
                self.today_group = None;
            }
            if self.view.view != View::All && ui.button("Copy Status Update").clicked() {
                self.status_draft = Some(build_status_update(
                    &self.document.as_ref().unwrap().tickets,
                    today,
                ));
            }
            ui.menu_button("Files", |ui| {
                if ui.button("Export CSV").clicked() {
                    ui.close();
                    self.choose_output(true, today);
                }
                if ui.button("Back Up Data").clicked() {
                    ui.close();
                    self.choose_output(false, today);
                }
                if ui.button("Restore Data").clicked() {
                    ui.close();
                    self.choose_restore();
                }
            });
            self.preset_menu(ui);
            if self.vault.is_some() && ui.button("Credential Vault").clicked() {
                self.vault_open = true;
            }
        });
    }

    fn dashboard(&mut self, ui: &mut Ui, today: NaiveDate) {
        glass_frame().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            self.toolbar(ui, today);
        });
        if self.view.view == View::Today {
            let tickets = &self.document.as_ref().unwrap().tickets;
            ui.horizontal_wrapped(|ui| {
                for group in TodayGroup::ALL {
                    let count = group.count(tickets, today);
                    let selected = self.today_group == Some(group);
                    let color = if group == TodayGroup::Overdue && count > 0 { ERROR } else { INK };
                    let text = RichText::new(format!("{}\n{count}", group.label())).strong().color(color);
                    let card = egui::Button::selectable(selected, text)
                        .min_size(egui::vec2(146.0, 55.0))
                        .corner_radius(14);
                    if ui.add(card).on_hover_text("Filter the ticket list. Counts show all of Today before column filters.").clicked() {
                        self.today_group = if selected { None } else { Some(group) };
                    }
                }
            });
        }
        if self.filters_open {
            let mut modules: Vec<_> = self
                .document
                .as_ref()
                .unwrap()
                .tickets
                .iter()
                .map(|ticket| ticket.module.as_str())
                .collect();
            modules.push("");
            modules.sort_unstable();
            modules.dedup();
            glass_frame().show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .max_height(200.0)
                    .show(ui, |ui| {
                        for (index, filter) in self.view.filters.iter_mut().enumerate() {
                            ui.push_id(index, |ui| filter_field(ui, index, filter, &modules));
                        }
                    });
            });
        }
        let doc = self.document.as_ref().unwrap();
        let rows = scoped_rows(&doc.tickets, &self.view, today, self.today_group);
        let ticket_label = if rows.len() == 1 { "ticket" } else { "tickets" };
        let mut clear_group = false;
        ui.horizontal_wrapped(|ui| {
            let section = self
                .today_group
                .map_or_else(|| self.view.view.label(), TodayGroup::label);
            ui.label(
                RichText::new(format!("{section} · {} {ticket_label}", rows.len()))
                    .small()
                    .weak(),
            );
            if self.today_group.is_some() {
                clear_group = ui.button("Show All Today").clicked();
            }
        });
        if clear_group {
            self.today_group = None;
            ui.ctx().request_repaint();
        }
        if rows.is_empty() {
            ui.label(if doc.tickets.is_empty() {
                "Create a ticket to get started."
            } else {
                "No tickets match this view. Try clearing the filters or choosing All Tickets."
            });
            return;
        }
        let deployments = self.view.view == View::Deployments;
        let mut sort = None;
        let mut open = None;
        egui::Frame::new()
            .fill(SURFACE)
            .corner_radius(14)
            .inner_margin(8)
            .show(ui, |ui| {
                egui::ScrollArea::horizontal().show(ui, |ui| {
                    let widths = [
                        112.0, 225.0, 108.0, 105.0, 108.0, 108.0, 144.0, 96.0, 82.0, 180.0,
                    ];
                    let mut table = TableBuilder::new(ui)
                        .striped(true)
                        .auto_shrink([false, false])
                        .column(Column::exact(110.0));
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
                        .header(30.0, |mut header| {
                            header.col(|ui| {
                                ui.strong("Actions");
                            });
                            if deployments {
                                header.col(|ui| {
                                    ui.strong("Readiness");
                                });
                            }
                            for (column, title) in COLUMNS.iter().enumerate() {
                                header.col(|ui| {
                                    let suffix = if self.view.sort != column {
                                        ""
                                    } else if self.view.descending {
                                        " ↓"
                                    } else {
                                        " ↑"
                                    };
                                    if ui.button(format!("{title}{suffix}")).clicked() {
                                        sort = Some(column);
                                    }
                                });
                            }
                        })
                        .body(|body| {
                            body.rows(32.0, rows.len(), |mut row| {
                                let ticket = rows[row.index()];
                                row.col(|ui| {
                                    if ui.button("Quick Update").clicked() {
                                        open = Some((ticket.clone(), true));
                                    }
                                });
                                if deployments {
                                    row.col(|ui| {
                                        let text = ticket.details.readiness();
                                        ui.add(egui::Label::new(&text).truncate())
                                            .on_hover_text(&text);
                                    });
                                }
                                for (column, text) in cells(ticket).iter().enumerate() {
                                    row.col(|ui| match column {
                                        0 => {
                                            if ui
                                                .link(RichText::new(text).strong())
                                                .on_hover_text(text)
                                                .clicked()
                                            {
                                                open = Some((ticket.clone(), false));
                                            }
                                        }
                                        7 => {
                                            ui.add(
                                                egui::ProgressBar::new(
                                                    f32::from(ticket.progress) / 100.0,
                                                )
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
        if let Some(column) = sort {
            self.view.descending = self.view.sort == column && !self.view.descending;
            self.view.sort = column;
        }
        if let Some((ticket, quick)) = open {
            self.start_editor(ticket, quick, quick);
        }
    }

    fn preset_menu(&mut self, ui: &mut Ui) {
        ui.menu_button("Saved Filters", |ui| {
            ui.label("Name for new or renamed filter");
            ui.text_edit_singleline(&mut self.preset_name);
            let presets = self.document.as_ref().unwrap().presets.clone();
            let mut replacement = None;
            let name = self.preset_name.trim();
            if ui.button("Save Current View").clicked() {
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
                        if ui.button("Apply").clicked() {
                            self.view = preset.state.clone();
                            self.today_group = None;
                            ui.close();
                        }
                        if ui.button("Replace with Current View").clicked() {
                            let mut updated = presets.clone();
                            updated[index].state = self.view.clone();
                            replacement = Some(updated);
                        }
                        if ui.button("Rename to Entered Name").clicked() {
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
                        if ui.button("Delete").clicked() {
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

    fn editor(&mut self, ui: &mut Ui) {
        let Some(mut editor) = self.editor.take() else {
            return;
        };
        let mut close = false;
        let mut save = false;
        ui.heading(if editor.quick {
            format!("Quick Update · {}", editor.ticket.id)
        } else if editor.ticket.id.is_empty() {
            "New Ticket".into()
        } else {
            editor.ticket.id.clone()
        });
        ui.horizontal(|ui| {
            if editor.editing {
                save = ui.button("Save").clicked();
                if !editor.quick {
                    ui.selectable_value(&mut editor.preview, false, "Write");
                    ui.selectable_value(&mut editor.preview, true, "Preview");
                }
            } else if ui.button("Edit").clicked() {
                editor.editing = true;
            }
            close = ui
                .button(if editor.editing { "Cancel" } else { "Back" })
                .clicked();
        });
        if !editor.error.is_empty() {
            ui.colored_label(ui.visuals().error_fg_color, &editor.error);
        }
        egui::ScrollArea::vertical()
            .id_salt((editor.ticket.key, editor.editing, editor.preview))
            .show(ui, |ui| {
                if editor.editing && !editor.preview {
                    if !editor.quick {
                        ui.label(
                            RichText::new("Markdown is supported in descriptions and notes.")
                                .small()
                                .weak(),
                        );
                    }
                    ticket_fields(ui, &mut editor);
                } else {
                    ticket_preview(ui, &editor.ticket, &mut editor.markdown_cache);
                }
            });
        if let Some(change) = editor.change_type {
            let mut cancel = false;
            egui::Modal::new(egui::Id::new("ticket_type")).show(ui.ctx(), |ui| {
                ui.heading("Change ticket type?");
                ui.label("The notes and checklist specific to the current type will be cleared. Business Flow will be kept.");
                ui.horizontal(|ui| {
                    if ui.button("Change Type").clicked() {
                        editor.ticket.details = Details::new(change);
                        cancel = true;
                    }
                    cancel |= ui.button("Cancel").clicked();
                });
            });
            if cancel {
                editor.change_type = None;
            }
        }
        if save {
            match self.save_ticket(editor.ticket.clone()) {
                Ok(()) => {
                    self.notice = Some((false, "Ticket saved.".into()));
                    close = true;
                }
                Err(error) => editor.error = error.to_string(),
            }
        }
        if !close {
            self.editor = Some(editor);
        }
    }

    fn status_dialog(&mut self, context: &Context) {
        let Some(draft) = &mut self.status_draft else {
            return;
        };
        let mut close = context.input(|i| i.key_pressed(egui::Key::Escape));
        egui::Modal::new(egui::Id::new("status_update")).show(context, |ui| {
            ui.heading("Status Update");
            let label = ui.label("Review and edit before copying.");
            egui::ScrollArea::vertical()
                .max_height(context.content_rect().height() * 0.55)
                .show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(draft)
                            .desired_rows(8)
                            .desired_width(490.0),
                    )
                    .labelled_by(label.id);
                });
            ui.horizontal(|ui| {
                if ui.button("Copy").clicked() {
                    context.copy_text(draft.clone());
                    self.notice = Some((false, "Status update copied.".into()));
                    close = true;
                }
                close |= ui.button("Close").clicked();
            });
        });
        if close {
            self.status_draft = None;
        }
    }
}

impl eframe::App for Tracker {
    fn update(&mut self, context: &Context, _frame: &mut eframe::Frame) {
        let today = Local::now().date_naive();
        context.request_repaint_after(std::time::Duration::from_secs(30));
        if self.vault_open
            && let Some(vault) = &mut self.vault
        {
            let mut back = false;
            egui::CentralPanel::default().show(context, |ui| {
                paint_backdrop(ui);
                back = ui.button("Back to Tickets").clicked();
                if !back {
                    vault.show(ui);
                }
            });
            if back {
                vault.lock();
                self.vault_open = false;
                context.request_repaint();
            }
            return;
        }
        let side_editor = self.editor.as_ref().is_some_and(|editor| editor.quick)
            && context.content_rect().width() >= 1000.0;
        if side_editor {
            egui::SidePanel::right("quick_update")
                .exact_width(320.0)
                .frame(egui::Frame::side_top_panel(&context.style()).fill(SURFACE))
                .show(context, |ui| self.editor(ui));
        }
        egui::CentralPanel::default().show(context, |ui| {
            paint_backdrop(ui);
            if let Some((error, message)) = &self.notice {
                let mut dismiss = false;
                ui.horizontal_wrapped(|ui| {
                    if *error {
                        ui.colored_label(ui.visuals().error_fg_color, message);
                    } else {
                        ui.label(message);
                    }
                    dismiss = ui.button("Dismiss").clicked();
                });
                if dismiss {
                    self.notice = None;
                }
            }
            if self.document.is_none() {
                ui.heading("Tracker data unavailable");
                if self.store.is_some() {
                    if ui.button("Restore Data").clicked() {
                        self.choose_restore();
                    }
                    if ui.button("Credential Vault").clicked() {
                        self.vault_open = true;
                    }
                }
            } else if self.editor.is_some() && !side_editor {
                self.editor(ui);
            } else {
                ui.add_enabled_ui(self.editor.is_none(), |ui| self.dashboard(ui, today));
            }
        });
        self.file_dialog(context, today);
        self.status_dialog(context);
    }
}

fn data_dir() -> Result<PathBuf> {
    #[cfg(windows)]
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(not(windows))]
    let base =
        std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local").join("share"));
    Ok(base
        .ok_or("The user data directory is unavailable.")?
        .join("DailyWorkTracker"))
}

fn text_field(ui: &mut Ui, label: &str, value: &mut String) {
    let caption = ui.label(label);
    ui.add(egui::TextEdit::singleline(value).desired_width(560.0))
        .labelled_by(caption.id);
}

fn note_field(
    ui: &mut Ui,
    label: &'static str,
    value: &mut String,
    expanded: &mut Option<&'static str>,
) {
    let edit_id = ui.make_persistent_id((label, "expanded_note"));
    let caption = ui
        .horizontal(|ui| {
            let caption = ui.label(label);
            if ui.button(format!("Expand {label}")).clicked() {
                *expanded = Some(label);
                ui.memory_mut(|memory| memory.request_focus(edit_id));
            }
            caption
        })
        .inner;
    let width = ui.available_width().min(920.0);
    ui.add(
        egui::TextEdit::multiline(value)
            .desired_rows(5)
            .desired_width(width),
    )
    .labelled_by(caption.id);

    if *expanded != Some(label) {
        return;
    }

    let window = ui.ctx().content_rect();
    let width = (window.width() - 80.0).clamp(240.0, 1120.0);
    let height = (window.height() - 160.0).max(180.0);
    let mut done = false;
    egui::Modal::new(edit_id.with("modal")).show(ui.ctx(), |ui| {
        ui.set_max_width(width);
        let heading = ui.heading(label);
        ui.horizontal_wrapped(|ui| {
            done = ui.button("Done").clicked();
            if ui
                .button("Code Block")
                .on_hover_text("Wrap the entire note in a Markdown code fence")
                .clicked()
            {
                *value = fenced_code_block(value);
            }
        });
        egui::ScrollArea::vertical()
            .max_height(height)
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(value)
                        .id(edit_id)
                        .code_editor()
                        .desired_width(width)
                        .desired_rows(
                            ((height - 12.0) / ui.text_style_height(&TextStyle::Monospace)).max(5.0)
                                as usize,
                        ),
                )
                .labelled_by(heading.id);
            });
    });
    if done || ui.input(|input| input.key_pressed(egui::Key::Escape)) {
        *expanded = None;
    }
}

fn fenced_code_block(text: &str) -> String {
    let longest_run = text
        .split(|character| character != '~')
        .map(str::len)
        .max()
        .unwrap_or(0);
    let fence = "~".repeat(3.max(longest_run + 1));
    let trailing_newline = if text.ends_with('\n') { "" } else { "\n" };
    format!("{fence}\n{text}{trailing_newline}{fence}")
}

fn optional_date(ui: &mut Ui, label: &str, value: &mut Option<NaiveDate>, default: NaiveDate) {
    ui.push_id(label, |ui| {
        ui.horizontal(|ui| {
            let caption = ui.label(label);
            if let Some(date) = value {
                ui.add(DatePickerButton::new(date)).labelled_by(caption.id);
                if ui.button(format!("Clear {label}")).clicked() {
                    *value = None;
                }
            } else if ui.button(format!("Set {label}")).clicked() {
                *value = Some(default);
            }
        })
    });
}

fn ticket_fields(ui: &mut Ui, editor: &mut Editor) {
    let t = &mut editor.ticket;
    if !editor.quick {
        text_field(ui, "Ticket ID", &mut t.id);
        note_field(
            ui,
            "Description",
            &mut t.description,
            &mut editor.expanded_note,
        );
        let mut change = t.details.label() == "Change";
        ComboBox::from_label("Ticket Type")
            .selected_text(t.details.label())
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut change, false, "Incident");
                ui.selectable_value(&mut change, true, "Change");
            });
        if change != (t.details.label() == "Change") {
            if t.details.populated() {
                editor.change_type = Some(change);
            } else {
                t.details = Details::new(change);
            }
        }
        text_field(ui, "Module", &mut t.module);
        ui.horizontal(|ui| {
            let label = ui.label("Start Date");
            ui.add(DatePickerButton::new(&mut t.start))
                .labelled_by(label.id);
        });
        optional_date(ui, "Deployment Date", &mut t.deployment, t.start);
    }
    optional_date(ui, "Due Date", &mut t.due, t.start);
    ui.add(
        egui::Slider::new(&mut t.progress, 0..=100)
            .text("Progress")
            .suffix("%"),
    );
    if t.progress == 100 {
        t.flag = Flag::None;
    }
    ui.add_enabled_ui(t.progress < 100, |ui| {
        ComboBox::from_label("Flag")
            .selected_text(t.flag.label())
            .show_ui(ui, |ui| {
                for flag in [Flag::None, Flag::Blocked, Flag::Waiting] {
                    ui.selectable_value(&mut t.flag, flag, flag.label());
                }
            });
    });
    note_field(ui, "Remark", &mut t.remark, &mut editor.expanded_note);
    if editor.quick {
        return;
    }
    ui.separator();
    match &mut t.details {
        Details::Incident {
            root_cause,
            resolution,
        } => {
            note_field(ui, "Root Cause", root_cause, &mut editor.expanded_note);
            note_field(ui, "Resolution Note", resolution, &mut editor.expanded_note);
        }
        Details::Change {
            design,
            package,
            testing,
            checklist,
        } => {
            note_field(ui, "Solution Design", design, &mut editor.expanded_note);
            note_field(ui, "Package", package, &mut editor.expanded_note);
            note_field(ui, "Unit Testing", testing, &mut editor.expanded_note);
            ui.heading("Deployment Checklist");
            for (label, state) in CHECKLIST.into_iter().zip(checklist) {
                ComboBox::from_label(label)
                    .selected_text(state.label())
                    .show_ui(ui, |ui| {
                        for step in [Step::Pending, Step::Done, Step::NotApplicable] {
                            ui.selectable_value(state, step, step.label());
                        }
                    });
            }
        }
    }
    note_field(
        ui,
        "Business Flow",
        &mut t.business_flow,
        &mut editor.expanded_note,
    );
}

fn ticket_preview(ui: &mut Ui, ticket: &Ticket, cache: &mut CommonMarkCache) {
    ui.vertical(|ui| {
        ui.set_max_width(650.0);
        ui.horizontal_wrapped(|ui| {
            ui.strong(ticket.details.label());
            if !ticket.module.trim().is_empty() {
                ui.label(&ticket.module);
            }
            ui.label(format!("{}% complete", ticket.progress));
            if ticket.flag != Flag::None {
                ui.label(ticket.flag.label());
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("Start: {}", ticket.start));
            if let Some(date) = ticket.due {
                ui.label(format!("Due: {date}"));
            }
            if let Some(date) = ticket.deployment {
                ui.label(format!("Deployment: {date}"));
            }
        });
        ui.separator();
        markdown_section(ui, cache, "Description", &ticket.description);
        match &ticket.details {
            Details::Incident {
                root_cause,
                resolution,
            } => {
                markdown_section(ui, cache, "Root Cause", root_cause);
                markdown_section(ui, cache, "Resolution Note", resolution);
            }
            Details::Change {
                design,
                package,
                testing,
                checklist,
            } => {
                markdown_section(ui, cache, "Solution Design", design);
                markdown_section(ui, cache, "Package", package);
                markdown_section(ui, cache, "Unit Testing", testing);
                ui.add_space(8.0);
                ui.heading("Deployment Checklist");
                for (label, state) in CHECKLIST.into_iter().zip(checklist) {
                    ui.label(format!("{label} · {}", state.label()));
                }
            }
        }
        markdown_section(ui, cache, "Business Flow", &ticket.business_flow);
        markdown_section(ui, cache, "Remark", &ticket.remark);
    });
}

fn markdown_section(ui: &mut Ui, cache: &mut CommonMarkCache, label: &str, text: &str) {
    if text.trim().is_empty() {
        return;
    }
    ui.add_space(8.0);
    ui.heading(label);
    ui.push_id(label, |ui| {
        ui.style_mut().url_in_tooltip = true;
        CommonMarkViewer::new().show(ui, cache, text);
        // Imported ticket notes can contain arbitrary URI schemes.
        ui.ctx().output_mut(|output| {
            output.commands.retain(|command| match command {
                egui::OutputCommand::OpenUrl(link) => {
                    link.url.starts_with("https://") || link.url.starts_with("http://")
                }
                _ => true,
            });
        });
    });
}

fn filter_field(ui: &mut Ui, index: usize, filter: &mut Filter, modules: &[&str]) {
    let name = COLUMNS[index];
    match index {
        2 | 3 | 8 => {
            let options = match index {
                2 => &["Incident", "Change"][..],
                3 => modules,
                _ => &["None", "Blocked", "Waiting"][..],
            };
            let selected = match filter.value.as_deref() {
                Some("") => "(Blank)",
                Some(value) => value,
                None => "Any",
            };
            ComboBox::from_label(name)
                .selected_text(selected)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut filter.value, None, "Any");
                    for option in options {
                        ui.selectable_value(
                            &mut filter.value,
                            Some((*option).to_owned()),
                            if option.is_empty() { "(Blank)" } else { option },
                        );
                    }
                });
        }
        4..=7 => {
            ui.horizontal_wrapped(|ui| {
                ui.label(name);
                if index == 5 || index == 6 {
                    ui.checkbox(&mut filter.blank, "Blank only");
                }
                let hint = if index == 7 { "0–100" } else { "YYYY-MM-DD" };
                ui.add_enabled_ui(!filter.blank, |ui| {
                    for (value, bound) in [(&mut filter.min, "From"), (&mut filter.max, "To")] {
                        let label = ui.label(bound);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_block_keeps_indent_and_uses_a_fence_longer_than_the_note() {
        assert_eq!(
            fenced_code_block("  command --flag  \n"),
            "~~~\n  command --flag  \n~~~"
        );
        assert_eq!(
            fenced_code_block("first\n~~~\nlast"),
            "~~~~\nfirst\n~~~\nlast\n~~~~"
        );
    }

    #[test]
    fn ticket_preview_paints_markdown_without_changing_the_source() {
        let mut ticket = Ticket::new(1, NaiveDate::from_ymd_opt(2026, 12, 10).unwrap());
        let source = "# Investigation\n\n- **Restarted** the job.\n\n~~~text\nworker ready\n~~~";
        ticket.description = source.into();
        let mut cache = CommonMarkCache::default();
        let context = Context::default();
        let output = context.run(egui::RawInput::default(), |context| {
            egui::CentralPanel::default().show(context, |ui| {
                ticket_preview(ui, &ticket, &mut cache);
            });
        });
        let text = output
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Text(text) => Some(text.galley.text()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains("Investigation"));
        assert!(text.contains("Restarted"));
        assert!(text.contains("worker ready"));
        assert!(!text.contains("# Investigation"));
        assert_eq!(ticket.description, source);
    }
}
