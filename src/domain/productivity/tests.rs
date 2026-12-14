use super::*;
use crate::domain::document::Document;
use chrono::NaiveDate;
fn day(m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, m, d).unwrap()
}
fn tracker() -> Document {
    let mut doc = Document::default();
    let mut t = Ticket::new(1, day(1, 1));
    t.id = "T-1".into();
    t.description = "Review".into();
    t.due = Some(day(2, 1));
    doc.upsert_ticket(t, day(1, 1)).unwrap();
    doc
}
#[test]
fn old_documents_and_note_search() {
    let mut doc: Document = serde_json::from_str(
        r#"{"schema_version":1,"next_ticket_key":1,"tickets":[],"presets":[]}"#,
    )
    .unwrap();
    assert!(doc.productivity.notes.is_empty());
    doc.productivity.notes.push(Note {
        title: "Release".into(),
        tags: "WAR".into(),
        body: "កម្ពុជា".into(),
        category: "Ops".into(),
        ..Default::default()
    });
    let loaded: Document = serde_json::from_slice(&serde_json::to_vec(&doc).unwrap()).unwrap();
    assert!(loaded.productivity.notes[0].matches("ops war កម្ពុជា"));
    assert!(!loaded.productivity.notes[0].matches("release staging"));
}
#[test]
fn month_end_is_anchored_and_never_duplicated() {
    let mut doc = tracker();
    doc.productivity.schedules.push(Schedule {
        title: "Monthly".into(),
        start: day(1, 31),
        frequency: Frequency::Monthly,
        paused: false,
        last: None,
        resumed: None,
    });
    assert!(doc.generate(day(3, 1)).unwrap());
    assert_eq!(doc.tickets[1].start, day(2, 28));
    assert!(!doc.generate(day(3, 30)).unwrap());
    doc.productivity.schedules[0].paused = true;
    assert!(!doc.generate(day(3, 31)).unwrap());
    doc.productivity.schedules[0].paused = false;
    assert!(doc.generate(day(3, 31)).unwrap());
    assert_eq!(doc.tickets[2].start, day(3, 31));
    assert_eq!(doc.next_ticket_key, 4);
    doc.validate().unwrap();
}
#[test]
fn snooze_and_dismiss_apply_to_one_due_date() {
    let mut doc = tracker();
    let now = day(2, 1).and_hms_opt(9, 0, 0).unwrap();
    let id = doc.alerts(now)[0].id;
    doc.respond(id, Some(now + chrono::Duration::minutes(10)));
    assert!(doc.alerts(now).is_empty());
    assert_eq!(doc.alerts(now + chrono::Duration::minutes(10)).len(), 1);
    doc.respond(id, None);
    assert!(doc.alerts(now).is_empty());
    doc.tickets[0].due = Some(day(1, 31));
    assert_eq!(doc.alerts(now).len(), 1);
    doc.tickets[0].progress = 100;
    assert!(doc.alerts(now).is_empty());
}
#[test]
fn timer_excludes_pause_and_logs_once_after_reload() {
    let mut doc = tracker();
    doc.start_timer(1, 100).unwrap();
    assert!(doc.start_timer(1, 110).is_err());
    assert!(doc.move_ticket(1, false).is_err());
    doc.productivity.timer.as_mut().unwrap().toggle(160);
    let mut doc: Document = serde_json::from_slice(&serde_json::to_vec(&doc).unwrap()).unwrap();
    let timer = doc.productivity.timer.as_mut().unwrap();
    assert_eq!(timer.elapsed(900), 60);
    timer.toggle(900);
    doc.stop_timer(960).unwrap();
    assert!(doc.stop_timer(960).is_err());
    assert_eq!(doc.tickets[0].development_log.len(), 1);
    assert_eq!(doc.tickets[0].development_log[0].work.minutes, 2);
    assert!(doc.productivity.timer.is_none());
}

#[test]
fn backup_pauses_timer_without_changing_live_timer() {
    let mut doc = tracker();
    doc.start_timer(1, Local::now().timestamp() - 120).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let store = crate::storage::store::Store::open(dir.path()).unwrap();
    store.save(&doc).unwrap();
    let backup = dir.path().join("backup.json");
    store.backup(&backup).unwrap();
    let saved = store
        .read_backup(&backup)
        .unwrap()
        .productivity
        .timer
        .unwrap();
    assert!(saved.since.is_none());
    assert!(saved.elapsed(i64::MAX) >= 120);
    assert!(
        store
            .load()
            .unwrap()
            .productivity
            .timer
            .unwrap()
            .since
            .is_some()
    );
}

#[test]
fn editable_banking_folders_move_notes_and_preserve_siblings() {
    let mut p = Productivity::default();
    let l3 = "Coding › L3";
    assert!(p.folders.contains(&"Functional › Payment".into()));
    assert!(
        p.folders
            .contains(&"Coding › TAFJ Componentization › Java Hooks".into())
    );
    let custom = p.save_folder("", l3, "  My snippets ").unwrap();
    let sibling = p.save_folder("", "Coding", "L30").unwrap();
    p.notes.push(Note {
        title: "Example".into(),
        category: custom,
        ..Default::default()
    });
    assert!(
        p.save_folder(l3, "Coding › L3 › Routines", "Moved")
            .is_err()
    );
    assert!(p.save_folder("", "Coding", "l3").is_err());
    assert!(p.save_folder("", "Coding", " ").is_err());
    assert!(p.remove_folder(l3).is_err());
    p.save_folder(l3, "Personal Notes", "Routine library")
        .unwrap();
    assert_eq!(
        p.notes[0].category,
        "Personal Notes › Routine library › My snippets"
    );
    assert!(p.notes[0].matches("routine snippets"));
    assert!(p.folders.contains(&sibling));
    assert!(
        p.remove_folder("Personal Notes › Routine library › My snippets")
            .is_err()
    );
    p.remove_folder("Coding › XML / XSD / WSDL").unwrap();
    let saved: Productivity = serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
    assert!(
        !saved
            .folders
            .iter()
            .any(|n| n == "Coding › XML / XSD / WSDL")
    );
    assert_eq!(saved.notes[0].category, p.notes[0].category);
}

#[test]
fn legacy_note_category_can_be_renamed_without_changing_body() {
    let mut p:Productivity=serde_json::from_str(r#"{"notes":[{"title":"R","category":"Old / Ops","body":"source","tags":"","favorite":true,"ticket":null}]}"#).unwrap();
    assert!(p.folder_list().iter().any(|s| *s == "Old / Ops"));
    p.save_folder("Old / Ops", "Coding", "Operations").unwrap();
    assert_eq!(p.notes[0].category, "Coding › Operations");
    assert_eq!(p.notes[0].body, "source");
    assert!(p.notes[0].favorite);
}

#[test]
fn child_folders_keep_their_legacy_parent_when_last_note_moves() {
    let mut p = Productivity::default();
    p.notes.push(Note {
        category: "My old category".into(),
        ..Default::default()
    });
    p.save_folder("", "My old category", "New child").unwrap();
    p.notes[0].category = "Functional".into();
    assert!(p.folder_list().contains("My old category"));
}
