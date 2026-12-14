use crate::tools::archive::Report;
use std::{collections::BTreeMap, fs::File, path::Path};
pub const HISTORY_FILE: &str = "comparison-history.json";

pub fn read_history(dir: &Path) -> crate::storage::store::Result<Vec<String>> {
    let path = dir.join(HISTORY_FILE);
    if !path.try_exists()? {
        return Ok(Vec::new());
    }
    let file = File::open(path)?;
    if file.metadata()?.len() > 1024 * 1024 {
        return Err("Comparison history is too large.".into());
    }
    Ok(serde_json::from_reader(file)?)
}

impl Report {
    pub fn save_summary(
        &self,
        dir: &Path,
        paths: &[Option<std::path::PathBuf>; 2],
    ) -> crate::storage::store::Result<()> {
        let mut history = read_history(dir)?;
        let [left, right] = paths.each_ref().map(|p| {
            p.as_deref()
                .and_then(Path::file_name)
                .unwrap_or_default()
                .to_string_lossy()
        });
        let mut counts = BTreeMap::new();
        for row in self.rows.values() {
            *counts.entry(row.status(true)).or_insert(0) += 1;
        }
        let totals = counts
            .into_iter()
            .map(|(name, count)| format!("{count} {name}"))
            .collect::<Vec<_>>()
            .join(" · ");
        history.insert(
            0,
            format!(
                "{}   {left} → {right}   {totals}",
                chrono::Local::now().format("%Y-%m-%d %H:%M")
            ),
        );
        history.truncate(100);
        crate::storage::store::write_atomic(&dir.join(HISTORY_FILE), |file| {
            serde_json::to_writer_pretty(file, &history)?;
            Ok(())
        })
    }
}
