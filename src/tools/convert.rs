use super::Tool;
use anyhow::{Result, bail, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use chrono::{DateTime, Local, Utc};
use sha2::{Digest, Sha256};
use std::fmt::Write;

pub(crate) const MAX_TEXT: usize = 128 * 1024;

#[derive(Default)]
pub(crate) struct Draft {
    pub input: String,
    pub second: String,
    pub alternate: bool,
    pub uppercase: bool,
    pub output: Option<Result<String, String>>,
}

impl Draft {
    pub fn run(&self, tool: Tool) -> Result<String> {
        let input = &self.input;
        ensure!(
            input.len() <= MAX_TEXT && self.second.len() <= MAX_TEXT,
            "Use up to 128 KiB per input."
        );
        let output = match tool {
            Tool::Sql => {
                ensure!(!input.trim().is_empty(), "Enter SQL to format.");
                ensure!(input.len() <= 32768, "Format up to 32 KiB of SQL at once.");
                let options = sqlformat::FormatOptions {
                    indent: sqlformat::Indent::Spaces(if self.alternate { 4 } else { 2 }),
                    uppercase: self.uppercase.then_some(true),
                    lines_between_queries: 2,
                    ..Default::default()
                };
                sqlformat::format(input, &sqlformat::QueryParams::None, &options)
            }
            Tool::Json => json(input, self.alternate)?,
            Tool::Xml => xml(input)?,
            Tool::Wsdl => crate::tools::archive::changes(input, None, false)
                .map_err(anyhow::Error::msg)?
                .join("\n"),
            Tool::Compare => diff(input, &self.second, self.alternate)?,
            Tool::Regex => {
                ensure!(!self.second.is_empty(), "Enter a regular expression.");
                let pattern = regex::RegexBuilder::new(&self.second)
                    .case_insensitive(self.alternate)
                    .size_limit(2 * 1024 * 1024)
                    .build()?;
                let mut result = String::new();
                for (i, m) in pattern.find_iter(input).enumerate() {
                    if i == 1000 {
                        result.push_str("Showing first 1,000 matches.");
                        break;
                    }
                    writeln!(
                        result,
                        "{}  [{}..{}]  {}",
                        i + 1,
                        m.start(),
                        m.end(),
                        m.as_str()
                    )?;
                }
                if result.is_empty() {
                    "No matches".into()
                } else {
                    result
                }
            }
            Tool::Base64 if self.alternate => {
                String::from_utf8(STANDARD.decode(input.split_whitespace().collect::<String>())?)?
            }
            Tool::Base64 => STANDARD.encode(input),
            Tool::Timestamp => {
                let value = input.trim();
                let instant = if value.is_empty() {
                    Utc::now()
                } else if let Ok(n) = value.parse::<i64>() {
                    if self.alternate {
                        DateTime::from_timestamp_millis(n)
                    } else {
                        DateTime::from_timestamp(n, 0)
                    }
                    .ok_or_else(|| anyhow::anyhow!("Timestamp out of range"))?
                } else {
                    DateTime::parse_from_rfc3339(value)?.to_utc()
                };
                format!(
                    "UTC    {}\nLocal  {}\nUnix seconds       {}\nUnix milliseconds  {}",
                    instant.to_rfc3339(),
                    instant.with_timezone(&Local).to_rfc3339(),
                    instant.timestamp(),
                    instant.timestamp_millis()
                )
            }
            Tool::Uuid => {
                let mut bytes = [0u8; 16];
                getrandom::fill(&mut bytes).map_err(|e| anyhow::anyhow!("{e}"))?;
                bytes[6] = (bytes[6] & 15) | 64;
                bytes[8] = (bytes[8] & 63) | 128;
                let id = u128::from_be_bytes(bytes);
                format!(
                    "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
                    id >> 96,
                    (id >> 80) as u16,
                    (id >> 64) as u16,
                    (id >> 48) as u16,
                    id & 0xffffffffffff
                )
            }
            Tool::Hash => format!("{:x}", Sha256::digest(input.as_bytes())),
            Tool::XmlToJson => bail!("Use the XML to JSON editor."),
            Tool::Log => bail!("Select a log file."),
        };
        ensure!(
            output.len() <= 2 * 1024 * 1024,
            "Output exceeds 2 MiB. Use a smaller input."
        );
        Ok(output)
    }
}

// Validate before changing whitespace. Preserve the original number spellings,
// duplicate keys, escape sequences and key order.
fn json(input: &str, minify: bool) -> Result<String> {
    serde_json::from_str::<serde_json::Value>(input)?;
    let mut out = String::new();
    let mut depth = 0usize;
    let (mut quoted, mut escaped) = (false, false);
    let newline = |out: &mut String, depth: usize| {
        if !minify {
            out.push('\n');
            out.extend(std::iter::repeat_n(' ', depth * 2));
        }
    };
    let mut previous = ' ';
    for c in input.chars() {
        if quoted {
            out.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                quoted = false;
            }
            continue;
        }
        if c.is_whitespace() {
            continue;
        }
        ensure!(out.len() < 2 * 1024 * 1024, "Formatted JSON too large");
        if matches!(c, ']' | '}') {
            depth -= 1;
            if !matches!(previous, '[' | '{') {
                newline(&mut out, depth);
            }
        } else if matches!(previous, '[' | '{' | ',') {
            newline(&mut out, depth);
        }
        out.push(c);
        match c {
            '"' => quoted = true,
            '[' | '{' => depth += 1,
            ':' if !minify => out.push(' '),
            _ => {}
        }
        previous = c;
    }
    Ok(out)
}

fn xml(input: &str) -> Result<String> {
    use quick_xml::{Reader, Writer, events::Event};
    crate::tools::xml_formatter::validate(input).map_err(anyhow::Error::msg)?;
    let mut reader = Reader::from_str(input);
    // Insert indentation only between elements, never within text or entity references.
    let mut writer = Writer::new(Vec::new());
    let mut stack: Vec<(bool, bool)> = Vec::new();
    let mut pending_space = None;
    loop {
        let event = reader.read_event()?;
        let mut newline = false;
        match &event {
            Event::Eof => break,
            Event::Text(t) if t.iter().all(u8::is_ascii_whitespace) => {
                pending_space = Some(event);
                continue;
            }
            Event::Text(_) | Event::GeneralRef(_) | Event::CData(_) => {
                if let Some(parent) = stack.last_mut() {
                    parent.1 = true;
                }
            }
            Event::End(_) => {
                let (children, text) = stack.pop().ok_or_else(|| anyhow::anyhow!("Invalid XML"))?;
                anyhow::ensure!(
                    !(children && text),
                    "Mixed XML content would change spacing. Keep the original text."
                );
                newline = children;
            }
            _ => {
                if let Some(parent) = stack.last_mut() {
                    parent.0 = true;
                }
                newline = true;
            }
        }
        if newline {
            pending_space = None;
            if !writer.get_ref().is_empty() {
                writer.get_mut().push(b'\n');
                writer
                    .get_mut()
                    .extend(std::iter::repeat_n(b' ', stack.len() * 2));
            }
        } else if let Some(space) = pending_space.take() {
            writer.write_event(space)?;
        }
        if let Event::Start(tag) = &event {
            ensure!(
                !tag.attributes()
                    .flatten()
                    .any(|a| a.key.as_ref() == b"xml:space" && a.value.as_ref() == b"preserve"),
                "xml:space=preserve requires the original spacing."
            );
            stack.push((false, false));
        }
        writer.write_event(event)?;
    }
    Ok(String::from_utf8(writer.into_inner())?)
}

fn diff(left: &str, right: &str, changes_only: bool) -> Result<String> {
    let [a, b] = [left, right].map(|s| s.split_inclusive('\n').collect::<Vec<_>>());
    let mut result = String::new();
    for (i, j) in crate::tools::archive::align(&a, &b) {
        let l = i.map(|n| a[n]);
        let r = j.map(|n| b[n]);
        if l == r {
            if !changes_only && let Some(line) = l {
                writeln!(result, "  {}", line.trim_end_matches('\n'))?;
            }
        } else {
            for (sign, line) in [("-", l), ("+", r)] {
                if let Some(line) = line {
                    writeln!(result, "{sign} {}", line.trim_end_matches('\n'))?;
                    if !line.ends_with('\n') {
                        writeln!(result, "  [no final newline]")?;
                    }
                }
            }
        }
    }
    Ok(if left == right {
        "Identical".to_string()
    } else {
        result
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn draft(text: &str) -> Draft {
        Draft {
            input: text.into(),
            ..Default::default()
        }
    }
    #[test]
    fn sql_retains_binds_comments_literals_and_statements() {
        let mut d = draft(
            "select a, 'from, where', :id from orders where id = ?; -- note\nselect \"mixedName\" from dual;",
        );
        d.uppercase = true;
        let output = d.run(Tool::Sql).unwrap();
        for fragment in [
            "SELECT",
            "FROM",
            "'from, where'",
            ":id",
            "?;",
            "-- note",
            "\"mixedName\"",
            "dual;",
        ] {
            assert!(output.contains(fragment), "{fragment} missing in {output}");
        }
        assert!(output.contains('\n'));
        assert!(draft(" ").run(Tool::Sql).is_err());
    }
    #[test]
    fn json_handles_escapes_duplicates_numbers_and_errors() {
        let data = r#"{"z":1.2300,"z":[{"name":"ខ្មែរ, \"test\""}],"a":[]}"#;
        let mut d = draft(data);
        let formatted = d.run(Tool::Json).unwrap();
        assert!(formatted.contains("\n  \"z\""));
        d.input = formatted;
        d.alternate = true;
        assert_eq!(d.run(Tool::Json).unwrap(), data);
        assert!(draft("{x}").run(Tool::Json).is_err());
    }
    #[test]
    fn xml_keeps_leaf_spaces_entities_and_rejects_mixed_content() {
        assert_eq!(
            xml("<a><b>  </b><c>&amp;abc</c></a>").unwrap(),
            "<a>\n  <b>  </b>\n  <c>&amp;abc</c>\n</a>"
        );
        assert!(xml("<a>before<b/>after</a>").is_err());
        assert!(xml("<a>").is_err());
        let wsdl = draft(r#"<definitions><operation name="Payment"/></definitions>"#);
        assert!(wsdl.run(Tool::Wsdl).unwrap().contains("Payment"));
    }
    #[test]
    fn conversions_and_comparison() {
        let mut d = draft("សួស្តី");
        d.input = d.run(Tool::Base64).unwrap();
        d.alternate = true;
        assert_eq!(d.run(Tool::Base64).unwrap(), "សួស្តី");
        assert!(
            draft("0")
                .run(Tool::Timestamp)
                .unwrap()
                .contains("1970-01-01T00:00:00")
        );
        assert_eq!(
            draft("abc").run(Tool::Hash).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let uuid = draft("").run(Tool::Uuid).unwrap();
        assert_eq!(uuid.len(), 36);
        assert_eq!(&uuid[14..15], "4");
        assert!(diff("a\nb\n", "a\nc\n", true).unwrap().contains("- b\n+ c"));
        let mut r = draft("abc 123");
        r.second = r"\d+".into();
        assert!(r.run(Tool::Regex).unwrap().contains("[4..7]  123"));
        r.second = "[".into();
        assert!(r.run(Tool::Regex).is_err());
    }
}
