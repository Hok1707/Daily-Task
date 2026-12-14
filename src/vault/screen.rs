use super::{Credential, Unlocked};
use crate::{ui::i18n::tr, ui::theme};
use eframe::egui::{self, Ui};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};
use zeroize::{Zeroize, Zeroizing};

#[cfg(not(windows))]
const IDLE_LIMIT: Duration = Duration::from_secs(120);
const REVEAL_LIMIT: Duration = Duration::from_secs(15);

pub struct VaultScreen {
    #[cfg(windows)]
    clipboard: Option<(std::num::NonZeroU32, Instant)>,
    #[cfg(windows)]
    pub idle_minutes: u8,
    path: PathBuf,
    session: Option<Unlocked>,
    master: Zeroizing<String>,
    confirmation: Zeroizing<String>,
    draft: Option<(Option<usize>, Credential)>,
    revealed: Option<(usize, Instant)>,
    delete: Option<usize>,
    last_input: Instant,
    notice: String,
}

impl VaultScreen {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            session: None,
            master: Zeroizing::default(),
            confirmation: Zeroizing::default(),
            draft: None,
            revealed: None,
            delete: None,
            #[cfg(windows)]
            clipboard: None,
            #[cfg(windows)]
            idle_minutes: 2,
            last_input: Instant::now(),
            notice: String::new(),
        }
    }

    #[cfg(windows)]
    pub fn expire_clipboard(&mut self, ctx: &egui::Context) {
        let Some((seq, deadline)) = self.clipboard else {
            return;
        };
        if Instant::now() < deadline {
            ctx.request_repaint_after(deadline.saturating_duration_since(Instant::now()));
            return;
        }
        if self.clear_owned_clipboard(seq) {
            self.clipboard = None;
        } else {
            ctx.request_repaint_after(Duration::from_secs(1));
        }
    }
    #[cfg(windows)]
    fn clear_owned_clipboard(&self, seq: std::num::NonZeroU32) -> bool {
        let Ok(_guard) = clipboard_win::Clipboard::new_attempts(3) else {
            return false;
        };
        // Holding the clipboard lock prevents deleting a replacement between check and clear.
        clipboard_win::raw::seq_num() != Some(seq) || clipboard_win::raw::empty().is_ok()
    }
    pub fn lock(&mut self) {
        self.master.zeroize();
        self.confirmation.zeroize();
        self.session = None;
        self.draft = None;
        self.revealed = None;
        self.delete = None;
        self.notice.clear();
    }

    pub fn show(&mut self, ui: &mut Ui) {
        #[cfg(windows)]
        let idle = Duration::from_secs(60 * u64::from(self.idle_minutes.clamp(1, 30)));
        #[cfg(not(windows))]
        let idle = IDLE_LIMIT;
        let (focused, input) =
            ui.input(|state| (state.viewport().focused, !state.events.is_empty()));
        if focused == Some(false) || self.last_input.elapsed() >= idle {
            self.lock();
            self.last_input = Instant::now();
        }
        if input {
            self.last_input = Instant::now();
        }
        ui.ctx()
            .request_repaint_after(idle.saturating_sub(self.last_input.elapsed()));

        if let Some((_, expires)) = self.revealed {
            let remaining = expires.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                self.revealed = None;
            } else {
                ui.ctx().request_repaint_after(remaining);
            }
        }
        if self.session.is_some() {
            ui.heading(tr(ui, "Credential Vault"));
            if !self.notice.is_empty() {
                ui.label(tr(ui, &self.notice));
            }
            self.show_unlocked(ui);
        } else {
            let top = ((ui.available_height() - 380.0) / 2.0).max(8.0);
            egui::ScrollArea::vertical()
                .id_salt("locked_vault")
                .show(ui, |ui| {
                    ui.add_space(top);
                    ui.vertical_centered(|ui| {
                        ui.set_width(ui.available_width().min(440.0));
                        theme::glass(ui).inner_margin(24).show(ui, |ui| {
                            vault_icon(ui);
                            ui.heading(tr(ui, "Credential Vault"));
                            ui.add_space(4.0);
                            ui.vertical(|ui| {
                                if !self.notice.is_empty() {
                                    ui.colored_label(
                                        ui.visuals().error_fg_color,
                                        tr(ui, &self.notice),
                                    );
                                }
                                self.show_locked(ui);
                            });
                        });
                    });
                    ui.add_space(12.0);
                });
        }
    }

    fn show_locked(&mut self, ui: &mut Ui) {
        let create = match self.path.try_exists() {
            Ok(exists) => !exists,
            Err(_) => {
                ui.colored_label(
                    ui.visuals().error_fg_color,
                    tr(ui, "The local vault file is unavailable."),
                );
                return;
            }
        };
        if create {
            ui.label(tr(ui, "Choose a master password of at least 15 characters. Keep it somewhere safe. It cannot be recovered by the app."));
            ui.add_space(4.0);
        }
        password_field(ui, "Master password", &mut self.master);
        if create {
            password_field(ui, "Confirm master password", &mut self.confirmation);
        }
        ui.add_space(4.0);
        let action = tr(
            ui,
            if create {
                "Create Vault"
            } else {
                "Unlock Vault"
            },
        );
        if theme::primary(ui, action).clicked() {
            let result = if create && *self.master != *self.confirmation {
                Err("The master passwords must match.".into())
            } else if create {
                Unlocked::create(&self.path, &self.master)
            } else {
                Unlocked::open(&self.path, &self.master)
            };
            self.master.zeroize();
            self.confirmation.zeroize();
            match result {
                Ok(session) => {
                    self.session = Some(session);
                    self.last_input = Instant::now();
                    self.notice.clear();
                }
                Err(error) => self.notice = error.to_string(),
            }
        }
    }

    fn show_unlocked(&mut self, ui: &mut Ui) {
        let mut lock = false;
        ui.horizontal_wrapped(|ui| {
            if theme::primary(ui, tr(ui, "Add Credential")).clicked() {
                self.draft = Some((None, Credential::default()));
                self.revealed = None;
            }
            lock = ui.button(tr(ui, "Lock Vault")).clicked();
        });
        if lock {
            self.lock();
            return;
        }

        if let Some((index, mut entry)) = self.draft.take() {
            theme::glass(ui).show(ui, |ui| {
                ui.columns(3, |columns| {
                    text_field(&mut columns[0], "Environment", &mut entry.environment);
                    text_field(&mut columns[1], "Username", &mut entry.username);
                    password_field(&mut columns[2], "Password", &mut entry.password);
                    #[cfg(windows)]
                    if columns[2]
                        .button(tr(&columns[2], "Generate password"))
                        .clicked()
                    {
                        match super::generated_password() {
                            Ok(value) => {
                                entry.password.zeroize();
                                entry.password = value
                            }
                            Err(e) => self.notice = e.to_string(),
                        }
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    if theme::primary(ui, tr(ui, "Save Credential")).clicked() {
                        if entry.environment.trim().is_empty()
                            || entry.username.trim().is_empty()
                            || entry.password.is_empty()
                        {
                            self.notice = "Enter an environment, username, and password.".into();
                        } else {
                            let mut entries = self.session.as_ref().unwrap().credentials.clone();
                            if let Some(index) = index {
                                entries[index] = entry.clone();
                            } else {
                                entries.push(entry.clone());
                            }
                            if self.save(entries) {
                                return;
                            }
                        }
                    }
                    if !ui.button(tr(ui, "Cancel")).clicked() {
                        self.draft = Some((index, entry));
                    }
                });
            });
        }

        if let Some(index) = self.delete {
            egui::Modal::new(egui::Id::new("delete_credential")).show(ui.ctx(), |ui| {
                ui.set_max_width(380.0);
                ui.heading(tr(ui, "Delete credential?"));
                ui.label(tr(
                    ui,
                    "This removes the selected entry from your local vault.",
                ));
                ui.horizontal_wrapped(|ui| {
                    if ui.button(tr(ui, "Delete")).clicked() {
                        let mut entries = self.session.as_ref().unwrap().credentials.clone();
                        entries.remove(index);
                        if self.save(entries) {
                            self.delete = None;
                            self.draft = None;
                            self.revealed = None;
                        }
                    }
                    if ui.button(tr(ui, "Cancel")).clicked() {
                        self.delete = None;
                    }
                });
            });
        }

        theme::glass(ui).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            if self.session.as_ref().unwrap().credentials.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(20.0);
                    ui.label(tr(
                        ui,
                        "Your vault is empty. Add a credential to get started.",
                    ));
                    ui.add_space(20.0);
                });
            } else {
                egui::ScrollArea::horizontal()
                    .id_salt("vault_columns")
                    .show(ui, |ui| self.entries_table(ui));
            }
        });
    }

    fn entries_table(&mut self, ui: &mut Ui) {
        let entries = &self.session.as_ref().unwrap().credentials;
        // Reserve room for either state so revealing a password never shifts Delete.
        let button_width = |label| {
            let text = ui.painter().layout_no_wrap(
                tr(ui, label).to_owned(),
                egui::TextStyle::Button.resolve(ui.style()),
                ui.visuals().text_color(),
            );
            (text.size().x + 2.0 * ui.spacing().button_padding.x).max(ui.spacing().interact_size.x)
        };
        let reveal_width = button_width("Reveal").max(button_width("Hide"));
        let action_width = reveal_width
            + ["Copy", "Edit", "Delete"]
                .map(button_width)
                .iter()
                .sum::<f32>()
            + 3.0 * ui.spacing().item_spacing.x
            + 6.0;
        ui.set_min_width(action_width + 350.0);
        egui_extras::TableBuilder::new(ui)
            .min_scrolled_height(44.0)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .striped(true)
            .columns(
                egui_extras::Column::remainder().at_least(100.0).clip(true),
                3,
            )
            .column(egui_extras::Column::exact(action_width))
            .header(36.0, |mut row| {
                for label in ["Environment", "Username", "Password", "Actions"] {
                    row.col(|ui| {
                        ui.strong(tr(ui, label));
                    });
                }
            })
            .body(|body| {
                body.rows(40.0, entries.len(), |mut row| {
                    let index = row.index();
                    let entry = &entries[index];
                    let visible = self.revealed.is_some_and(|(shown, _)| shown == index);
                    for text in [&entry.environment, &entry.username] {
                        row.col(|ui| {
                            ui.add(egui::Label::new(text).truncate())
                                .on_hover_text(text);
                        });
                    }
                    row.col(|ui| {
                        let text = if visible {
                            &entry.password
                        } else {
                            "••••••••"
                        };
                        ui.add(
                            egui::Label::new(egui::RichText::new(text).monospace())
                                .truncate()
                                .selectable(false),
                        );
                    });
                    row.col(|ui| {
                        let toggle =
                            egui::Button::new(tr(ui, if visible { "Hide" } else { "Reveal" }))
                                .min_size(egui::vec2(reveal_width, ui.spacing().interact_size.y));
                        if ui.add(toggle).clicked() {
                            self.revealed = if visible {
                                None
                            } else {
                                Some((index, Instant::now() + REVEAL_LIMIT))
                            };
                            ui.ctx().request_repaint();
                        }
                        if ui
                            .button(tr(ui, "Copy"))
                            .on_hover_text(tr(ui, "Copy password to the system clipboard"))
                            .clicked()
                        {
                            #[cfg(windows)]
                            {
                                let copied =
                                    clipboard_win::Clipboard::new_attempts(5).and_then(|_guard| {
                                        clipboard_win::raw::set_string(&entry.password)?;
                                        Ok(clipboard_win::raw::seq_num())
                                    });
                                match copied {
                                    Ok(Some(seq)) => {
                                        self.clipboard =
                                            Some((seq, Instant::now() + Duration::from_secs(30)));
                                        ui.ctx().request_repaint_after(Duration::from_secs(30));
                                    }
                                    _ => {
                                        self.notice = "Could not copy password securely.".into();
                                        return;
                                    }
                                }
                            }
                            #[cfg(not(windows))]
                            ui.ctx().copy_text(entry.password.clone());
                            self.notice = "Password copied to the system clipboard.".into();
                        }
                        if ui.button(tr(ui, "Edit")).clicked() {
                            self.draft = Some((Some(index), entry.clone()));
                            self.revealed = None;
                        }
                        if ui.button(tr(ui, "Delete")).clicked() {
                            self.delete = Some(index);
                            self.revealed = None;
                        }
                    });
                })
            });
    }

    fn save(&mut self, entries: Vec<Credential>) -> bool {
        match self.session.as_mut().unwrap().save(&self.path, entries) {
            Ok(()) => {
                self.notice = "Vault saved.".into();
                true
            }
            Err(_) => {
                self.notice = "Could not save the vault. Check the file permissions and available disk space.".into();
                false
            }
        }
    }
}

fn vault_icon(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(44.0), egui::Sense::hover());
    let center = rect.center();
    let accent = ui.visuals().hyperlink_color;
    let pen = egui::Stroke::new(2.0_f32, accent);
    let painter = ui.painter();
    painter.circle_filled(center, 22.0, ui.visuals().selection.bg_fill);
    for (offset, size, radius) in [(-5.0, [12.0, 12.0], 6), (4.0, [19.0, 14.0], 3)] {
        let bounds = egui::Rect::from_center_size(center + egui::vec2(0.0, offset), size.into());
        painter.rect(
            bounds,
            radius,
            ui.visuals().selection.bg_fill,
            pen,
            egui::StrokeKind::Inside,
        );
    }
    painter.circle_filled(center + egui::vec2(0.0, 4.0), 1.6, accent);
}

fn password_field(ui: &mut Ui, label: &str, value: &mut String) {
    let caption = ui.label(tr(ui, label));
    let mut output = egui::TextEdit::singleline(value)
        .desired_width(f32::INFINITY)
        .password(true)
        .show(ui);
    let response = output.response.labelled_by(caption.id);
    // egui's undo state would otherwise retain copies of masked input.
    output.state.clear_undoer();
    output.state.store(ui.ctx(), response.id);
}

fn text_field(ui: &mut Ui, label: &str, value: &mut String) {
    let caption = ui.label(tr(ui, label));
    ui.add(egui::TextEdit::singleline(value).desired_width(f32::INFINITY))
        .labelled_by(caption.id);
}

#[cfg(windows)]
impl Drop for VaultScreen {
    fn drop(&mut self) {
        if let Some((seq, _)) = self.clipboard {
            self.clear_owned_clipboard(seq);
        }
    }
}
