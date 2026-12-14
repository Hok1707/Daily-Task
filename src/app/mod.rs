use crate::{
    domain::document::Document,
    domain::model::{CHECKLIST, Details, Flag, Step, Ticket},
    domain::status_update::build_status_update,
    domain::views::{COLUMNS, Filter, Preset, TodayGroup, View, ViewState, cells, scoped_rows},
    storage::export::write_csv,
    storage::store::{Result, Store, write_atomic},
    vault::VaultScreen,
};
use chrono::{Local, NaiveDate};
use eframe::egui::{self, Color32, ComboBox, Context, FontId, RichText, Stroke, TextStyle, Ui};
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};
use egui_extras::{Column, DatePickerButton, TableBuilder};
use rfd::FileDialog;
use std::path::PathBuf;

const PAGE_SIZE: usize = 25;

mod dashboard;
#[cfg(windows)]
mod deployment_center;
mod editor;
mod files;
#[cfg(windows)]
mod insights;
mod inspector;
mod overview;
mod productivity;
mod sidebar;
mod storage_settings;
mod table;
mod toolbox;
mod workspace;

use crate::{storage::preferences::Preferences, ui::i18n::tr, ui::theme};
use editor::*;
use table::*;

#[cfg(windows)]
struct LogAction {
    work: Option<crate::domain::model::Work>,
    index: usize,
    replacement: Option<String>,
}

struct Editor {
    #[cfg(windows)]
    initial_start: Option<NaiveDate>,
    #[cfg(windows)]
    log_action: Option<LogAction>,
    #[cfg(windows)]
    log_draft: String,
    #[cfg(windows)]
    work: crate::domain::model::Work,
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
    Restore(PathBuf, Box<Document>),
}

pub struct Tracker {
    storage_panel: Option<storage_settings::Panel>,
    storage_check: Option<std::time::Instant>,
    productivity: productivity::State,
    overview_open: bool,
    toolbox: Option<toolbox::Toolbox>,
    inspector: Option<inspector::Inspector>,
    #[cfg(windows)]
    insights: insights::Insights,
    #[cfg(windows)]
    calendar: Option<deployment_center::Calendar>,
    workspace: workspace::Workspace,
    preferences: Preferences,
    store: Option<Store>,
    document: Option<Document>,
    view: ViewState,
    today_group: Option<TodayGroup>,
    page: usize,
    #[cfg(windows)]
    module_draft: Option<(Vec<crate::domain::document::ModuleEdit>, String)>,
    filters_open: bool,
    preset_name: String,
    editor: Option<Editor>,
    status_draft: Option<String>,
    #[cfg(windows)]
    report_date: Option<NaiveDate>,
    file_action: Option<FileAction>,
    notice: Option<(bool, String)>,
    vault: Option<VaultScreen>,
    vault_open: bool,
}

impl Tracker {
    pub fn new(context: &eframe::CreationContext<'_>) -> Self {
        theme::configure(&context.egui_ctx);
        crate::ui::khmer::install(&context.egui_ctx);
        let preferences = data_dir()
            .map(|dir| Preferences::load(&dir))
            .unwrap_or_default();
        preferences.apply(&context.egui_ctx);
        let mut app = Self::empty(preferences);
        app.load_storage();
        app
    }
    fn load_storage(&mut self) {
        self.notice = None;
        self.store = None;
        let directory = data_dir().and_then(|dir| {
            let store = Store::open(&dir)?;
            self.vault = Some(VaultScreen::new(dir.join(crate::storage::VAULT_FILE)));
            Ok::<_, Box<dyn std::error::Error>>(store)
        });
        match directory {
            Ok(store) => {
                match store.load() {
                    Ok(document) => self.document = Some(document),
                    Err(error) => {
                        self.notice = Some((
                            true,
                            format!(
                                "Could not load tracker data. Choose a backup to recover. {error}"
                            ),
                        ))
                    }
                }
                self.store = Some(store);
            }
            Err(error) => self.notice = Some((true, error.to_string())),
        }
        #[cfg(windows)]
        self.recover_draft();
    }

    fn empty(preferences: Preferences) -> Self {
        Self {
            storage_panel: None,
            storage_check: None,
            productivity: Default::default(),
            overview_open: false,
            toolbox: None,
            inspector: None,
            workspace: Default::default(),
            #[cfg(windows)]
            calendar: None,
            #[cfg(windows)]
            insights: Default::default(),
            preferences,
            store: None,
            document: None,
            view: ViewState::new(View::Today),
            today_group: None,
            page: 0,
            #[cfg(windows)]
            module_draft: None,
            filters_open: false,
            preset_name: String::new(),
            editor: None,
            status_draft: None,
            #[cfg(windows)]
            report_date: None,
            file_action: None,
            notice: None,
            vault: None,
            vault_open: false,
        }
    }
    fn save(&mut self, document: Document) -> Result<()> {
        #[cfg(windows)]
        let document = {
            let mut doc = document;
            doc.observe_overdue(Local::now().date_naive());
            doc
        };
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

    fn status_dialog(&mut self, context: &Context) {
        let Some(draft) = &mut self.status_draft else {
            return;
        };
        let mut close = context.input(|i| i.key_pressed(egui::Key::Escape));
        egui::Modal::new(egui::Id::new("status_update")).show(context, |ui| {
            #[cfg(windows)]
            if let Some(date) = self.report_date.as_mut() {
                ui.heading(tr(ui, "Daily log report"));
                let old = *date;
                ui.add(DatePickerButton::new(date));
                if *date != old {
                    *draft = crate::domain::status_update::daily_logs(
                        &self.document.as_ref().unwrap().tickets,
                        *date,
                    );
                }
            } else {
                ui.heading(tr(ui, "Status Update"));
            }
            #[cfg(not(windows))]
            ui.heading(tr(ui, "Status Update"));
            let label = ui.label(tr(ui, "Review and edit before copying."));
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
                if ui.button(tr(ui, "Copy")).clicked() {
                    context.copy_text(draft.clone());
                    self.notice = Some((false, "Status update copied.".into()));
                    close = true;
                }
                #[cfg(windows)]
                if let Some(date) = self.report_date
                    && ui.button(tr(ui, "Export Markdown")).clicked()
                    && let Some(path) = FileDialog::new()
                        .add_filter("Markdown", &["md"])
                        .set_file_name(format!("daily-status-{date}.md"))
                        .save_file()
                {
                    use std::io::Write;
                    match self
                        .store
                        .as_ref()
                        .unwrap()
                        .check_target(&path)
                        .and_then(|()| {
                            write_atomic(&path, |file| {
                                file.write_all(draft.as_bytes())?;
                                Ok(())
                            })
                        }) {
                        Ok(()) => close = true,
                        Err(err) => self.notice = Some((true, err.to_string())),
                    }
                }
                close |= ui.button(tr(ui, "Close")).clicked();
            });
        });
        if close {
            self.status_draft = None;
            #[cfg(windows)]
            {
                self.report_date = None;
            }
        }
    }
}

impl eframe::App for Tracker {
    fn update(&mut self, context: &Context, _frame: &mut eframe::Frame) {
        let today = Local::now().date_naive();
        context.request_repaint_after(std::time::Duration::from_secs(30));
        #[cfg(windows)]
        self.daily_maintenance(context, today);
        if self
            .storage_check
            .is_none_or(|last| last.elapsed() >= std::time::Duration::from_secs(30))
        {
            self.storage_check = Some(std::time::Instant::now());
            if let Some(store) = &self.store
                && let Err(error) = store.check_location()
            {
                self.notice = Some((true, error.to_string()));
            }
        }
        self.productivity_tick(context, today);
        if self.productivity.page.is_some() {
            self.productivity_screen(context);
            return;
        }
        if let Some(tool) = &mut self.toolbox {
            if tool.show(context) {
                self.toolbox = None;
                context.request_repaint();
            }
            return;
        }
        if let Some(tool) = &mut self.inspector {
            if tool.show(context) {
                self.inspector = None;
                context.request_repaint();
            }
            return;
        }
        if self.vault_open && self.vault.is_some() {
            let mut back = false;
            egui::CentralPanel::default().show(context, |ui| {
                theme::backdrop(ui);
                self.header(ui, today);
                back = ui.button(tr(ui, "Back to Tickets")).clicked();
                if !back {
                    self.vault.as_mut().unwrap().show(ui);
                }
            });
            if back {
                self.vault.as_mut().unwrap().lock();
                self.vault_open = false;
                context.request_repaint();
            }
            return;
        }
        #[cfg(windows)]
        let other_dialog =
            self.module_draft.is_some() || self.calendar.is_some() || self.insights.panel.is_some();
        #[cfg(not(windows))]
        let other_dialog = false;
        if self.editor.is_none() && self.document.is_some() {
            if self.storage_panel.is_none()
                && !other_dialog
                && self.status_draft.is_none()
                && self.file_action.is_none()
                && !self.filters_open
                && self.workspace.bin.is_none()
                && !self.overview_open
                && context.input_mut(|i| {
                    i.consume_key(egui::Modifiers::COMMAND, egui::Key::K)
                        || i.consume_key(egui::Modifiers::CTRL, egui::Key::K)
                })
            {
                self.workspace.open(false);
            }
            self.sidebar(context, today);
        }
        let side_editor = self.editor.as_ref().is_some_and(|editor| editor.quick)
            && context.content_rect().width() >= 1000.0;
        if side_editor {
            egui::SidePanel::right("quick_update")
                .exact_width(320.0)
                .frame(
                    egui::Frame::side_top_panel(&context.style())
                        .fill(context.style().visuals.window_fill)
                        .inner_margin(14),
                )
                .show(context, |ui| self.editor(ui));
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(&context.style()).inner_margin(16))
            .show(context, |ui| {
                theme::backdrop(ui);
                self.header(ui, today);
                if let Some((error, message)) = &self.notice {
                    let mut dismiss = false;
                    ui.horizontal_wrapped(|ui| {
                        if *error {
                            ui.colored_label(ui.visuals().error_fg_color, tr(ui, message));
                        } else {
                            ui.label(tr(ui, message));
                        }
                        dismiss = ui.button(tr(ui, "Dismiss")).clicked();
                    });
                    if dismiss {
                        self.notice = None;
                    }
                }
                if self.document.is_none() {
                    ui.heading(tr(ui, "Tracker data unavailable"));
                    if ui.button(tr(ui, "Retry")).clicked() {
                        self.load_storage();
                        context.request_repaint();
                    }
                    if self.store.is_some() {
                        if ui.button(tr(ui, "Restore Data")).clicked() {
                            self.choose_restore();
                        }
                        if ui.button(tr(ui, "Credential Vault")).clicked() {
                            self.vault_open = true;
                        }
                    }
                } else if self.editor.is_some() && !side_editor {
                    self.editor(ui);
                } else {
                    ui.add_enabled_ui(self.editor.is_none(), |ui| self.dashboard(ui, today));
                }
            });
        self.workspace_dialog(context);
        self.overview_dialog(context, today);
        #[cfg(windows)]
        self.deployment_center(context);
        #[cfg(windows)]
        self.insights_dialog(context, today);
        self.storage_dialog(context, today);
        self.file_dialog(context, today);
        self.status_dialog(context);
    }
}

fn history_dir() -> Result<PathBuf> {
    Store::configured_dir(&data_dir()?)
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

#[cfg(test)]
mod tests;
