use super::*;
use crate::storage::disk;
use std::{path::Path, process::Command};

const MOVE_HINT: &str = "Copies and verifies tracker data and comparison history. Original files and earlier backups stay in place.";
#[derive(Default)]
pub(super) struct Panel {
    destination: Option<PathBuf>,
    size: Option<u64>,
    free: Option<u64>,
    error: Option<String>,
    message: Option<&'static str>,
}

fn bytes(count: u64) -> String {
    for (unit, scale) in [("GiB", 1 << 30), ("MiB", 1 << 20), ("KiB", 1 << 10)] {
        if count >= scale {
            return format!("{:.2} {unit}", count as f64 / scale as f64);
        }
    }
    format!("{count} B")
}

fn open_folder(path: &Path) -> Result<()> {
    if !path.is_dir() || !path.is_absolute() {
        return Err("Folder unavailable.".into());
    }
    #[cfg(windows)]
    let program =
        PathBuf::from(std::env::var_os("SystemRoot").ok_or("Windows folder unavailable.")?)
            .join("explorer.exe");
    #[cfg(target_os = "macos")]
    let program = "/usr/bin/open";
    #[cfg(not(any(windows, target_os = "macos")))]
    let program = "xdg-open";
    let mut process = Command::new(program).arg(path).spawn()?;
    std::thread::spawn(move || {
        let _ = process.wait();
    });
    Ok(())
}

impl Panel {
    fn refresh(&mut self, store: &Store) {
        self.free = disk::available(store.directory()).ok();
        self.size = match store.bytes_used() {
            Ok(value) => Some(value),
            Err(e) => {
                self.error = Some(e.to_string());
                None
            }
        };
    }
    fn report(&mut self, result: Result<()>, message: &'static str) {
        self.error = result.err().map(|e| e.to_string());
        self.message = self.error.is_none().then_some(message);
    }
}
impl Tracker {
    pub(super) fn open_storage(&mut self) {
        if let Some(store) = &self.store {
            let mut panel = Panel::default();
            panel.refresh(store);
            self.storage_panel = Some(panel);
        }
    }
    pub(super) fn storage_dialog(&mut self, ctx: &Context, today: NaiveDate) {
        let Some(mut panel) = self.storage_panel.take() else {
            return;
        };
        let (Some(store), Some(doc)) = (&mut self.store, &self.document) else {
            return;
        };
        let mut backup = false;
        let mut close = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        egui::Modal::new(egui::Id::new("storage_settings")).show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width() - 80.).min(560.));
            ui.heading(tr(ui, "Storage settings"));
            ui.separator();
            egui::ScrollArea::vertical()
                .max_height(ctx.content_rect().height() - 160.)
                .show(ui, |ui| {
                    ui.strong(tr(ui, "Data location"));
                    if panel.size.is_some() {
                        ui.weak(tr(ui, "Data available"));
                    }
                    ui.label(store.directory().display().to_string());
                    ui.horizontal_wrapped(|ui| {
                        if let Some(size) = panel.size {
                            ui.label(format!(
                                "{}  {}",
                                tr(ui, "Tracker and history"),
                                bytes(size)
                            ));
                        }
                        if let Some(free) = panel.free {
                            ui.separator();
                            ui.label(format!("{}  {}", tr(ui, "Available space"), bytes(free)));
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        if ui.button(tr(ui, "Open folder")).clicked() {
                            panel.report(open_folder(store.directory()), "Folder opened.");
                        }
                        if ui.button(tr(ui, "Refresh")).clicked() {
                            panel.error = None;
                            panel.message = None;
                            panel.refresh(store);
                        }
                        if ui.button(tr(ui, "Browse")).clicked()
                            && let Some(folder) = FileDialog::new()
                                .set_title(tr(ui, "Select an empty data folder."))
                                .pick_folder()
                        {
                            panel.destination = Some(folder);
                            panel.error = None;
                            panel.message = None;
                        }
                    });
                    if let Some(target) = &panel.destination {
                        ui.add_space(6.);
                        ui.strong(tr(ui, "Move data to"));
                        ui.label(target.display().to_string());
                        ui.label(tr(ui, MOVE_HINT));
                        ui.label(tr(
                            ui,
                            "Settings and the credential vault stay in your user profile.",
                        ));
                        let mut clear = false;
                        ui.horizontal_wrapped(|ui| {
                            if ui.button(tr(ui, "Move data")).clicked() {
                                let result = store.relocate(target, doc);
                                clear = result.is_ok();
                                panel.error = result.err().map(|e| e.to_string());
                                if clear {
                                    panel.message =
                                        Some("Verified. New saves use the selected folder.");
                                }
                            }
                            if ui.button(tr(ui, "Cancel")).clicked() {
                                clear = true;
                                panel.error = None;
                            }
                        });
                        if clear {
                            panel.destination = None;
                            panel.refresh(store);
                        }
                    } else {
                        ui.add_space(8.);
                        ui.separator();
                        ui.strong(tr(ui, "Backup location"));
                        ui.label(store.backup_folder().display().to_string());
                        #[cfg(windows)]
                        ui.weak(tr(
                            ui,
                            "Automatic backups use the daily-backups subfolder when enabled.",
                        ));
                        ui.horizontal_wrapped(|ui| {
                            if ui.button(tr(ui, "Choose backup folder")).clicked()
                                && let Some(path) = FileDialog::new().pick_folder()
                            {
                                panel.report(
                                    store.set_backup_folder(Some(path)),
                                    "Backup location saved.",
                                );
                            }
                            if store.custom_backup()
                                && ui.button(tr(ui, "Use data folder")).clicked()
                            {
                                panel.report(
                                    store.set_backup_folder(None),
                                    "Backup location saved.",
                                );
                            }
                        });
                    }
                    if let Some(error) = &panel.error {
                        ui.colored_label(ui.visuals().error_fg_color, tr(ui, error));
                    } else if let Some(message) = panel.message {
                        ui.strong(tr(ui, message));
                    }
                });
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                if ui.button(tr(ui, "Close")).clicked() {
                    close = true;
                }
                if panel.destination.is_none() && ui.button(tr(ui, "Backup now")).clicked() {
                    backup = true;
                }
            });
        });
        if backup {
            self.choose_output(false, today);
        } else if !close {
            self.storage_panel = Some(panel);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn storage_dialog_shows_location_and_actions_at_minimum_size() {
        let root = tempfile::tempdir().unwrap();
        let mut app = Tracker::empty(Preferences::default());
        app.store = Some(Store::open(root.path()).unwrap());
        app.document = Some(Document::default());
        let ctx = Context::default();
        crate::ui::khmer::install(&ctx);
        theme::configure(&ctx);
        for khmer in [false, true] {
            Preferences {
                khmer,
                ..Default::default()
            }
            .apply(&ctx);
            app.open_storage();
            let mut render = || {
                ctx.run(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(640., 480.),
                        )),
                        ..Default::default()
                    },
                    |ctx| {
                        app.storage_dialog(ctx, Local::now().date_naive());
                    },
                )
            };
            render();
            let output = render();
            for en in ["Storage settings", "Browse", "Backup now"] {
                let label = if khmer {
                    crate::ui::i18n::translate(en)
                } else {
                    en
                };
                if khmer {
                    assert_ne!(label, en)
                }
                assert!(output.shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Text(t) if t.galley.text()==label&&t.visual_bounding_rect().right()<=640.)),"{label}");
            }
        }
    }
}
