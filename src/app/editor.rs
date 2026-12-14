use super::*;
impl Tracker {
    pub(super) fn start_editor(&mut self, ticket: Ticket, quick: bool, editing: bool) {
        self.editor = Some(Editor {
            #[cfg(windows)]
            initial_start: Some(ticket.start),
            ticket,
            quick,
            editing,
            preview: false,
            #[cfg(windows)]
            log_draft: String::new(),
            #[cfg(windows)]
            work: Default::default(),
            #[cfg(windows)]
            log_action: None,
            expanded_note: None,
            markdown_cache: CommonMarkCache::default(),
            change_type: None,
            error: String::new(),
        });
    }

    pub(super) fn save_ticket(&mut self, ticket: Ticket) -> Result<()> {
        let mut document = self
            .document
            .as_ref()
            .ok_or("No tracker data is loaded.")?
            .clone();
        document.upsert_ticket(ticket, Local::now().date_naive())?;
        self.save(document)
    }

    pub(super) fn editor(&mut self, ui: &mut Ui) {
        let Some(mut editor) = self.editor.take() else {
            return;
        };
        let mut close = false;
        let mut save = false;
        ui.heading(if editor.quick {
            format!("{} · {}", tr(ui, "Quick Update"), editor.ticket.id)
        } else if editor.ticket.id.is_empty() {
            tr(ui, "New Ticket").into()
        } else {
            editor.ticket.id.clone()
        });
        ui.horizontal(|ui| {
            if editor.editing {
                save = theme::primary(ui, tr(ui, "Save")).clicked();
                if !editor.quick {
                    ui.selectable_value(&mut editor.preview, false, tr(ui, "Write"));
                    ui.selectable_value(&mut editor.preview, true, tr(ui, "Preview"));
                }
            } else {
                if ui.button(tr(ui, "Edit")).clicked() {
                    editor.editing = true;
                }
                #[cfg(windows)]
                if ui.button(tr(ui, "Move to recycle bin")).clicked() {
                    let mut doc = self.document.as_ref().unwrap().clone();
                    match doc
                        .move_ticket(editor.ticket.key, false)
                        .and_then(|()| self.save(doc))
                    {
                        Ok(()) => close = true,
                        Err(err) => editor.error = err.to_string(),
                    }
                }
            }
            close |= ui
                .button(tr(ui, if editor.editing { "Cancel" } else { "Back" }))
                .clicked();
        });
        if !editor.error.is_empty() {
            ui.colored_label(ui.visuals().error_fg_color, tr(ui, &editor.error));
        }
        egui::ScrollArea::vertical()
            .id_salt((editor.ticket.key, editor.editing, editor.preview))
            .show(ui, |ui| {
                if editor.editing && !editor.preview {
                    if !editor.quick {
                        ui.label(
                            RichText::new(tr(
                                ui,
                                "Markdown is supported in descriptions and notes.",
                            ))
                            .small()
                            .weak(),
                        );
                    }
                    theme::glass(ui).show(ui, |ui| {
                        ticket_fields(
                            ui,
                            &mut editor,
                            #[cfg(windows)]
                            &self.document.as_ref().unwrap().modules,
                        )
                    });
                } else {
                    theme::glass(ui).show(ui, |ui| {
                        ticket_preview(ui, &editor.ticket, &mut editor.markdown_cache);
                        #[cfg(windows)]
                        markdown_section(
                            ui,
                            &mut editor.markdown_cache,
                            "Unsaved entry",
                            &editor.log_draft,
                        );
                    });
                }
            });
        #[cfg(windows)]
        if let Some(action) = editor.log_action.take() {
            let mut apply = false;
            let mut cancel = false;
            let mut action = action;
            let modal =
                egui::Modal::new(egui::Id::new(("edit_log", editor.ticket.key, action.index)))
                    .show(ui.ctx(), |ui| {
                        ui.set_width((ui.ctx().content_rect().width() - 80.).min(720.));
                        let editing = action.replacement.is_some();
                        ui.heading(tr(
                            ui,
                            if editing {
                                "Edit entry"
                            } else {
                                "Delete entry?"
                            },
                        ));
                        if let Some(work) = &mut action.work {
                            work_fields(ui, work);
                        }
                        if let Some(body) = &mut action.replacement {
                            let id = ui.make_persistent_id("log_body");
                            formatting_tools(ui, id, body);
                            egui::ScrollArea::vertical()
                                .max_height(ui.ctx().content_rect().height() * 0.48)
                                .show(ui, |ui| {
                                    ui.add(
                                        egui::TextEdit::multiline(body)
                                            .id(id)
                                            .desired_rows(8)
                                            .desired_width(ui.available_width()),
                                    );
                                });
                        } else if let Some((_, body)) =
                            editor.ticket.log_entries().nth(action.index)
                        {
                            ui.add(egui::Label::new(body).truncate());
                        }
                        ui.label(tr(ui, "Save the ticket to keep changes."));
                        ui.horizontal(|ui| {
                            let valid = action.replacement.as_ref().is_none_or(|body| {
                                !body.trim().is_empty()
                                    || action.work.is_some_and(|work| work.minutes > 0)
                            });
                            apply = ui
                                .add_enabled(
                                    valid,
                                    egui::Button::new(tr(
                                        ui,
                                        if editing { "Apply" } else { "Delete" },
                                    )),
                                )
                                .clicked();
                            cancel = ui.button(tr(ui, "Cancel")).clicked();
                        });
                    });
            if apply {
                if let Some(work) = action.work {
                    let slot = action.index - usize::from(!editor.ticket.remark.is_empty());
                    editor.ticket.development_log[slot].work = work;
                }
                editor
                    .ticket
                    .change_log_entry(action.index, action.replacement);
            } else if !cancel && !modal.should_close() {
                editor.log_action = Some(action);
            }
        }
        if let Some(change) = editor.change_type {
            let mut cancel = false;
            egui::Modal::new(egui::Id::new("ticket_type")).show(ui.ctx(), |ui| {
                ui.heading(tr(ui,"Change ticket type?"));
                ui.label(tr(ui,"The notes and checklist specific to the current type will be cleared. Business Flow will be kept."));
                ui.horizontal(|ui| {
                    if ui.button(tr(ui,"Change Type")).clicked() {
                        editor.ticket.details = Details::new(change);
                        cancel = true;
                    }
                    cancel |= ui.button(tr(ui,"Cancel")).clicked();
                });
            });
            if cancel {
                editor.change_type = None;
            }
        }
        if save {
            let ticket = editor.ticket.clone();
            #[cfg(windows)]
            let ticket = {
                let mut pending = ticket;
                pending.append_log(&editor.log_draft, editor.work);
                pending
            };
            match self.save_ticket(ticket) {
                Ok(()) => {
                    self.notice = Some((false, "Ticket saved.".into()));
                    close = true;
                }
                Err(error) => editor.error = error.to_string(),
            }
        }
        #[cfg(windows)]
        if editor.editing {
            if close
                && !save
                && self
                    .document
                    .as_ref()
                    .is_some_and(|doc| doc.draft.is_some())
            {
                let mut doc = self.document.as_ref().unwrap().clone();
                doc.draft = None;
                if let Err(err) = self.save(doc) {
                    editor.error = err.to_string();
                    close = false;
                }
            } else if !close {
                self.autosave(ui.ctx(), &mut editor);
            }
        }
        if !close {
            self.editor = Some(editor);
        }
    }
}
pub(super) fn text_field(ui: &mut Ui, label: &str, value: &mut String) {
    let caption = ui.label(tr(ui, label));
    ui.add(egui::TextEdit::singleline(value).desired_width(560.0))
        .labelled_by(caption.id);
}

pub(super) fn note_field(
    ui: &mut Ui,
    label: &'static str,
    value: &mut String,
    expanded: &mut Option<&'static str>,
) {
    let edit_id = ui.make_persistent_id((label, "expanded_note"));
    let caption = ui
        .horizontal(|ui| {
            let caption = ui.label(tr(ui, label));
            if ui.button(tr(ui, "Expand")).clicked() {
                *expanded = Some(label);
                ui.memory_mut(|memory| memory.request_focus(edit_id));
            }
            caption
        })
        .inner;
    let width = ui.available_width().min(920.0);
    #[cfg(windows)]
    formatting_tools(ui, edit_id.with("inline"), value);
    let input = egui::TextEdit::multiline(value);
    #[cfg(windows)]
    let input = input.id(edit_id.with("inline"));
    ui.add(input.margin(10).desired_rows(5).desired_width(width))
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
        let heading = ui.heading(tr(ui, label));
        ui.horizontal_wrapped(|ui| {
            done = ui.button(tr(ui, "Done")).clicked();
            #[cfg(windows)]
            formatting_tools(ui, edit_id, value);
            #[cfg(not(windows))]
            if ui
                .button(tr(ui, "Code Block"))
                .on_hover_text(tr(ui, "Wrap the entire note in a Markdown code fence"))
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

#[cfg(any(windows, test))]
#[derive(Clone, Copy)]
pub(super) enum Format {
    Heading,
    Subheading,
    Bullets,
    Numbers,
    Code,
}

#[cfg(windows)]
fn formatting_tools(ui: &mut Ui, id: egui::Id, value: &mut String) {
    use egui::text::{CCursor, CCursorRange};
    ui.horizontal_wrapped(|ui| {
        for (label, format) in [
            ("Heading", Format::Heading),
            ("Subheading", Format::Subheading),
            ("Bullets", Format::Bullets),
            ("Numbered", Format::Numbers),
            ("Code Block", Format::Code),
        ] {
            if ui.button(tr(ui, label)).clicked() {
                let mut state = egui::TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
                let range = state
                    .cursor
                    .char_range()
                    .map(|r| r.as_sorted_char_range())
                    .unwrap_or_else(|| {
                        let end = value.chars().count();
                        end..end
                    });
                let caret = format_lines(value, range, format);
                state
                    .cursor
                    .set_char_range(Some(CCursorRange::one(CCursor::new(caret))));
                state.store(ui.ctx(), id);
                ui.memory_mut(|m| m.request_focus(id));
            }
        }
    });
}

#[cfg(any(windows, test))]
pub(super) fn format_lines(
    text: &mut String,
    range: std::ops::Range<usize>,
    format: Format,
) -> usize {
    // egui indexes Unicode characters. Rust string ranges use bytes.
    let byte = |n| text.char_indices().nth(n).map_or(text.len(), |(i, _)| i);
    let start = byte(range.start);
    let end = byte(range.end);
    let left = text[..start].rfind('\n').map_or(0, |i| i + 1);
    let right = if end > start && text[..end].ends_with('\n') {
        end - 1
    } else {
        text[end..].find('\n').map_or(text.len(), |i| end + i)
    };
    let lines = &text[left..right];
    let replacement = match format {
        Format::Code => fenced_code_block(lines),
        Format::Heading | Format::Subheading | Format::Bullets | Format::Numbers => {
            let mut n = 0;
            lines
                .split('\n')
                .map(|line| {
                    if line.is_empty() && !lines.is_empty() {
                        return String::new();
                    }
                    n += 1;
                    let body = line
                        .strip_prefix("# ")
                        .or_else(|| line.strip_prefix("## "))
                        .or_else(|| line.strip_prefix("- "))
                        .or_else(|| line.strip_prefix("* "))
                        .or_else(|| line.strip_prefix("+ "))
                        .or_else(|| {
                            line.split_once(". ")
                                .filter(|(prefix, _)| {
                                    !prefix.is_empty() && prefix.bytes().all(|b| b.is_ascii_digit())
                                })
                                .map(|(_, rest)| rest)
                        })
                        .unwrap_or(line);
                    match format {
                        Format::Heading => format!("# {body}"),
                        Format::Subheading => format!("## {body}"),
                        Format::Numbers => format!("{n}. {body}"),
                        Format::Bullets => format!("- {body}"),
                        Format::Code => unreachable!(),
                    }
                })
                .collect::<Vec<_>>()
                .join("\n")
        }
    };
    let offset = if matches!(format, Format::Code) {
        replacement.find('\n').unwrap() + 1 + lines.trim_end_matches('\n').chars().count()
    } else {
        replacement.chars().count()
    };
    let caret = text[..left].chars().count() + offset;
    text.replace_range(left..right, &replacement);
    caret
}

pub(super) fn fenced_code_block(text: &str) -> String {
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
            let caption = ui.label(tr(ui, label));
            if let Some(date) = value {
                ui.add(DatePickerButton::new(date)).labelled_by(caption.id);
                if ui.button(tr(ui, "Clear")).clicked() {
                    *value = None;
                }
            } else if ui.button(tr(ui, "Set")).clicked() {
                *value = Some(default);
            }
        })
    });
}

fn ticket_fields(ui: &mut Ui, editor: &mut Editor, #[cfg(windows)] modules: &[String]) {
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
        ComboBox::from_label(tr(ui, "Ticket Type"))
            .selected_text(tr(ui, t.details.label()))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut change, false, tr(ui, "Incident"));
                ui.selectable_value(&mut change, true, tr(ui, "Change"));
            });
        if change != (t.details.label() == "Change") {
            if t.details.populated() {
                editor.change_type = Some(change);
            } else {
                t.details = Details::new(change);
            }
        }
        #[cfg(windows)]
        ComboBox::from_label(tr(ui, "Module"))
            .width(180.0)
            .selected_text(if t.module.is_empty() {
                "—"
            } else {
                t.module.as_str()
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut t.module, String::new(), "—");
                for module in modules {
                    if ui.selectable_label(t.module == *module, module).clicked() {
                        t.module.clone_from(module);
                        ui.close();
                    }
                }
            });
        #[cfg(not(windows))]
        text_field(ui, "Module", &mut t.module);
        ui.horizontal(|ui| {
            let label = ui.label(tr(ui, "Start Date"));
            ui.add(DatePickerButton::new(&mut t.start))
                .labelled_by(label.id);
        });
        optional_date(ui, "Deployment Date", &mut t.deployment, t.start);
        #[cfg(windows)]
        deployment_center::plan_fields(ui, t, &mut editor.expanded_note);
    }
    optional_date(ui, "Due Date", &mut t.due, t.start);
    ui.add(
        egui::Slider::new(&mut t.progress, 0..=100)
            .text(tr(ui, "Progress"))
            .suffix("%"),
    );
    if t.progress == 100 {
        t.flag = Flag::None;
    }
    workspace::classification(ui, t);
    #[cfg(windows)]
    {
        ui.heading(tr(ui, "Development Log"));
        work_fields(ui, &mut editor.work);
        note_field(
            ui,
            "New entry",
            &mut editor.log_draft,
            &mut editor.expanded_note,
        );
        if !t.remark.is_empty() || !t.development_log.is_empty() {
            ui.collapsing(tr(ui, "Saved entries"), |ui| {
                if let Some(action) = log_history(ui, t, &mut editor.markdown_cache, true) {
                    editor.log_action = Some(action);
                }
            });
        }
    }
    #[cfg(not(windows))]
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
            ui.heading(tr(ui, "Deployment Checklist"));
            for (label, state) in CHECKLIST.into_iter().zip(checklist) {
                ComboBox::from_label(tr(ui, label))
                    .selected_text(tr(ui, state.label()))
                    .show_ui(ui, |ui| {
                        for step in [Step::Pending, Step::Done, Step::NotApplicable] {
                            ui.selectable_value(state, step, tr(ui, step.label()));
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

pub(super) fn ticket_preview(ui: &mut Ui, ticket: &Ticket, cache: &mut CommonMarkCache) {
    ui.vertical(|ui| {
        ui.set_max_width(ui.available_width().min(920.0));
        ui.horizontal_wrapped(|ui| {
            ui.strong(tr(ui, ticket.details.label()));
            {
                ui.label(format!(
                    "{} · {}",
                    tr(ui, "Priority"),
                    tr(ui, ticket.priority.label())
                ));
                ui.label(tr(ui, ticket.status()));
            }
            if !ticket.module.trim().is_empty() {
                ui.label(&ticket.module);
            }
            ui.label(format!("{}  {}%", tr(ui, "Progress"), ticket.progress));
            if ticket.flag != Flag::None {
                ui.label(tr(ui, ticket.flag.label()));
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("{}  {}", tr(ui, "Start Date"), ticket.start));
            if let Some(date) = ticket.due {
                ui.label(format!("{}  {date}", tr(ui, "Due Date")));
            }
            if let Some(date) = ticket.deployment {
                ui.label(format!("{}  {date}", tr(ui, "Deployment Date")));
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
                ui.heading(tr(ui, "Deployment Checklist"));
                for (label, state) in CHECKLIST.into_iter().zip(checklist) {
                    ui.label(format!("{} · {}", tr(ui, label), tr(ui, state.label())));
                }
            }
        }
        #[cfg(windows)]
        deployment_center::plan_preview(ui, ticket, cache);
        markdown_section(ui, cache, "Business Flow", &ticket.business_flow);
        #[cfg(windows)]
        if !ticket.remark.is_empty() || !ticket.development_log.is_empty() {
            ui.heading(tr(ui, "Development Log"));
            log_history(ui, ticket, cache, false);
        }
        #[cfg(not(windows))]
        markdown_section(ui, cache, "Remark", &ticket.log_text());
    });
}

#[cfg(windows)]
fn work_fields(ui: &mut Ui, work: &mut crate::domain::model::Work) {
    use crate::domain::model::Category::*;
    ui.horizontal_wrapped(|ui| {
        ComboBox::from_label(tr(ui, "Category"))
            .selected_text(tr(ui, work.category.label()))
            .show_ui(ui, |ui| {
                for category in [General, Investigation, Coding, Testing, Deployment, BugFix] {
                    ui.selectable_value(&mut work.category, category, tr(ui, category.label()));
                }
            });
        let caption = ui.label(tr(ui, "Time spent (minutes)"));
        ui.add(egui::DragValue::new(&mut work.minutes))
            .labelled_by(caption.id);
    });
}

#[cfg(windows)]
fn log_history(
    ui: &mut Ui,
    ticket: &Ticket,
    cache: &mut CommonMarkCache,
    editable: bool,
) -> Option<LogAction> {
    let mut action = None;
    for (index, (timestamp, body)) in ticket.log_entries().enumerate() {
        ui.push_id(("log", index), |ui| {
            ui.separator();
            ui.label(
                RichText::new(
                    timestamp
                        .as_deref()
                        .unwrap_or_else(|| tr(ui, "Original entry · undated")),
                )
                .strong(),
            );
            let work = index
                .checked_sub(usize::from(!ticket.remark.is_empty()))
                .and_then(|i| ticket.development_log.get(i))
                .map(|e| e.work);
            if let Some(work) = work {
                ui.label(format!(
                    "{} · {} {}",
                    tr(ui, work.category.label()),
                    work.minutes,
                    tr(ui, "min")
                ));
            }
            if editable {
                ui.horizontal(|ui| {
                    if ui.button(tr(ui, "Edit")).clicked() {
                        action = Some(LogAction {
                            index,
                            replacement: Some(body.to_owned()),
                            work,
                        });
                    }
                    if ui.button(tr(ui, "Delete")).clicked() {
                        action = Some(LogAction {
                            index,
                            replacement: None,
                            work: None,
                        });
                    }
                });
            }
            render_markdown(ui, cache, body);
        });
    }
    action
}

pub(super) fn markdown_section(ui: &mut Ui, cache: &mut CommonMarkCache, label: &str, text: &str) {
    if text.trim().is_empty() {
        return;
    }
    ui.add_space(8.0);
    ui.heading(tr(ui, label));
    ui.push_id(label, |ui| render_markdown(ui, cache, text));
}

pub(super) fn render_markdown(ui: &mut Ui, cache: &mut CommonMarkCache, text: &str) {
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
}
