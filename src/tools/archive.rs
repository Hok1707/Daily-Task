use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{Cursor, Read, Seek},
    path::Path,
    sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed},
};

const MIB: usize = 1024 * 1024;
const LIMIT: usize = 512 * MIB;

#[derive(Default)]
pub struct Progress {
    pub cancelled: AtomicBool,
    pub count: AtomicUsize,
}

impl Progress {
    fn check(&self) -> Result<()> {
        ensure!(!self.cancelled.load(Relaxed), "Cancelled");
        Ok(())
    }
}

pub struct Entry {
    bytes: Vec<u8>,
    pub size: usize,
    pub hash: String,
}
impl Entry {
    pub fn text(&self) -> Option<&str> {
        if self.size != self.bytes.len() || self.size > MIB || self.bytes.contains(&0) {
            return None;
        }
        std::str::from_utf8(&self.bytes).ok()
    }
}
#[derive(Default)]
pub struct Row {
    equal: bool,
    pub sides: [Option<Entry>; 2],
}
impl Row {
    pub fn status(&self, compare: bool) -> &'static str {
        if !compare {
            return "Present";
        }
        match &self.sides {
            [Some(_), Some(_)] if self.equal => "Identical",
            [Some(_), Some(_)] => "Modified",
            [Some(_), None] => "Removed",
            [None, Some(_)] => "Added",
            [None, None] => "Empty",
        }
    }
}
pub struct Report {
    pub rows: BTreeMap<String, Row>,
    pub compare: bool,
    pub hashes: [String; 2],
}

struct Scan<'a> {
    report: &'a mut Report,
    side: usize,
    progress: &'a Progress,
    nested: bool,
    remaining: usize,
    entries: usize,
}
fn digest(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}

pub fn scan(
    left: &Path,
    right: Option<&Path>,
    nested: bool,
    progress: &Progress,
) -> Result<Report> {
    let mut report = Report {
        rows: BTreeMap::new(),
        compare: right.is_some(),
        hashes: Default::default(),
    };
    for (side, path) in [Some(left), right].into_iter().flatten().enumerate() {
        let mut job = Scan {
            report: &mut report,
            side,
            progress,
            nested,
            remaining: LIMIT,
            entries: 100_000,
        };
        if path.is_dir() {
            job.folder(path, "", 0)?;
        } else {
            ensure!(path.is_file(), "Select a regular archive or directory");
            let mut file = File::open(path)?;
            ensure!(
                file.metadata()?.len() <= LIMIT as u64,
                "Archive exceeds 512 MiB"
            );
            let mut hash = Sha256::new();
            let mut chunk = vec![0; 65536];
            loop {
                progress.check()?;
                let n = file.read(&mut chunk)?;
                if n == 0 {
                    break;
                }
                hash.update(&chunk[..n]);
            }
            job.report.hashes[side] = format!("{:x}", hash.finalize());
            file.rewind()?;
            job.archive(file, "", 0)
                .with_context(|| format!("Reading {}", path.display()))?;
        }
    }
    for row in report.rows.values_mut() {
        progress.check()?;
        row.equal = matches!(&row.sides,[Some(a),Some(b)] if a.bytes == b.bytes);
        for entry in row.sides.iter_mut().flatten() {
            if entry.text().is_none() {
                entry.bytes = Vec::new();
            }
        }
    }
    Ok(report)
}

impl Scan<'_> {
    fn count(&mut self) -> Result<()> {
        self.progress.check()?;
        self.entries = self
            .entries
            .checked_sub(1)
            .context("More than 100,000 entries")?;
        Ok(())
    }
    fn folder(&mut self, path: &Path, prefix: &str, depth: usize) -> Result<()> {
        ensure!(depth <= 64, "Folder depth exceeds 64");
        for child in fs::read_dir(path)? {
            self.count()?;
            let child = child?;
            let kind = child.file_type()?;
            if kind.is_symlink() {
                continue;
            }
            let name = child
                .file_name()
                .into_string()
                .map_err(|_| anyhow::anyhow!("Non-Unicode filename"))?;
            let key = format!("{prefix}{name}");
            if kind.is_dir() {
                self.folder(&child.path(), &format!("{key}/"), depth + 1)?;
            } else if kind.is_file() {
                self.entry(&key, File::open(child.path())?, 0)
                    .with_context(|| key)?;
            }
        }
        Ok(())
    }
    fn archive<R: Read + Seek>(&mut self, reader: R, prefix: &str, depth: usize) -> Result<()> {
        ensure!(depth <= 4, "More than four nested archive levels");
        let mut zip = zip::ZipArchive::new(reader)?;
        ensure!(zip.len() <= self.entries, "More than 100,000 entries");
        for i in 0..zip.len() {
            self.count()?;
            let item = zip
                .by_index(i)
                .with_context(|| format!("Entry #{}", i + 1))?;
            if item.is_dir() {
                continue;
            }
            let key = format!("{prefix}{}", item.name());
            ensure!(
                item.size() <= self.remaining as u64,
                "Expanded size exceeds 512 MiB at {key}"
            );
            self.entry(&key, item, depth).with_context(|| key)?;
        }
        Ok(())
    }
    fn entry(&mut self, key: &str, mut input: impl Read, depth: usize) -> Result<()> {
        ensure!(key.len() <= 2048, "Entry path exceeds 2048 bytes");
        let mut data = Vec::new();
        let mut chunk = [0; 32768];
        loop {
            self.progress.check()?;
            let n = input.read(&mut chunk)?;
            if n == 0 {
                break;
            }
            self.remaining = self
                .remaining
                .checked_sub(n)
                .context("Expanded size exceeds 512 MiB")?;
            data.extend_from_slice(&chunk[..n]);
        }
        if self.nested
            && key.rsplit_once('.').is_some_and(|(_, ext)| {
                matches!(
                    ext.to_ascii_lowercase().as_str(),
                    "jar" | "zip" | "ear" | "war"
                )
            })
        {
            self.archive(Cursor::new(&data), &format!("{key}!/"), depth + 1)?;
        }
        let slot = &mut self.report.rows.entry(key.to_owned()).or_default().sides[self.side];
        ensure!(slot.is_none(), "Duplicate entry path");
        *slot = Some(Entry {
            hash: digest(&data),
            size: data.len(),
            bytes: data,
        });
        self.progress.count.fetch_add(1, Relaxed);
        Ok(())
    }
}

impl Report {
    pub fn csv(&self, mut output: impl std::io::Write) -> Result<()> {
        output.write_all(b"\xef\xbb\xbf")?;
        let mut writer = csv::Writer::from_writer(output);
        writer.write_record([
            "Path",
            "Status",
            "Current bytes",
            "New bytes",
            "Current SHA-256",
            "New SHA-256",
        ])?;
        for (name, row) in &self.rows {
            let safe = if name.trim_start().starts_with(['=', '+', '-', '@'])
                || name.starts_with(['\t', '\r', '\n'])
            {
                format!("'{name}")
            } else {
                name.clone()
            };
            let [a, b] = row.sides.each_ref().map(|e| e.as_ref());
            let size = |e: Option<&Entry>| e.map(|x| x.size.to_string()).unwrap_or_default();
            writer.write_record([
                safe.as_str(),
                row.status(self.compare),
                &size(a),
                &size(b),
                a.map_or("", |x| x.hash.as_str()),
                b.map_or("", |x| x.hash.as_str()),
            ])?;
        }
        writer.flush()?;
        Ok(())
    }
}

pub type Lines = Vec<(Option<usize>, Option<usize>)>;

// Align insertions and deletions, bounding the cost for generated/minified files.
pub fn align(a: &[&str], b: &[&str]) -> Lines {
    let (m, n) = (a.len(), b.len());
    if m * n > 2_000_000 || m == 0 || n == 0 {
        return (0..m.max(n))
            .map(|i| ((i < m).then_some(i), (i < n).then_some(i)))
            .collect();
    }
    let mut ids = std::collections::HashMap::new();
    let labels: Vec<_> = a
        .iter()
        .chain(b)
        .map(|s| {
            let id = ids.len();
            *ids.entry(s).or_insert(id)
        })
        .collect();
    let mut lcs = vec![0u32; (m + 1) * (n + 1)];
    let at = |i: usize, j: usize| i * (n + 1) + j;
    for i in (0..m).rev() {
        for j in (0..n).rev() {
            lcs[at(i, j)] = if labels[i] == labels[m + j] {
                1 + lcs[at(i + 1, j + 1)]
            } else {
                lcs[at(i + 1, j)].max(lcs[at(i, j + 1)])
            };
        }
    }
    let mut lines = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < m || j < n {
        let (x, y) = (i, j);
        while i < m && j < n && labels[i] != labels[m + j] {
            if lcs[at(i + 1, j)] >= lcs[at(i, j + 1)] {
                i += 1
            } else {
                j += 1
            }
        }
        if i == m || j == n {
            i = m;
            j = n
        }
        for k in 0..(i - x).max(j - y) {
            lines.push(((x + k < i).then_some(x + k), (y + k < j).then_some(y + k)));
        }
        if i < m && j < n {
            lines.push((Some(i), Some(j)));
            i += 1;
            j += 1;
        }
    }
    lines
}

fn hint(key: &str, old: Option<&str>, new: Option<&str>) -> &'static str {
    if key.ends_with("/maxLength/@value")
        && let (Some(a), Some(b)) = (
            old.and_then(|v| v.parse::<usize>().ok()),
            new.and_then(|v| v.parse::<usize>().ok()),
        )
    {
        return if b < a {
            "Potentially breaking"
        } else {
            "Relaxed limit"
        };
    }
    if key
        .rsplit('/')
        .next()
        .is_some_and(|s| s.starts_with("element["))
    {
        let min = |s: &str| {
            s.strip_prefix("minOccurs=")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(1)
        };
        return match (old, new) {
            (_, None) => "Potentially breaking",
            (None, Some("minOccurs=0")) => "Optional addition",
            (None, Some(_)) => "Potentially breaking",
            (Some(a), Some(b)) if min(a) < min(b) => "Potentially breaking",
            (Some(a), Some(b)) if min(a) > min(b) => "Relaxed limit",
            _ => "Review",
        };
    }
    "Review"
}

pub fn changes(a: &str, b: Option<&str>, xsd: bool) -> Result<Vec<String>, &'static str> {
    let left = crate::tools::xml_formatter::structure(a)?;
    let Some(b) = b else {
        return Ok(left.into_iter().map(|(k, v)| format!("{k}  {v}")).collect());
    };
    let right = crate::tools::xml_formatter::structure(b)?;
    let keys: std::collections::BTreeSet<_> = left.keys().chain(right.keys()).collect();
    let mut result = Vec::new();
    for k in keys {
        let a = left.get(k).map(String::as_str);
        let b = right.get(k).map(String::as_str);
        if a != b {
            let label = if xsd { hint(k, a, b) } else { "Changed" };
            result.push(format!(
                "{label} · {k}    {} → {}",
                a.unwrap_or("—"),
                b.unwrap_or("—")
            ));
        }
    }
    Ok(result)
}

#[cfg(test)]
use crate::storage::history::read_history;
#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    fn package(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, data) in files {
            zip.start_file(*name, zip::write::FileOptions::default())
                .unwrap();
            zip.write_all(data).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    #[test]
    fn war_with_nested_libraries_and_binary_files() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let a = dir.path().join("a.war");
        let b = dir.path().join("b.war");
        let jar = |byte| package(&[("pkg/Order.class", &[0, byte]), ("order.xsd", b"<schema/>")]);
        let old = package(&[
            ("WEB-INF/lib/test.jar", &jar(1)),
            ("no_extension", b"before"),
            ("old", b""),
            ("=formula", b"ok"),
        ]);
        fs::write(&a, &old)?;
        fs::write(
            &b,
            package(&[
                ("new", b""),
                ("WEB-INF/lib/test.jar", &jar(2)),
                ("no_extension", b"after!"),
                ("=formula", b"ok"),
            ]),
        )?;
        let progress = Progress::default();
        let report = scan(&a, Some(&b), true, &progress)?;
        assert_eq!(report.hashes[0], digest(&old));
        for (key, status) in [
            ("WEB-INF/lib/test.jar", "Modified"),
            ("WEB-INF/lib/test.jar!/pkg/Order.class", "Modified"),
            ("WEB-INF/lib/test.jar!/order.xsd", "Identical"),
            ("no_extension", "Modified"),
            ("new", "Added"),
            ("old", "Removed"),
        ] {
            assert_eq!(report.rows[key].status(true), status);
        }
        let mut output = Vec::new();
        report.csv(&mut output)?;
        assert!(String::from_utf8(output)?.contains("'=formula"));
        assert_eq!(fs::read(&a)?, old);
        let single = scan(&a, None, false, &progress)?;
        assert_eq!(single.rows.len(), 4);
        assert_eq!(single.rows["old"].status(false), "Present");
        Ok(())
    }

    #[test]
    fn exploded_war_and_directory_match() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("demo.war");
        let folder = dir.path().join("unpacked");
        fs::create_dir_all(folder.join("WEB-INF"))?;
        fs::write(folder.join("WEB-INF/app.custom"), b"abc")?;
        fs::write(&path, package(&[("WEB-INF/app.custom", b"abc")]))?;
        let result = scan(&path, Some(&folder), true, &Progress::default())?;
        assert_eq!(result.rows["WEB-INF/app.custom"].status(true), "Identical");
        Ok(())
    }

    #[test]
    fn summaries_are_opt_in_and_omit_internal_paths_and_content()
    -> crate::storage::store::Result<()> {
        let dir = tempfile::tempdir()?;
        let a = dir.path().join("previous.war");
        let b = dir.path().join("current.war");
        fs::write(&a, package(&[("internal.xsd", b"original")]))?;
        fs::write(&b, package(&[("internal.xsd", b"replacement")]))?;
        let report = scan(&a, Some(&b), true, &Progress::default())?;
        assert!(read_history(dir.path())?.is_empty());
        report.save_summary(dir.path(), &[Some(a), Some(b)])?;
        let items = read_history(dir.path())?;
        assert_eq!(items.len(), 1);
        assert!(
            items[0].contains("previous.war")
                && items[0].contains("current.war")
                && items[0].contains("1 Modified")
        );
        assert!(
            !items[0].contains("internal")
                && !items[0].contains("replacement")
                && !items[0].contains(&*dir.path().to_string_lossy())
        );
        Ok(())
    }

    #[test]
    fn rejects_incomplete_reports() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("test.war");
        let progress = Progress::default();
        for data in [
            b"invalid".to_vec(),
            package(&[("duplicate", b"a"), ("duplicate", b"b")]),
            package(&[("bad.jar", b"invalid")]),
        ] {
            fs::write(&path, data)?;
            assert!(scan(&path, None, true, &progress).is_err());
        }
        let mut deep = package(&[("a", b"a")]);
        for _ in 0..5 {
            deep = package(&[("child.jar", &deep)]);
        }
        fs::write(&path, deep)?;
        assert!(scan(&path, None, true, &progress).is_err());
        progress.cancelled.store(true, Relaxed);
        assert!(scan(&path, None, false, &progress).is_err());
        Ok(())
    }

    #[test]
    fn schema_hints_keep_named_declarations_separate() {
        let xml = r#"<xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema"><xs:element name="Account" minOccurs="0"/><xs:element name="Customer"><xs:simpleType><xs:restriction base="xs:string"><xs:maxLength value="20"/></xs:restriction></xs:simpleType></xs:element></xs:schema>"#;
        let new = xml.replace("\"0\"", "\"1\"").replace("20\"", "50\"");
        let diff = changes(xml, Some(&new), true).unwrap();
        assert!(
            diff.iter()
                .any(|s| s.contains("Account") && s.contains("Potentially breaking"))
        );
        assert!(diff.iter().any(|s| s.contains("Customer")
            && s.contains("Relaxed limit")
            && s.contains("20 → 50")));
        assert_eq!(diff.len(), 2);
        assert!(changes(xml, Some("<broken>"), true).is_err());
    }

    #[test]
    fn aligned_lines_preserve_inserts_and_replacements() {
        assert_eq!(
            align(&["a", "b", "c"], &["x", "a", "y", "c"]),
            [
                (None, Some(0)),
                (Some(0), Some(1)),
                (Some(1), Some(2)),
                (Some(2), Some(3))
            ]
        );
    }
}
