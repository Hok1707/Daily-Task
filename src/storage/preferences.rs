use crate::storage::store::{Result, write_atomic};
use serde::{Deserialize, Serialize};
use std::{fs::File, io::Read, path::Path};

pub const FILE_NAME: &str = "appearance.json";

#[derive(Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Preferences {
    pub dark: bool,
    pub khmer: bool,
    pub sidebar_collapsed: bool,
    #[cfg(windows)]
    pub security: SecuritySettings,
}

#[cfg(windows)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct SecuritySettings {
    pub daily_backups: bool,
    pub keep: u8,
    pub lock_minutes: u8,
}
#[cfg(windows)]
impl Default for SecuritySettings {
    fn default() -> Self {
        Self {
            daily_backups: true,
            keep: 14,
            lock_minutes: 2,
        }
    }
}

impl Preferences {
    pub fn load(dir: &Path) -> Self {
        File::open(dir.join(FILE_NAME))
            .ok()
            .and_then(|file| serde_json::from_reader(file.take(4096)).ok())
            .unwrap_or_default()
    }

    pub fn save(self, dir: &Path) -> Result<()> {
        write_atomic(&dir.join(FILE_NAME), |file| {
            serde_json::to_writer_pretty(file, &self)?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appearance_is_local_and_survives_restart() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path();
        assert_eq!(Preferences::load(path), Preferences::default());
        let settings = Preferences {
            dark: true,
            khmer: true,
            sidebar_collapsed: true,
            #[cfg(windows)]
            security: Default::default(),
        };
        settings.save(path).unwrap();
        assert_eq!(Preferences::load(path), settings);
        assert!(!path.join("work-tracker.json").exists());
        std::fs::write(path.join(FILE_NAME), b"{").unwrap();
        assert_eq!(Preferences::load(path), Preferences::default());
    }
}
