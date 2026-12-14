use super::*;
impl Tracker {
    pub(super) fn choose_restore(&mut self) {
        let Some(store) = &self.store else {
            return;
        };
        if let Some(path) = FileDialog::new()
            .add_filter("JSON backup", &["json"])
            .pick_file()
        {
            match store.read_backup(&path) {
                Ok(document) => {
                    self.file_action = Some(FileAction::Restore(path, Box::new(document)))
                }
                Err(error) => self.notice = Some((true, format!("Cannot open backup. {error}"))),
            }
        }
    }

    pub(super) fn file_dialog(&mut self, context: &Context, today: NaiveDate) {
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
            ui.heading(tr(ui,verb));
            ui.label(path.display().to_string());
            ui.label(tr(ui,if matches!(action, FileAction::Restore(..)) {
                "Restore replaces tickets, filters, notes, schedules, reminders and the timer. Existing data is backed up first."
            } else { "The selected file already exists." }));
            if matches!(action, FileAction::Restore(..)) && self.productivity.writing{
 ui.colored_label(ui.visuals().error_fg_color,tr(ui,"Your unsaved note will be lost."));
 }
            ui.horizontal(|ui| {
                confirmed = ui.button(tr(ui,verb)).clicked();
                cancel |= ui.button(tr(ui,"Cancel")).clicked();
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
                    self.document = Some(*document);
                    self.productivity = Default::default();
                    #[cfg(windows)]
                    self.recover_draft();
                    self.view = ViewState::new(View::Today);
                    self.page = 0;
                    self.today_group = None;
                    self.preset_name.clear();
                }
                self.report(result, "Backup restored.");
            }
        }
    }

    pub(super) fn choose_output(&mut self, export: bool, today: NaiveDate) {
        let (extension, name) = if export {
            ("csv", "tickets.csv")
        } else {
            ("json", "work-tracker-backup.json")
        };
        let mut dialog = FileDialog::new();
        if !export && let Some(store) = &self.store {
            if !store.backup_folder().is_dir() {
                self.notice = Some((true, "Backup folder unavailable.".into()));
                return;
            }
            dialog = dialog.set_directory(store.backup_folder());
        }
        if let Some(path) = dialog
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
}
