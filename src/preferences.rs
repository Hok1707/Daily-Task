use crate::store::{Result, write_atomic};
use eframe::egui::{Context, Id, Theme};
use serde::{Deserialize, Serialize};
use std::{fs::File, io::Read, path::Path};

pub const FILE_NAME: &str = "appearance.json";

#[derive(Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Preferences {
    pub dark: bool,
    pub khmer: bool,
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

    pub fn apply(self, context: &Context) {
        context.set_theme(if self.dark { Theme::Dark } else { Theme::Light });
        context.data_mut(|data| data.insert_temp(Id::new("khmer_ui"), self.khmer));
        context.request_repaint();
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
        let settings = Preferences { dark: true, khmer: true };
        settings.save(path).unwrap();
        assert_eq!(Preferences::load(path), settings);
        assert!(!path.join("work-tracker.json").exists());
        std::fs::write(path.join(FILE_NAME), b"{").unwrap();
        assert_eq!(Preferences::load(path), Preferences::default());
    }
}
