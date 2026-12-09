use crate::{model::Ticket, views::Preset};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    error::Error,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

const MAX_JSON_BYTES: u64 = 16 * 1024 * 1024;
const SIZE_ERROR: &str = "Tracker JSON exceeds the 16 MiB size limit.";

#[derive(Clone, Deserialize, Serialize)]
pub struct Document {
    schema_version: u32,
    pub next_ticket_key: u64,
    pub tickets: Vec<Ticket>,
    pub presets: Vec<Preset>,
}

impl Default for Document {
    fn default() -> Self {
        Self {
            schema_version: 1,
            next_ticket_key: 1,
            tickets: Vec::new(),
            presets: Vec::new(),
        }
    }
}
impl Document {
    fn validate(&self) -> Result<()> {
        if self.schema_version != 1 {
            return Err("Unsupported data format version.".into());
        }
        if self.next_ticket_key == 0 {
            return Err("Invalid next ticket key.".into());
        }
        let mut keys = HashSet::new();
        let mut ids = HashSet::new();
        for ticket in &self.tickets {
            if ticket.key == 0 || ticket.key >= self.next_ticket_key || !keys.insert(ticket.key) {
                return Err("Invalid or duplicate internal ticket key.".into());
            }
            ticket.validate_fields()?;
            if !ids.insert(ticket.normalized_id()) {
                return Err("This Ticket ID already exists.".into());
            }
        }
        let mut names = HashSet::new();
        for preset in &self.presets {
            let name = preset.name.trim().to_lowercase();
            if name.is_empty() || !names.insert(name) {
                return Err("Invalid or duplicate saved filter name.".into());
            }
        }
        Ok(())
    }
}

pub struct Store {
    path: PathBuf,
    _lock: File,
}
impl Store {
    pub fn open(dir: &Path) -> Result<Self> {
        fs::create_dir_all(dir)?;
        let lock = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(dir.join("writer.lock"))?;
        lock.try_lock()
            .map_err(|err| format!("Cannot lock the tracker data folder: {err}"))?;
        Ok(Self {
            path: dir.join("work-tracker.json"),
            _lock: lock,
        })
    }
    pub fn load(&self) -> Result<Document> {
        match File::open(&self.path) {
            Ok(file) => Self::parse(file),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Document::default()),
            Err(err) => Err(err.into()),
        }
    }
    fn parse(file: File) -> Result<Document> {
        let metadata = file.metadata()?;
        if !metadata.is_file() {
            return Err("Choose a regular tracker JSON file.".into());
        }
        if metadata.len() > MAX_JSON_BYTES {
            return Err(SIZE_ERROR.into());
        }
        let mut bytes = Vec::new();
        file.take(MAX_JSON_BYTES + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_JSON_BYTES {
            return Err(SIZE_ERROR.into());
        }
        let document: Document = serde_json::from_slice(&bytes)?;
        document.validate()?;
        Ok(document)
    }
    pub fn save(&self, document: &Document) -> Result<()> {
        document.validate()?;
        write_document(&self.path, document)
    }
    pub fn check_target(&self, path: &Path) -> Result<()> {
        let directory = path
            .parent()
            .ok_or("Choose a file in a folder.")?
            .canonicalize()?;
        if directory == self.path.parent().unwrap().canonicalize()?
            && path.file_name().is_some_and(|name| {
                let name = name.to_string_lossy();
                name.eq_ignore_ascii_case("work-tracker.json")
                    || name.eq_ignore_ascii_case("writer.lock")
                    || name.eq_ignore_ascii_case(crate::vault::FILE_NAME)
                    || name.eq_ignore_ascii_case(crate::preferences::FILE_NAME)
            })
        {
            return Err("Choose a file outside the tracker’s reserved data files.".into());
        }
        if path.exists() && self.path.exists() && same_file::is_same_file(path, &self.path)? {
            return Err("Choose a file other than the live tracker data.".into());
        }
        let vault = self.path.with_file_name(crate::vault::FILE_NAME);
        if path.exists() && vault.exists() && same_file::is_same_file(path, vault)? {
            return Err("Choose a file other than the credential vault.".into());
        }
        Ok(())
    }
    pub fn backup(&self, destination: &Path) -> Result<()> {
        self.check_target(destination)?;
        let document = self.load()?;
        write_document(destination, &document)
    }
    pub fn read_backup(&self, source: &Path) -> Result<Document> {
        self.check_target(source)?;
        Self::parse(File::open(source)?)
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
    fn ticket_exports_reserve_the_credential_vault_path() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path()).unwrap();
        let vault = dir.path().join(crate::vault::FILE_NAME);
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
        ticket.details = crate::model::Details::new(true);
        if let crate::model::Details::Change { checklist, .. } = &mut ticket.details {
            checklist[0] = crate::model::Step::Done;
        }
        document.tickets.push(ticket);
        document.next_ticket_key = 2;
        let mut state = crate::views::ViewState::new(crate::views::View::Deployments);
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
