use super::*;

impl State {
    pub(super) fn reset_note(&mut self) {
        self.note = Note::default();
        self.editing = None;
        self.writing = false;
        self.preview = false;
        self.cache = Default::default();
    }
    pub(super) fn knowledge(&mut self, ui: &mut Ui, doc: &Document) -> Option<Action> {
        let mut action = None;
        if self.writing {
            ui.horizontal_wrapped(|ui| {
                if ui.button(tr(ui, "Save")).clicked() {
                    action = Some(Action::SaveNote)
                }
                if ui.button(tr(ui, "Cancel")).clicked() {
                    self.reset_note();
                    self.error = None;
                }
                ui.selectable_value(&mut self.preview, false, tr(ui, "Write"));
                ui.selectable_value(&mut self.preview, true, tr(ui, "Preview"));
            });
            text_field(ui, "Title", &mut self.note.title);
            ui.horizontal_wrapped(|ui| {
                ui.label(tr(ui, "Folder"));
                folders::picker(
                    ui,
                    &doc.productivity,
                    &mut self.note.category,
                    "Uncategorized",
                    "",
                );
                text_field(ui, "Tags", &mut self.note.tags);
            });
            ui.horizontal_wrapped(|ui| {
                ticket_picker(ui, doc, &mut self.note.ticket);
                ui.checkbox(&mut self.note.favorite, tr(ui, "Favorite"));
            });
            ui.separator();
            if self.preview {
                render_markdown(ui, &mut self.cache, &self.note.body);
            } else {
                let label = ui.label(tr(ui, "Markdown"));
                ui.add(
                    egui::TextEdit::multiline(&mut self.note.body)
                        .desired_width(f32::INFINITY)
                        .desired_rows(12),
                )
                .labelled_by(label.id);
                if ui.button(tr(ui, "Code Block")).clicked() {
                    self.note.body = fenced_code_block(&self.note.body)
                }
            }
            return action;
        }
        let editing_folder = self.folder_edit.is_some();
        let folder_action = self.folder_controls(ui, &doc.productivity);
        if editing_folder || self.folder_edit.is_some() {
            return folder_action;
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr(ui, "New note")).clicked() {
                self.reset_note();
                self.note.category = self.folder.clone();
                self.writing = true;
            }
            text_field(ui, "Search", &mut self.query);
            ui.checkbox(&mut self.favorites, tr(ui, "Favorites"));
        });
        let mut count = 0;
        for (i, note) in doc.productivity.notes.iter().enumerate().rev() {
            if !crate::domain::productivity::folders::in_folder(&note.category, &self.folder)
                || (self.favorites && !note.favorite)
                || !note.matches(&self.query)
            {
                continue;
            }
            count += 1;
            ui.push_id(i, |ui| {
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .selectable_label(note.favorite, tr(ui, "Favorite"))
                        .clicked()
                    {
                        action = Some(Action::Favorite(i))
                    }
                    if ui.button(tr(ui, "Edit")).clicked() {
                        self.note = note.clone();
                        self.editing = Some(i);
                        self.writing = true;
                        self.preview = false;
                    }
                    remove(ui, &mut self.confirm, Action::RemoveNote(i));
                    if !note.category.is_empty() {
                        ui.strong(&note.category);
                    }
                    ui.weak(&note.tags);
                    if let Some(t) = doc.tickets.iter().find(|t| Some(t.key) == note.ticket)
                        && ui.link(&t.id).on_hover_text(&t.description).clicked()
                    {
                        action = Some(Action::OpenTicket(t.key));
                    }
                });
                egui::CollapsingHeader::new(&note.title)
                    .id_salt("note")
                    .show(ui, |ui| render_markdown(ui, &mut self.cache, &note.body));
            });
        }
        if count == 0 {
            ui.weak(tr(ui, "No matching notes."));
        }
        action
    }
}
