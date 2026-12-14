use super::*;
use crate::storage::history::{HISTORY_FILE, read_history};
use serde::{Deserialize, Serialize};

pub(super) const CONFIG: &str = "storage.json";

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Locations {
    pub(super) data: Option<PathBuf>,
    backup: Option<PathBuf>,
    pub(super) id: Option<[u8; 16]>,
}

impl Locations {
    pub(super) fn read(profile: &Path) -> Result<Self> {
        let file = match File::open(profile.join(CONFIG)) {
            Ok(f) => f,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e.into()),
        };
        if file.metadata()?.len() > 256 * 1024 {
            return Err("Invalid storage settings.".into());
        }
        let settings: Self = serde_json::from_reader(file)?;
        if settings
            .data
            .iter()
            .chain(&settings.backup)
            .any(|p| !p.is_absolute())
        {
            return Err("Choose an absolute storage path.".into());
        }
        Ok(settings)
    }
    fn persist(&self, profile: &Path) -> Result<()> {
        write_atomic(&profile.join(CONFIG), |file| {
            serde_json::to_writer_pretty(file, self)?;
            Ok(())
        })
    }
}

pub(super) fn lock(dir: &Path) -> Result<File> {
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join("writer.lock"))?;
    lock.try_lock()
        .map_err(|e| format!("Cannot lock the tracker data folder {}. {e}", dir.display()))?;
    Ok(lock)
}
pub(super) const ID_FILE: &str = "location.id";
pub(super) fn require_data(dir: &Path, id: Option<[u8; 16]>) -> Result<()> {
    if !fs::symlink_metadata(dir.join("work-tracker.json")).is_ok_and(|m| m.is_file()) {
        return Err(format!(
            "Tracker data unavailable in {}. Reconnect the drive and retry.",
            dir.display()
        )
        .into());
    }
    let mut actual = [0; 16];
    if File::open(dir.join(ID_FILE))
        .and_then(|mut f| f.read_exact(&mut actual))
        .is_err()
        || Some(actual) != id
    {
        return Err("Storage changed. Reconnect the original drive and restart.".into());
    }
    Ok(())
}

// Only roll back files created by this migration, and only if the path still
// names the same file. The old store is held open through the config switch.
#[derive(Default)]
struct Migration {
    created: Vec<(PathBuf, File)>,
}
impl Drop for Migration {
    fn drop(&mut self) {
        for (path, file) in self.created.drain(..).rev() {
            if let (Ok(created), Ok(current)) = (
                same_file::Handle::from_file(file),
                same_file::Handle::from_path(&path),
            ) && created == current
            {
                let _ = fs::remove_file(path);
            }
        }
    }
}
impl Migration {
    // The destination is created only if it is still unused at publication time.
    fn copy_verified(&mut self, from: &Path, to: &Path, limit: u64) -> Result<()> {
        let metadata = fs::symlink_metadata(from)?;
        if !metadata.is_file() || metadata.len() > limit {
            return Err("Invalid source data file.".into());
        }
        let mut temp = NamedTempFile::new_in(to.parent().ok_or("Invalid destination.")?)?;
        let size = io::copy(&mut File::open(from)?.take(limit + 1), &mut temp)?;
        if size != metadata.len() {
            return Err("Source changed during migration.".into());
        }
        temp.as_file().sync_all()?;
        self.created
            .push((to.to_owned(), temp.persist_noclobber(to)?));
        let mut a = File::open(from)?;
        let mut b = File::open(to)?;
        let mut left = [0; 32768];
        let mut right = [0; 32768];
        loop {
            let count = a.read(&mut left)?;
            if count == 0 {
                break;
            }
            b.read_exact(&mut right[..count])?;
            if left[..count] != right[..count] {
                return Err("Copy verification failed.".into());
            }
        }
        if b.read(&mut right)? != 0 {
            return Err("Copy verification failed.".into());
        }
        Ok(())
    }
}
impl Store {
    pub fn directory(&self) -> &Path {
        self.path
            .parent()
            .expect("tracker always has a parent directory")
    }
    pub fn backup_folder(&self) -> &Path {
        self.locations
            .backup
            .as_deref()
            .unwrap_or_else(|| self.directory())
    }
    pub fn custom_backup(&self) -> bool {
        self.locations.backup.is_some()
    }
    pub fn configured_dir(profile: &Path) -> Result<PathBuf> {
        let config = Locations::read(profile)?;
        match config.data {
            Some(path) => {
                require_data(&path, config.id)?;
                Ok(path)
            }
            None => Ok(profile.to_owned()),
        }
    }
    pub fn check_location(&self) -> Result<()> {
        if let Some(lock) = &self.active_lock {
            require_data(self.directory(), self.locations.id)?;
            if same_file::Handle::from_file(lock.try_clone()?)?
                != same_file::Handle::from_path(self.directory().join("writer.lock"))?
            {
                return Err("Storage changed. Reconnect the original drive and restart.".into());
            }
        }
        Ok(())
    }
    pub fn bytes_used(&self) -> Result<u64> {
        self.check_location()?;
        let mut size = 0;
        for path in [&self.path, &self.directory().join(HISTORY_FILE)] {
            if path.try_exists()? {
                size += path.metadata()?.len();
            }
        }
        Ok(size)
    }
    pub fn set_backup_folder(&mut self, backup: Option<PathBuf>) -> Result<()> {
        if let Some(folder) = &backup {
            if !folder.is_absolute() || !folder.is_dir() {
                return Err("Backup folder unavailable.".into());
            }
            NamedTempFile::new_in(folder)?;
        }
        let config = Locations {
            backup,
            ..self.locations.clone()
        };
        config.persist(&self.profile)?;
        self.locations = config;
        Ok(())
    }
    pub fn relocate(&mut self, target: &Path, document: &Document) -> Result<()> {
        self.check_location()?;
        if !target.is_absolute() || !target.is_dir() || fs::read_dir(target)?.next().is_some() {
            return Err("Select an empty data folder.".into());
        }
        // Lock both folders until the copy, validation and profile switch have succeeded.
        let mut pending = Migration::default();
        let lock_path = target.join("writer.lock");
        let new_lock = File::create_new(&lock_path)?;
        pending.created.push((lock_path, new_lock.try_clone()?));
        new_lock.try_lock()?;
        let mut id = [0; 16];
        getrandom::fill(&mut id).map_err(|_| "Cannot identify the destination folder.")?;
        let id_path = target.join(ID_FILE);
        let mut marker = NamedTempFile::new_in(target)?;
        marker.write_all(&id)?;
        marker.as_file().sync_all()?;
        let file = marker.persist_noclobber(&id_path)?;
        pending.created.push((id_path, file));
        let destination = target.join("work-tracker.json");
        if !self.path.try_exists()? {
            self.save(document)?;
        }
        let current = self.load()?;
        if serde_json::to_vec(&current)? != serde_json::to_vec(document)? {
            return Err("Data changed on disk. Restart before moving.".into());
        }
        pending.copy_verified(&self.path, &destination, MAX_JSON_BYTES + 65536)?;
        let verified = Self::parse(File::open(&destination)?)?;
        if serde_json::to_vec(&verified)? != serde_json::to_vec(document)? {
            return Err("Copy verification failed.".into());
        }
        let history = self.directory().join(HISTORY_FILE);
        if history.try_exists()? {
            pending.copy_verified(&history, &target.join(HISTORY_FILE), 1024 * 1024)?;
            read_history(target)?;
        }
        require_data(target, Some(id))?;
        let config = Locations {
            id: Some(id),
            data: Some(target.to_owned()),
            ..self.locations.clone()
        };
        config.persist(&self.profile)?;
        self.locations = config;
        pending.created.clear();
        self.path = destination;
        self.active_lock = Some(new_lock);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::productivity::Note;

    #[test]
    fn move_verifies_and_reopens_without_relocating_secrets() -> Result<()> {
        let root = tempfile::tempdir()?;
        let profile = root.path().join("profile");
        let target = root.path().join("D drive");
        fs::create_dir(&target)?;
        let mut store = Store::open(&profile)?;
        let mut doc = Document::default();
        doc.productivity.notes.push(Note {
            title: "L3".into(),
            body: "ខ្មែរ".into(),
            ..Default::default()
        });
        store.save(&doc)?;
        let original = fs::read(&store.path)?;
        fs::write(profile.join("comparison-history.json"), br#"["release"]"#)?;
        fs::write(profile.join("credentials.vault"), b"private")?;
        store.relocate(&target, &doc)?;
        assert_eq!(fs::read(&store.path)?, original);
        assert_eq!(fs::read(profile.join("work-tracker.json"))?, original);
        assert_eq!(
            fs::read(target.join("comparison-history.json"))?,
            br#"["release"]"#
        );
        assert!(!target.join("credentials.vault").exists());
        assert!(
            store
                .check_target(&profile.join("credentials.vault"))
                .is_err()
        );
        assert!(store.check_target(&profile.join("storage.json")).is_err());
        assert!(Store::open(&profile).is_err());
        assert!(Store::open(&target).is_err());
        doc.productivity.notes[0].title = "TAFJ".into();
        store.save(&doc)?;
        drop(store);
        let store = Store::open(&profile)?;
        assert_eq!(store.load()?.productivity.notes[0].title, "TAFJ");
        assert_eq!(fs::read(profile.join("work-tracker.json"))?, original);
        Ok(())
    }

    #[test]
    fn unavailable_data_does_not_open_a_stale_or_empty_tracker() -> Result<()> {
        let profile = tempfile::tempdir()?;
        let drive = tempfile::tempdir()?;
        let mut store = Store::open(profile.path())?;
        let doc = Document::default();
        store.save(&doc)?;
        store.relocate(drive.path(), &doc)?;
        let data = store.path.clone();
        fs::rename(&data, drive.path().join("missing"))?;
        assert!(store.save(&doc).is_err());
        assert!(store.load().is_err());
        drop(store);
        assert!(Store::open(profile.path()).is_err());
        assert!(!data.exists());
        fs::rename(drive.path().join("missing"), &data)?;
        Store::open(profile.path())?.load()?;
        Ok(())
    }

    #[test]
    fn occupied_destination_and_failed_settings_leave_source_active() -> Result<()> {
        let profile = tempfile::tempdir()?;
        let drive = tempfile::tempdir()?;
        let mut store = Store::open(profile.path())?;
        let old = store.path.clone();
        let doc = Document::default();
        fs::write(drive.path().join("work-tracker.json"), b"keep")?;
        assert!(store.relocate(drive.path(), &doc).is_err());
        assert_eq!(fs::read(drive.path().join("work-tracker.json"))?, b"keep");
        let empty = tempfile::tempdir()?;
        fs::create_dir(profile.path().join("storage.json"))?;
        assert!(store.relocate(empty.path(), &doc).is_err());
        assert_eq!(fs::read_dir(empty.path())?.count(), 0);
        assert_eq!(store.path, old);
        store.save(&doc)?;
        Ok(())
    }

    #[test]
    fn backup_folder_survives_restart_and_is_independent() -> Result<()> {
        let profile = tempfile::tempdir()?;
        let backup = tempfile::tempdir()?;
        let mut store = Store::open(profile.path())?;
        store.save(&Document::default())?;
        store.set_backup_folder(Some(backup.path().to_owned()))?;
        drop(store);
        let store = Store::open(profile.path())?;
        assert_eq!(store.backup_folder(), backup.path());
        let day = chrono::NaiveDate::from_ymd_opt(2026, 12, 14).ok_or("date")?;
        store.daily_backup(day, 7)?;
        assert!(
            backup
                .path()
                .join("daily-backups/daily-2026-12-14.json")
                .exists()
        );
        assert!(!profile.path().join("daily-backups").exists());
        Ok(())
    }
}

#[cfg(test)]
#[test]
fn reused_drive_path_cannot_activate_a_different_tracker() -> Result<()> {
    let profile = tempfile::tempdir()?;
    let root = tempfile::tempdir()?;
    let path = root.path().join("D");
    fs::create_dir(&path)?;
    let mut store = Store::open(profile.path())?;
    store.relocate(&path, &Document::default())?;
    drop(store);
    fs::rename(&path, root.path().join("disconnected"))?;
    let other = Store::open(&path)?;
    other.save(&Document::default())?;
    drop(other);
    assert!(Store::open(profile.path()).is_err());
    Ok(())
}
