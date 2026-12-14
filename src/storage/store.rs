mod location;
use crate::domain::document::Document;
#[cfg(test)]
use crate::domain::{document::*, model::Ticket, views::Preset};
use std::{
    error::Error,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

const MAX_JSON_BYTES: u64 = 16 * 1024 * 1024;
const SIZE_ERROR: &str = "Tracker JSON exceeds the 16 MiB size limit.";

pub struct Store {
    #[cfg(windows)]
    pub encrypted: bool,
    path: PathBuf,
    profile: PathBuf,
    _lock: File,
    active_lock: Option<File>,
    locations: location::Locations,
}
impl Store {
    pub fn open(dir: &Path) -> Result<Self> {
        fs::create_dir_all(dir)?;
        let profile = dir.to_owned();
        let lock = location::lock(dir)?;
        let locations = location::Locations::read(dir)?;
        let dir = locations.data.as_deref().unwrap_or(&profile);
        let active_lock = if locations.data.is_some() {
            location::require_data(dir, locations.id)?;
            Some(location::lock(dir)?)
        } else {
            None
        };
        let path = dir.join("work-tracker.json");
        #[cfg(windows)]
        let encrypted = match File::open(dir.join("work-tracker.json")) {
            Ok(file) => {
                let mut prefix = Vec::new();
                file.take(8).read_to_end(&mut prefix)?;
                prefix == crate::storage::windows_security::MAGIC
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => false,
            Err(e) => return Err(e.into()),
        };
        Ok(Self {
            #[cfg(windows)]
            encrypted,
            path,
            profile,
            locations,
            active_lock,
            _lock: lock,
        })
    }
    pub fn load(&self) -> Result<Document> {
        self.check_location()?;
        match File::open(&self.path) {
            Ok(file) => Self::parse(file),
            Err(err) if self.active_lock.is_none() && err.kind() == io::ErrorKind::NotFound => {
                Ok(Document::default())
            }
            Err(err) => Err(err.into()),
        }
    }
    fn parse(file: File) -> Result<Document> {
        let metadata = file.metadata()?;
        if !metadata.is_file() {
            return Err("Choose a regular tracker JSON file.".into());
        }
        #[cfg(windows)]
        let limit = MAX_JSON_BYTES + 65536;
        #[cfg(not(windows))]
        let limit = MAX_JSON_BYTES;
        if metadata.len() > limit {
            return Err(SIZE_ERROR.into());
        }
        let mut bytes = Vec::new();
        file.take(limit + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > limit {
            return Err(SIZE_ERROR.into());
        }
        #[cfg(windows)]
        let decoded;
        #[cfg(windows)]
        let bytes =
            if let Some(cipher) = bytes.strip_prefix(crate::storage::windows_security::MAGIC) {
                decoded = crate::storage::windows_security::transform(cipher, false)?;
                decoded.as_slice()
            } else {
                bytes.as_slice()
            };
        if bytes.len() as u64 > MAX_JSON_BYTES {
            return Err(SIZE_ERROR.into());
        }
        #[cfg(not(windows))]
        let bytes = bytes.as_slice();
        let document: Document = serde_json::from_slice(bytes)?;
        document.validate()?;
        Ok(document)
    }
    pub fn save(&self, document: &Document) -> Result<()> {
        self.check_location()?;
        document.validate()?;
        #[cfg(windows)]
        if self.encrypted {
            return Self::write_encrypted(&self.path, document);
        }
        write_document(&self.path, document)
    }
    #[cfg(windows)]
    fn write_encrypted(path: &Path, document: &Document) -> Result<()> {
        let plain = zeroize::Zeroizing::new(serde_json::to_vec_pretty(document)?);
        if plain.len() as u64 > MAX_JSON_BYTES {
            return Err(SIZE_ERROR.into());
        }
        let bytes = crate::storage::windows_security::transform(&plain, true)?;
        write_atomic(path, |file| {
            file.write_all(crate::storage::windows_security::MAGIC)?;
            file.write_all(&bytes)?;
            Ok(())
        })
    }

    #[cfg(windows)]
    pub fn change_encryption(&mut self, document: &Document, enabled: bool) -> Result<()> {
        document.validate()?;
        self.check_location()?;
        if enabled {
            Self::write_encrypted(&self.path, document)?;
        } else {
            write_document(&self.path, document)?;
        }
        self.encrypted = enabled;
        Ok(())
    }

    #[cfg(any(windows, test))]
    pub fn daily_backup(&self, today: chrono::NaiveDate, keep: usize) -> Result<()> {
        if !self.path.try_exists()? {
            return Ok(());
        }
        self.check_location()?;
        let dir = self.backup_folder().join("daily-backups");
        match fs::create_dir(&dir) {
            Ok(()) => (),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
            Err(e) => return Err(e.into()),
        };
        if !fs::symlink_metadata(&dir)?.is_dir()
            || dir.canonicalize()?.parent() != Some(self.backup_folder().canonicalize()?.as_path())
        {
            return Err("Invalid daily backup directory.".into());
        }
        let target = dir.join(format!("daily-{today}.json"));
        if !target.try_exists()? {
            self.backup(&target)?;
        }
        let mut files = Vec::new();
        for item in fs::read_dir(&dir)? {
            let item = item?;
            if !item.file_type()?.is_file() {
                continue;
            }
            let name = item.file_name();
            if let Some(date) = name
                .to_str()
                .and_then(|s| s.strip_prefix("daily-"))
                .and_then(|s| s.strip_suffix(".json"))
                && let Ok(day) = chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d")
                && day.to_string() == date
            {
                files.push((day, item.path()));
            }
        }
        files.sort_unstable();
        let expired = files.len().saturating_sub(keep.clamp(1, 90));
        for (_, path) in files.into_iter().take(expired) {
            fs::remove_file(path)?;
        }
        Ok(())
    }

    pub fn check_target(&self, path: &Path) -> Result<()> {
        let directory = path
            .parent()
            .ok_or("Choose a file in a folder.")?
            .canonicalize()?;
        if (directory == self.directory().canonicalize()?
            || directory == self.profile.canonicalize()?)
            && path.file_name().is_some_and(|name| {
                let name = name.to_string_lossy();
                name.eq_ignore_ascii_case("work-tracker.json")
                    || name.eq_ignore_ascii_case("writer.lock")
                    || name.eq_ignore_ascii_case(location::CONFIG)
                    || name.eq_ignore_ascii_case(location::ID_FILE)
                    || name.eq_ignore_ascii_case(crate::storage::VAULT_FILE)
                    || name.eq_ignore_ascii_case(super::preferences::FILE_NAME)
                    || name.eq_ignore_ascii_case(crate::storage::history::HISTORY_FILE)
            })
        {
            return Err("Choose a file outside the tracker’s reserved data files.".into());
        }
        if path.exists() && self.path.exists() && same_file::is_same_file(path, &self.path)? {
            return Err("Choose a file other than the live tracker data.".into());
        }
        let vault = self.profile.join(crate::storage::VAULT_FILE);
        if path.exists() && vault.exists() && same_file::is_same_file(path, vault)? {
            return Err("Choose a file other than the credential vault.".into());
        }
        Ok(())
    }
    pub fn backup(&self, destination: &Path) -> Result<()> {
        self.check_target(destination)?;
        let mut document = self.load()?;
        // A restored snapshot must not count time spent in storage.
        if let Some(t) = &mut document.productivity.timer
            && t.since.is_some()
        {
            t.toggle(chrono::Local::now().timestamp());
        }
        let document = Document {
            draft: None,
            ..document
        };
        #[cfg(windows)]
        if self.encrypted {
            return Self::write_encrypted(destination, &document);
        }
        write_document(destination, &document)
    }
    pub fn read_backup(&self, source: &Path) -> Result<Document> {
        self.check_target(source)?;
        let document = Self::parse(File::open(source)?)?;
        let document = Document {
            draft: None,
            ..document
        };
        Ok(document)
    }
    pub fn restore(&self, document: &Document) -> Result<()> {
        document.validate()?;
        match File::open(&self.path) {
            Ok(mut current) => {
                let mut recovery = tempfile::Builder::new()
                    .prefix("recovery-")
                    .suffix(".json")
                    .tempfile_in(self.path.parent().unwrap())?;
                io::copy(&mut current, &mut recovery)?;
                recovery.as_file().sync_all()?;
                recovery.keep()?;
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => (),
            Err(err) => return Err(err.into()),
        }
        self.save(document)
    }
}

fn write_document(path: &Path, document: &Document) -> Result<()> {
    write_atomic(path, |file| {
        serde_json::to_writer_pretty(&mut *file, document)?;
        if file.metadata()?.len() > MAX_JSON_BYTES {
            return Err(SIZE_ERROR.into());
        }
        Ok(())
    })
}

pub fn write_atomic(path: &Path, write: impl FnOnce(&mut File) -> Result<()>) -> Result<()> {
    let parent = path.parent().ok_or("Choose a file in a folder.")?;
    let mut temp = NamedTempFile::new_in(parent)?;
    write(temp.as_file_mut())?;
    temp.flush()?;
    temp.as_file().sync_all()?;
    temp.persist(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovered_date_only_draft_is_not_pristine() {
        let mut doc = Document::default();
        let start = chrono::Local::now().date_naive();
        let mut ticket = Ticket::new(doc.next_ticket_key, start);
        assert!(doc.matches_original(&ticket, Some(start)));
        ticket.start = start.succ_opt().unwrap();
        assert!(!doc.matches_original(&ticket, Some(start)));
        assert!(!doc.matches_original(&ticket, None));
        doc.tickets.push(ticket.clone());
        assert!(doc.matches_original(&ticket, None));
    }

    #[test]
    fn windows_workflow_recovers_drafts_searches_and_restores_tickets() {
        use crate::domain::model::Priority;
        let directory = tempfile::tempdir().unwrap();
        let store = Store::open(directory.path()).unwrap();
        let mut doc = Document::default();
        let mut ticket = Ticket::new(1, chrono::Local::now().date_naive());
        ticket.id = "INC-101".into();
        ticket.description = "Test".into();
        ticket.append_log("Investigated settlement", Default::default());
        let mut old = serde_json::to_value(&ticket).unwrap();
        old.as_object_mut().unwrap().remove("priority");
        let legacy: Ticket = serde_json::from_value(old).unwrap();
        assert_eq!(legacy.priority, Priority::Normal);
        ticket.priority = Priority::High;
        ticket.set_status("Blocked");
        assert_eq!(ticket.status(), "Blocked");
        assert!(ticket.matches_search("settlement"));
        assert!(ticket.matches_search("high"));
        ticket.set_status("Completed");
        assert_eq!(ticket.progress, 100);
        doc.tickets.push(ticket.clone());
        doc.next_ticket_key = 2;
        ticket.description.clear();
        doc.draft = Some(Box::new(TicketDraft {
            work: Default::default(),
            ticket,
            note: "pending".into(),
            quick: false,
        }));
        store.save(&doc).unwrap();
        let mut loaded = store.load().unwrap();
        assert_eq!(loaded.draft.take().unwrap().note, "pending");
        assert_eq!(loaded.tickets[0].description, "Test");
        loaded.move_ticket(1, false).unwrap();
        store.save(&loaded).unwrap();
        let backup = directory.path().join("backup.json");
        store.backup(&backup).unwrap();
        let mut restored = store.read_backup(&backup).unwrap();
        assert!(restored.tickets.is_empty());
        restored.move_ticket(1, true).unwrap();
        assert_eq!(restored.tickets[0].status(), "Completed");
        assert_eq!(restored.tickets[0].development_log.len(), 1);
    }

    #[test]
    fn restored_windows_backup_preserves_ticket_fields_and_time_only_work() {
        use crate::domain::model::{Category, Priority, Work};
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path()).unwrap();
        let date = chrono::Local::now().date_naive();
        let mut ticket = Ticket::new(1, date);
        ticket.id = "CHG-1".into();
        ticket.description = "Release".into();
        ticket.priority = Priority::High;
        ticket.progress = 100;
        ticket.completed_on = Some(date);
        ticket.deployment = Some(date);
        ticket.plan.version = "2.0".into();
        ticket.record_deployment(false);
        ticket.append_log(
            "",
            Work {
                category: Category::Testing,
                minutes: 45,
            },
        );
        let entry = &ticket.development_log[0];
        let report_date = entry.timestamp.date_naive();
        let mut recycled = ticket.clone();
        recycled.key = 2;
        recycled.id = "CHG-2".into();
        let document = Document {
            tickets: vec![ticket],
            recycled: vec![recycled],
            next_ticket_key: 3,
            modules: vec!["Custom".into()],
            overdue_history: [(date, 7)].into(),
            ..Default::default()
        };
        let original = serde_json::to_value(&document).unwrap();
        let incoming = dir.path().join("windows.json");
        fs::write(&incoming, serde_json::to_vec(&original).unwrap()).unwrap();
        store
            .restore(&store.read_backup(&incoming).unwrap())
            .unwrap();
        let loaded = store.load().unwrap();
        assert!(
            crate::domain::status_update::daily_logs(&loaded.tickets, report_date)
                .contains("0 h 45 min")
        );
        let outgoing = dir.path().join("round-trip.json");
        store.backup(&outgoing).unwrap();
        let result: serde_json::Value =
            serde_json::from_slice(&fs::read(outgoing).unwrap()).unwrap();
        assert_eq!(original, result);
    }

    #[test]
    fn daily_backups_rotate_only_managed_names_and_keep_overdue_observations() {
        let root = tempfile::tempdir().unwrap();
        let store = Store::open(root.path()).unwrap();
        let first = chrono::NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        let mut doc = Document::default();
        let mut ticket = Ticket::new(1, first);
        ticket.id = "INC-1".into();
        ticket.description = "Example".into();
        ticket.due = Some(first);
        doc.tickets.push(ticket);
        doc.next_ticket_key = 2;
        for offset in 0..3 {
            let date = first + chrono::Days::new(offset);
            doc.observe_overdue(date);
            store.save(&doc).unwrap();
            store.daily_backup(date, 2).unwrap();
            std::fs::write(root.path().join("daily-backups/manual.json"), b"keep").unwrap();
        }
        let dir = root.path().join("daily-backups");
        assert!(!dir.join("daily-2026-12-01.json").exists());
        assert!(dir.join("manual.json").exists());
        let restored = store
            .read_backup(&dir.join("daily-2026-12-03.json"))
            .unwrap();
        assert_eq!(restored.overdue_history[&first], 0);
        assert_eq!(restored.overdue_history[&(first + chrono::Days::new(1))], 1);
    }

    #[test]
    fn reject_unsafe_backups_before_replacing_live_data() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path()).unwrap();
        store.save(&Document::default()).unwrap();
        let before = fs::read(&store.path).unwrap();
        let path = dir.path().join("incoming.json");
        let reject = |doc: &Document| {
            fs::write(&path, serde_json::to_vec(doc).unwrap()).unwrap();
            assert!(store.read_backup(&path).is_err());
            assert!(store.restore(doc).is_err());
            assert_eq!(fs::read(&store.path).unwrap(), before);
        };
        let mut doc = Document {
            modules: (0..MAX_MODULES).map(|n| n.to_string()).collect(),
            ..Default::default()
        };
        doc.modules[0] = "ក".repeat(MAX_MODULE_CHARS);
        doc.validate().unwrap();
        doc.modules.push("extra".into());
        reject(&doc);
        doc.modules.pop();
        doc.modules[0].push('ក');
        reject(&doc);
        doc.modules.clear();
        let mut ticket = Ticket::new(1, chrono::Local::now().date_naive());
        ticket.id = "INC1".into();
        ticket.description = "Example".into();
        doc.next_ticket_key = 2;
        for index in 0..3 {
            let mut bad = ticket.clone();
            match index {
                0 => bad.start = chrono::NaiveDate::MIN,
                1 => bad.due = Some(chrono::NaiveDate::MAX),
                _ => bad.deployment = Some(chrono::NaiveDate::MAX),
            }
            doc.tickets = vec![bad];
            reject(&doc);
        }
    }

    #[test]
    fn legacy_module_round_trips_but_new_long_names_are_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path()).unwrap();
        let mut ticket = Ticket::new(1, chrono::Local::now().date_naive());
        ticket.id = "INC1".into();
        ticket.description = "Legacy".into();
        ticket.module = "ក".repeat(MAX_MODULE_CHARS);
        ticket.validate_edit(&[]).unwrap();
        ticket.module.push('ក');
        assert!(ticket.validate_edit(&[]).is_err());
        let doc = Document {
            next_ticket_key: 2,
            tickets: vec![ticket.clone()],
            ..Default::default()
        };
        let path = dir.path().join("legacy.json");
        fs::write(&path, serde_json::to_vec(&doc).unwrap()).unwrap();
        store.restore(&store.read_backup(&path).unwrap()).unwrap();
        let loaded = store.load().unwrap();
        assert_eq!(loaded.tickets[0].module, ticket.module);
        ticket.progress = 25;
        ticket.validate_edit(&loaded.tickets).unwrap();
        ticket.module.push('x');
        assert!(ticket.validate_edit(&loaded.tickets).is_err());
    }

    #[test]
    fn rename_updates_all_tickets_and_blocks_deleting_used_modules() {
        let mut doc = Document::default();
        for module in ["Payment", "Payment", "Customer", "Legacy"] {
            let mut ticket = Ticket::new(doc.next_ticket_key, chrono::Local::now().date_naive());
            ticket.id = ticket.key.to_string();
            ticket.description = "Example".into();
            ticket.module = module.into();
            doc.tickets.push(ticket);
            doc.next_ticket_key += 1;
        }
        let mut edits = doc.module_edits();
        assert!(edits[0].in_use && !edits[1].in_use);
        edits[0].name = "Payment".into();
        edits[2].name = "Customer".into();
        edits.remove(1);
        let updated = doc.edited_modules(&edits).unwrap();
        assert_eq!(
            updated
                .tickets
                .iter()
                .map(|t| t.module.as_str())
                .collect::<Vec<_>>(),
            ["Customer", "Customer", "Payment", "Legacy"]
        );
        edits.remove(1);
        assert!(doc.edited_modules(&edits).is_err());
        assert_eq!(doc.tickets[0].module, "Payment");
    }

    #[test]
    fn module_settings_upgrade_and_persist() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path()).unwrap();
        fs::write(
            &store.path,
            br#"{"schema_version":1,"next_ticket_key":1,"tickets":[],"presets":[]}"#,
        )
        .unwrap();
        let mut doc = store.load().unwrap();
        assert_eq!(doc.modules.len(), 6);
        doc.modules[0] = "Client".into();
        doc.modules.remove(1);
        doc.modules.push("Loan".into());
        store.save(&doc).unwrap();
        doc.modules.push("loan".into());
        assert!(store.save(&doc).is_err());
        assert_eq!(
            store.load().unwrap().modules,
            [
                "Client", "Payment", "WriteOff", "Account", "Deposits", "Loan"
            ]
        );
        doc.modules.clear();
        store.save(&doc).unwrap();
        assert!(store.load().unwrap().modules.is_empty());
    }

    #[test]
    fn ticket_exports_reserve_the_credential_vault_path() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path()).unwrap();
        let vault = dir.path().join(crate::storage::VAULT_FILE);
        assert!(store.check_target(&vault).is_err());
        fs::write(&vault, b"placeholder").unwrap();
        let alias = dir.path().join("alias.json");
        fs::hard_link(vault, &alias).unwrap();
        assert!(store.check_target(&alias).is_err());
        assert!(store.check_target(&dir.path().join("tickets.csv")).is_ok());
    }

    #[test]
    fn json_size_limit_preserves_the_live_document() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path()).unwrap();
        store.save(&Document::default()).unwrap();
        let saved = fs::read(&store.path).unwrap();
        let backup = dir.path().join("backup.json");
        File::create(&backup)
            .unwrap()
            .set_len(MAX_JSON_BYTES + 1)
            .unwrap();
        assert_eq!(
            store.read_backup(&backup).err().unwrap().to_string(),
            SIZE_ERROR
        );

        let mut ticket = Ticket::new(1, chrono::Local::now().date_naive());
        ticket.id = "CHG-1".into();
        ticket.description = "Deployment".into();
        ticket.remark = "x".repeat(MAX_JSON_BYTES as usize);
        let document = Document {
            next_ticket_key: 2,
            tickets: vec![ticket],
            ..Document::default()
        };
        assert_eq!(store.save(&document).err().unwrap().to_string(), SIZE_ERROR);
        assert_eq!(fs::read(&store.path).unwrap(), saved);
    }

    #[test]
    fn backup_rejects_normalized_duplicate_ids_with_distinct_keys() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path()).unwrap();
        let mut ticket = Ticket::new(1, chrono::Local::now().date_naive());
        ticket.id = "INC-É".into();
        ticket.description = "Review".into();
        let mut duplicate = ticket.clone();
        duplicate.key = 2;
        duplicate.id = " inc-é ".into();
        let document = Document {
            next_ticket_key: 3,
            tickets: vec![ticket, duplicate],
            ..Document::default()
        };
        let backup = dir.path().join("backup.json");
        write_document(&backup, &document).unwrap();
        assert_eq!(
            store.read_backup(&backup).err().unwrap().to_string(),
            "This Ticket ID already exists."
        );
    }

    #[test]
    fn backup_restore_preserves_data_and_rejects_second_writer() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path()).unwrap();
        assert!(Store::open(dir.path()).is_err());
        let mut document = store.load().unwrap();
        assert!(document.tickets.is_empty());
        let mut ticket = Ticket::new(1, chrono::Local::now().date_naive());
        ticket.id = "CHG-1".into();
        ticket.description = "Deployment".into();
        ticket.details = crate::domain::model::Details::new(true);
        if let crate::domain::model::Details::Change { checklist, .. } = &mut ticket.details {
            checklist[0] = crate::domain::model::Step::Done;
        }
        document.tickets.push(ticket);
        document.next_ticket_key = 2;
        let mut state =
            crate::domain::views::ViewState::new(crate::domain::views::View::Deployments);
        state.filters[0].min = "CHG".into();
        document.presets.push(Preset {
            name: "Release schedule".into(),
            state,
        });
        store.save(&document).unwrap();
        let backup = dir.path().join("backup.json");
        store.backup(&backup).unwrap();
        let dir2 = tempfile::tempdir().unwrap();
        let restored = Store::open(dir2.path()).unwrap();
        restored
            .restore(&store.read_backup(&backup).unwrap())
            .unwrap();
        assert_eq!(restored.load().unwrap().tickets[0].id, "CHG-1");
        let restored_document = restored.load().unwrap();
        let readiness = restored_document.tickets[0].details.readiness();
        assert!(readiness.starts_with("Pending"));
        assert!(!readiness.contains("Package ready"));
        assert_eq!(restored_document.presets[0].name, "Release schedule");
        assert_eq!(restored_document.presets[0].state.filters[0].min, "CHG");
        fs::write(&store.path, b"corrupt").unwrap();
        assert!(store.load().is_err());
        store.restore(&document).unwrap();
        assert!(
            fs::read_dir(dir.path())
                .unwrap()
                .flatten()
                .any(|entry| entry.file_name().to_string_lossy().starts_with("recovery-"))
        );
        fs::write(
            &backup,
            br#"{"schema_version":99,"next_ticket_key":1,"tickets":[],"presets":[]}"#,
        )
        .unwrap();
        assert!(store.read_backup(&backup).is_err());
    }

    #[test]
    fn interrupted_write_leaves_existing_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("data");
        fs::write(&path, b"original").unwrap();
        assert!(
            write_atomic(&path, |file| {
                file.write_all(b"partial")?;
                Err("failure".into())
            })
            .is_err()
        );
        assert_eq!(fs::read(path).unwrap(), b"original");
    }
}
