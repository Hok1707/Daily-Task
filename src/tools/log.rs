use anyhow::{Result, ensure};
use std::{
    fs::File,
    io::{BufRead, BufReader, Read, Seek, SeekFrom},
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
};

pub(crate) const LEVELS: [&str; 7] = [
    "All levels",
    "ERROR",
    "WARN",
    "INFO",
    "DEBUG",
    "TRACE",
    "FATAL",
];
pub(crate) const PAGE: usize = 100;
const MAX_LINE: u64 = 1024 * 1024;

#[derive(Clone, Default, PartialEq)]
pub(crate) struct Filter {
    pub(crate) query: String,
    pub(crate) level: usize,
    pub(crate) sensitive: bool,
}

pub(crate) struct Index {
    file: File,
    pub(crate) lines: u64,
    pub(crate) matches: Vec<(u64, u64)>,
    modified: Option<std::time::SystemTime>,
    length: u64,
}

fn read_line(reader: &mut impl BufRead, buf: &mut Vec<u8>) -> Result<usize> {
    buf.clear();
    let n = reader.take(MAX_LINE + 1).read_until(b'\n', buf)?;
    ensure!(
        (n as u64) <= MAX_LINE,
        "A log line exceeds 1 MiB. Select a line-oriented log."
    );
    Ok(n)
}

impl Index {
    pub(crate) fn scan(path: PathBuf, filter: Filter, cancel: &AtomicBool) -> Result<Self> {
        let file = File::open(path)?;
        let metadata = file.metadata()?;
        ensure!(metadata.is_file(), "Select a regular log file");
        let length = metadata.len();
        let mut reader = BufReader::new(file.take(length));
        let needle = if filter.sensitive {
            filter.query
        } else {
            filter.query.to_lowercase()
        };
        let level = LEVELS[filter.level];
        let mut matches = Vec::new();
        let mut buf = Vec::new();
        let (mut lines, mut offset) = (0, 0);
        loop {
            ensure!(!cancel.load(Ordering::Relaxed), "Cancelled");
            let n = read_line(&mut reader, &mut buf)?;
            if n == 0 {
                break;
            }
            lines += 1;
            ensure!(
                !buf.contains(&0),
                "Binary or UTF-16 input. Open a UTF-8 log."
            );
            let line = String::from_utf8_lossy(&buf);
            let severity = filter.level == 0
                || line.split(|c: char| !c.is_ascii_alphanumeric()).any(|s| {
                    s.eq_ignore_ascii_case(level)
                        || (level == "WARN" && s.eq_ignore_ascii_case("warning"))
                });
            if severity
                && (needle.is_empty()
                    || if filter.sensitive {
                        line.contains(&needle)
                    } else {
                        line.to_lowercase().contains(&needle)
                    })
            {
                ensure!(
                    matches.len() < 2_000_000,
                    "Over two million matches. Narrow the filter and search again."
                );
                matches.push((lines, offset));
            }
            offset += n as u64;
        }
        ensure!(
            offset == length,
            "Log changed during search. Refresh to scan again."
        );
        Ok(Self {
            file: reader.into_inner().into_inner(),
            lines,
            matches,
            modified: metadata.modified().ok(),
            length,
        })
    }

    pub(crate) fn page(&mut self, page: usize) -> Result<Vec<(u64, String)>> {
        let meta = self.file.metadata()?;
        ensure!(
            meta.len() == self.length && meta.modified().ok() == self.modified,
            "Log changed. Refresh to scan again."
        );
        let mut reader = BufReader::new(&mut self.file);
        let mut buf = Vec::new();
        let mut result = Vec::new();
        for &(number, offset) in self.matches.iter().skip(page * PAGE).take(PAGE) {
            reader.seek(SeekFrom::Start(offset))?;
            ensure!(
                read_line(&mut reader, &mut buf)? > 0,
                "Log changed. Refresh to scan again."
            );
            let text = String::from_utf8_lossy(&buf);
            let text = text.trim_end_matches(['\r', '\n']);
            let end = text.floor_char_boundary(8192.min(text.len()));
            let mut preview = text[..end].to_owned();
            if end < text.len() {
                preview.push_str("… [truncated]");
            }
            result.push((number, preview));
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn search_preserves_numbers_pages_and_checks_for_changes() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let file = dir.path().join("server.log");
        let text = "INFO Starting\r\n[ERROR] Payment ខ្មែរ\r\nWarning timeout\n".repeat(121);
        std::fs::write(&file, text)?;
        let scan = |level, query: &str, sensitive| {
            Index::scan(
                file.clone(),
                Filter {
                    query: query.into(),
                    level,
                    sensitive,
                },
                &AtomicBool::new(false),
            )
        };
        let mut index = scan(1, "payment ខ្មែរ", false)?;
        assert_eq!(index.matches.len(), 121);
        assert_eq!(index.page(1)?[0], (302, "[ERROR] Payment ខ្មែរ".into()));
        assert_eq!(scan(2, "", false)?.matches.len(), 121);
        assert!(scan(1, "payment", true)?.matches.is_empty());
        std::fs::write(&file, "new")?;
        assert!(index.page(0).is_err());
        assert!(Index::scan(file, Filter::default(), &AtomicBool::new(true)).is_err());
        Ok(())
    }
}
