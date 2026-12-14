use super::*;
use crate::domain::productivity::{
    Productivity,
    folders::{SEPARATOR, in_folder},
};

#[derive(Default)]
pub(super) struct FolderEdit {
    pub original: String,
    pub name: String,
    pub parent: String,
}

pub(super) fn picker(
    ui: &mut Ui,
    p: &Productivity,
    selected: &mut String,
    empty: &str,
    exclude: &str,
) {
    let text = if selected.is_empty() {
        tr(ui, empty)
    } else {
        selected.as_str()
    };
    ComboBox::from_id_salt(empty)
        .width(ui.available_width().clamp(140., 380.))
        .height(300.)
        .selected_text(text)
        .truncate()
        .show_ui(ui, |ui| {
            ui.selectable_value(selected, String::new(), tr(ui, empty));
            for path in p.folder_list() {
                if !exclude.is_empty() && in_folder(path, exclude) {
                    continue;
                }
                if ui.selectable_label(*selected == path, path).clicked() {
                    *selected = path.to_owned();
                }
            }
        })
        .response
        .on_hover_text(selected.as_str());
}

impl State {
    pub(super) fn folder_controls(&mut self, ui: &mut Ui, p: &Productivity) -> Option<Action> {
        let mut action = None;
        if let Some(edit) = &mut self.folder_edit {
            ui.strong(tr(
                ui,
                if edit.original.is_empty() {
                    "New folder"
                } else {
                    "Rename or move"
                },
            ));
            if !edit.original.is_empty() {
                ui.label(&edit.original);
            }
            text_field(ui, "Folder name", &mut edit.name);
            ui.horizontal_wrapped(|ui| {
                ui.label(tr(ui, "Parent folder"));
                picker(ui, p, &mut edit.parent, "Top level", &edit.original);
            });
            let mut cancel = false;
            ui.horizontal(|ui| {
                if ui.button(tr(ui, "Save")).clicked() {
                    action = Some(Action::SaveFolder);
                }
                cancel = ui.button(tr(ui, "Cancel")).clicked();
            });
            if cancel {
                self.folder_edit = None;
                self.error = None;
            }
        } else {
            ui.horizontal_wrapped(|ui| {
                ui.label(tr(ui, "Folder"));
                picker(ui, p, &mut self.folder, "All notes", "");
                if ui.button(tr(ui, "New folder")).clicked() {
                    self.folder_edit = Some(FolderEdit {
                        parent: self.folder.clone(),
                        ..Default::default()
                    });
                }
                if !self.folder.is_empty() {
                    if ui.button(tr(ui, "Rename or move")).clicked() {
                        let (parent, name) = self
                            .folder
                            .rsplit_once(SEPARATOR)
                            .unwrap_or(("", &self.folder));
                        self.folder_edit = Some(FolderEdit {
                            original: self.folder.clone(),
                            name: name.to_owned(),
                            parent: parent.to_owned(),
                        });
                    }
                    if ui.button(tr(ui, "Remove folder")).clicked() {
                        self.confirm = Some(Action::RemoveFolder);
                    }
                }
            });
        }
        action
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn folder_editor_keeps_failed_draft_and_saves_selection() {
        let mut tracker = Tracker::empty(Preferences::default());
        tracker.document = Some(Document::default());
        tracker.productivity.folder_edit = Some(FolderEdit {
            parent: "Coding › L3".into(),
            name: "Examples".into(),
            ..Default::default()
        });
        tracker.apply_productivity(Action::SaveFolder);
        assert!(tracker.productivity.folder_edit.is_some());
        assert!(tracker.productivity.folder.is_empty());
        let dir = tempfile::tempdir().unwrap();
        tracker.store = Some(Store::open(dir.path()).unwrap());
        tracker.apply_productivity(Action::SaveFolder);
        assert!(tracker.productivity.folder_edit.is_none());
        assert_eq!(tracker.productivity.folder, "Coding › L3 › Examples");
        let stored = tracker.store.as_ref().unwrap().load().unwrap();
        assert!(
            stored
                .productivity
                .folders
                .contains(&tracker.productivity.folder)
        );
        tracker.apply_productivity(Action::RemoveFolder);
        assert!(tracker.productivity.folder.is_empty());
        let stored = tracker.store.as_ref().unwrap().load().unwrap();
        assert!(
            !stored
                .productivity
                .folder_list()
                .contains("Coding › L3 › Examples")
        );
    }
}
