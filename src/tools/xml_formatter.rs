use quick_xml::{
    NsReader, XmlVersion,
    escape::resolve_xml_entity,
    events::{BytesStart, Event},
    name::ResolveResult,
};
use serde_json::{Map, Value};

const MAX_INPUT_BYTES: usize = 128 * 1024;
const MAX_DEPTH: usize = 32;
const INVALID: &str = "Enter one well-formed XML document.";

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Format {
    #[default]
    Readable,
    Detailed,
}

enum Content {
    Text(String),
    Child(Element),
}

struct Element {
    name: String,
    attributes: Map<String, Value>,
    content: Vec<Content>,
}

impl Element {
    fn read(tag: &BytesStart<'_>, reader: &NsReader<&[u8]>) -> Result<Self, &'static str> {
        let name = tag.name();
        let element = qualified_name(name.as_ref())?;
        if matches!(
            reader.resolver().resolve_element(name).0,
            ResolveResult::Unknown(_)
        ) {
            return Err(INVALID);
        }
        let mut attributes = Map::new();
        let mut expanded_names = std::collections::HashSet::new();
        for attribute in tag.attributes() {
            let attribute = attribute.map_err(|_| INVALID)?;
            let key = qualified_name(attribute.key.as_ref())?;
            if key != "xmlns" && !key.starts_with("xmlns:") {
                let (namespace, local) = reader.resolver().resolve_attribute(attribute.key);
                let namespace = match namespace {
                    ResolveResult::Unbound => None,
                    ResolveResult::Bound(uri) => Some(uri.into_inner()),
                    ResolveResult::Unknown(_) => return Err(INVALID),
                };
                if !expanded_names.insert((namespace, local.into_inner())) {
                    return Err(INVALID);
                }
            }
            if attribute.value.contains(&b'<') {
                return Err(INVALID);
            }
            let value = attribute
                .normalized_value(XmlVersion::Implicit1_0)
                .map_err(|_| INVALID)?;
            validate_chars(&value)?;
            attributes.insert(key.to_owned(), Value::String(value.into_owned()));
        }
        Ok(Self {
            name: element.to_owned(),
            attributes,
            content: Vec::new(),
        })
    }

    fn into_value(self, format: Format, inherited_space: bool) -> (String, Value) {
        let Self {
            name,
            attributes,
            content,
        } = self;
        let preserve_space = match attributes.get("xml:space").and_then(Value::as_str) {
            Some("preserve") => true,
            Some("default") => false,
            _ => inherited_space,
        };
        let value = match format {
            Format::Readable => readable_value(attributes, content, preserve_space),
            Format::Detailed => Value::Object(Map::from_iter([
                ("@attributes".into(), Value::Object(attributes)),
                (
                    "#content".into(),
                    Value::Array(ordered_content(content, format, preserve_space)),
                ),
            ])),
        };
        (name, value)
    }
}

fn readable_value(
    attributes: Map<String, Value>,
    content: Vec<Content>,
    preserve_space: bool,
) -> Value {
    let has_children = content.iter().any(|item| matches!(item, Content::Child(_)));
    let mut fields = Map::new();
    if !attributes.is_empty() {
        fields.insert("@attributes".into(), Value::Object(attributes));
    }
    if has_children {
        let has_text = content.iter().any(
            |item| matches!(item, Content::Text(text) if preserve_space || !xml_whitespace(text)),
        );
        if has_text {
            fields.insert(
                "#content".into(),
                Value::Array(ordered_content(content, Format::Readable, preserve_space)),
            );
        } else {
            let mut children = std::collections::BTreeMap::<String, Vec<Value>>::new();
            for item in content {
                if let Content::Child(child) = item {
                    let (name, value) = child.into_value(Format::Readable, preserve_space);
                    children.entry(name).or_default().push(value);
                }
            }
            fields.extend(children.into_iter().map(|(name, mut siblings)| {
                let value = if siblings.len() == 1 {
                    siblings.remove(0)
                } else {
                    Value::Array(siblings)
                };
                (name, value)
            }));
        }
    } else {
        let text = match content.into_iter().next() {
            Some(Content::Text(text)) => text,
            _ => String::new(),
        };
        if fields.is_empty() {
            return Value::String(text);
        }
        if !text.is_empty() {
            fields.insert("#text".into(), Value::String(text));
        }
    }
    Value::Object(fields)
}

fn ordered_content(content: Vec<Content>, format: Format, preserve_space: bool) -> Vec<Value> {
    content
        .into_iter()
        .map(|item| match item {
            Content::Text(text) => Value::String(text),
            Content::Child(child) => {
                Value::Object(Map::from_iter([child.into_value(format, preserve_space)]))
            }
        })
        .collect()
}

fn xml_whitespace(text: &str) -> bool {
    text.chars().all(|c| matches!(c, ' ' | '\t' | '\n' | '\r'))
}

pub(crate) fn validate(input: &str) -> Result<(), &'static str> {
    parse(input).map(|_| ())
}
pub(crate) fn convert(input: &str, format: Format) -> Result<String, &'static str> {
    let root = Map::from_iter([parse(input)?.into_value(format, false)]);
    serde_json::to_string_pretty(&root).map_err(|_| "Could not format JSON.")
}

fn parse(input: &str) -> Result<Element, &'static str> {
    if input.len() > MAX_INPUT_BYTES {
        return Err("XML input exceeds 128 KiB.");
    }
    if input.trim().is_empty() {
        return Err("Paste XML to convert.");
    }
    validate_chars(input)?;

    let mut reader = NsReader::from_str(input);
    reader.config_mut().check_comments = true;
    let mut elements = Vec::new();
    let mut root = None;
    loop {
        let position = reader.buffer_position();
        match reader.read_event().map_err(|_| INVALID)? {
            Event::Start(tag) => {
                elements.push(read_element(&tag, &reader, elements.len(), root.is_some())?);
            }
            Event::Empty(tag) => {
                let element = read_element(&tag, &reader, elements.len(), root.is_some())?;
                finish(element, &mut elements, &mut root);
            }
            Event::End(_) => {
                let element = elements.pop().ok_or(INVALID)?;
                finish(element, &mut elements, &mut root);
            }
            Event::Text(text) => {
                let text = text.xml10_content().map_err(|_| INVALID)?;
                if text.contains("]]>") {
                    return Err(INVALID);
                }
                if let Some(element) = elements.last_mut() {
                    append_text(element, &text);
                } else if !xml_whitespace(&text) {
                    return Err(INVALID);
                }
            }
            Event::CData(text) => {
                let element = elements.last_mut().ok_or(INVALID)?;
                append_text(element, &text.xml10_content().map_err(|_| INVALID)?);
            }
            Event::GeneralRef(reference) => {
                let element = elements.last_mut().ok_or(INVALID)?;
                if let Some(character) = reference.resolve_char_ref().map_err(|_| INVALID)? {
                    let mut encoded = [0; 4];
                    let text = character.encode_utf8(&mut encoded);
                    validate_chars(text)?;
                    append_text(element, text);
                } else {
                    let name = reference.decode().map_err(|_| INVALID)?;
                    append_text(element, resolve_xml_entity(&name).ok_or(INVALID)?);
                }
            }
            Event::DocType(_) => return Err("XML document type declarations are unsupported."),
            Event::Decl(declaration) => {
                if position != 0 {
                    return Err(INVALID);
                }
                if declaration.version().map_err(|_| INVALID)?.as_ref() != b"1.0" {
                    return Err("Only XML 1.0 is supported.");
                }
            }
            Event::Comment(_) | Event::PI(_) => {}
            Event::Eof => break,
        }
    }
    if !elements.is_empty() {
        return Err(INVALID);
    }
    root.ok_or(INVALID)
}

fn read_element(
    tag: &BytesStart<'_>,
    reader: &NsReader<&[u8]>,
    depth: usize,
    root_complete: bool,
) -> Result<Element, &'static str> {
    if root_complete {
        return Err(INVALID);
    }
    if depth == MAX_DEPTH {
        return Err("XML nesting exceeds 32 elements.");
    }
    Element::read(tag, reader)
}

fn finish(element: Element, parents: &mut [Element], root: &mut Option<Element>) {
    if let Some(parent) = parents.last_mut() {
        parent.content.push(Content::Child(element));
    } else {
        *root = Some(element);
    }
}

fn append_text(element: &mut Element, text: &str) {
    if let Some(Content::Text(previous)) = element.content.last_mut() {
        previous.push_str(text);
    } else if !text.is_empty() {
        element.content.push(Content::Text(text.to_owned()));
    }
}

fn qualified_name(bytes: &[u8]) -> Result<&str, &'static str> {
    let name = std::str::from_utf8(bytes).map_err(|_| INVALID)?;
    let mut parts = name.split(':');
    if parts.next().is_some_and(valid_name_part)
        && parts.next().is_none_or(valid_name_part)
        && parts.next().is_none()
    {
        Ok(name)
    } else {
        Err(INVALID)
    }
}

fn valid_name_part(part: &str) -> bool {
    fn start(c: char) -> bool {
        matches!(c, 'A'..='Z' | 'a'..='z' | '_' | '\u{C0}'..='\u{D6}' | '\u{D8}'..='\u{F6}'
            | '\u{F8}'..='\u{2FF}' | '\u{370}'..='\u{37D}' | '\u{37F}'..='\u{1FFF}'
            | '\u{200C}'..='\u{200D}' | '\u{2070}'..='\u{218F}' | '\u{2C00}'..='\u{2FEF}'
            | '\u{3001}'..='\u{D7FF}' | '\u{F900}'..='\u{FDCF}' | '\u{FDF0}'..='\u{FFFD}'
            | '\u{10000}'..='\u{EFFFF}')
    }
    let mut chars = part.chars();
    chars.next().is_some_and(start)
        && chars.all(|c| start(c) || matches!(c, '-' | '.' | '0'..='9' | '\u{B7}' | '\u{300}'..='\u{36F}' | '\u{203F}'..='\u{2040}'))
}

fn validate_chars(text: &str) -> Result<(), &'static str> {
    if text.chars().all(|c| matches!(c, '\t' | '\n' | '\r' | '\u{20}'..='\u{D7FF}' | '\u{E000}'..='\u{FFFD}' | '\u{10000}'..='\u{10FFFF}')) {
        Ok(())
    } else {
        Err(INVALID)
    }
}

// Compare declarations locally. Never fetch schemas referenced by imports/includes.
pub(crate) fn structure(
    text: &str,
) -> Result<std::collections::BTreeMap<String, String>, &'static str> {
    use std::collections::BTreeMap;
    fn walk(
        node: &Element,
        parent: &str,
        seen: &mut BTreeMap<String, usize>,
        out: &mut BTreeMap<String, String>,
    ) -> Result<(), &'static str> {
        let kind = node.name.rsplit(':').next().unwrap_or_default();
        let mut key = format!("{parent}/{kind}");
        let identity = if kind == "enumeration" {
            "value"
        } else if node.attributes.contains_key("ref") {
            "ref"
        } else {
            "name"
        };
        if let Some(value) = node.attributes.get(identity) {
            key.push_str(&format!("[{value}]"));
        }
        if key.len() > 1024 || out.len() > 12000 {
            return Err("Structure too large for preview");
        }
        let index = seen.entry(key.clone()).or_default();
        *index += 1;
        if *index > 1 {
            key.push_str(&format!("#{}", *index));
        }
        out.insert(
            key.clone(),
            node.attributes
                .get("minOccurs")
                .and_then(Value::as_str)
                .map_or("present".to_owned(), |n| format!("minOccurs={n}")),
        );
        for (name, value) in &node.attributes {
            if name != identity && name != "minOccurs" {
                out.insert(
                    format!("{key}/@{name}"),
                    value.as_str().unwrap_or_default().into(),
                );
            }
        }
        let mut children = BTreeMap::new();
        let mut position = 0;
        for item in &node.content {
            match item {
                Content::Child(child) => walk(child, &key, &mut children, out)?,
                Content::Text(t) if !t.trim().is_empty() => {
                    position += 1;
                    out.insert(format!("{key}/text[{position}]"), t.clone());
                }
                Content::Text(_) => {}
            }
        }
        Ok(())
    }
    let mut out = BTreeMap::new();
    walk(
        &parse(text.trim_start_matches('\u{feff}'))?,
        "",
        &mut BTreeMap::new(),
        &mut out,
    )?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn convert(input: &str) -> Result<String, &'static str> {
        super::convert(input, Format::Detailed)
    }

    fn readable(input: &str) -> Value {
        serde_json::from_str(&super::convert(input, Format::Readable).unwrap()).unwrap()
    }

    #[test]
    fn customer_review_xml_uses_named_fields_and_leaf_strings() {
        let xml = r#"<NS1:CustomerReviewStatus xmlns:NS1="http://temenos.com/SAV2">
    <WebRequestCommon>

        <userName></userName>
    </WebRequestCommon>
    <CUSTOMERAMRREVIEWSTATUSType id="123">
        <NS2:ReviewStatus xmlns:NS2="http://temenos.com/CUSTOMERAMRREVIEWSTATUS">REQUIRE.UPDATE</NS2:ReviewStatus>
    </CUSTOMERAMRREVIEWSTATUSType>
</NS1:CustomerReviewStatus>"#;
        assert_eq!(
            readable(xml),
            serde_json::json!({
                "NS1:CustomerReviewStatus": {
                    "@attributes": {"xmlns:NS1": "http://temenos.com/SAV2"},
                    "WebRequestCommon": {"userName": ""},
                    "CUSTOMERAMRREVIEWSTATUSType": {
                        "@attributes": {"id": "123"},
                        "NS2:ReviewStatus": {
                            "@attributes": {"xmlns:NS2": "http://temenos.com/CUSTOMERAMRREVIEWSTATUS"},
                            "#text": "REQUIRE.UPDATE"
                        }
                    }
                }
            })
        );
    }

    #[test]
    fn readable_output_groups_repeats_and_preserves_mixed_and_explicit_whitespace() {
        assert_eq!(
            readable("<r><v>01</v><v/><p>A<b/> <i/> B</p><s xml:space='preserve'> <b/> </s></r>"),
            serde_json::json!({"r": {
                "v": ["01", ""],
                "p": {"#content": ["A", {"b": ""}, " ", {"i": ""}, " B"]},
                "s": {"@attributes": {"xml:space": "preserve"}, "#content": [" ", {"b": ""}, " "]}
            }})
        );
    }

    #[test]
    fn preserves_namespaces_strings_and_mixed_content_in_order() {
        let json = convert(concat!(
            "<?xml version='1.0'?>",
            "<p:root xmlns:p='urn:test' p:id='001'>",
            "ខ្មែរ &amp; <![CDATA[<raw>]]><item/><item xmlns:p='urn:test'>42</item> tail</p:root>",
        ))
        .unwrap();
        let parsed: Value = serde_json::from_str(&json).unwrap();
        assert_eq!(
            parsed,
            serde_json::json!({
                "p:root": {
                    "@attributes": {"xmlns:p": "urn:test", "p:id": "001"},
                    "#content": [
                        "ខ្មែរ & <raw>",
                        {"item": {"@attributes": {}, "#content": []}},
                        {"item": {"@attributes": {"xmlns:p": "urn:test"}, "#content": ["42"]}},
                        " tail"
                    ]
                }
            })
        );
    }

    #[test]
    fn rejects_malformed_documents_and_unresolved_names() {
        for xml in [
            "",
            "<a>",
            "<a></b>",
            "<a/><b/>",
            "<a/>tail",
            "<1a/>",
            "<p:a/>",
            "<a x='1' x='2'/>",
            "<a x='<bad'/>",
            "<a>&undefined;</a>",
            "<a>&#1;</a>",
            "<a xmlns:p='urn:a' xmlns:q='urn:a' p:id='1' q:id='2'/>",
        ] {
            assert!(convert(xml).is_err(), "{xml}");
        }
        assert!(convert("<a>&#x1F600;</a>").unwrap().contains('😀'));
    }

    #[test]
    fn rejects_doctypes_and_enforces_input_limits() {
        assert_eq!(
            convert("<!DOCTYPE a SYSTEM 'file:///example'><a/>"),
            Err("XML document type declarations are unsupported.")
        );
        assert!(convert("<a><![CDATA[<!DOCTYPE a>]]></a>").is_ok());
        assert_eq!(
            convert(&" ".repeat(MAX_INPUT_BYTES + 1)),
            Err("XML input exceeds 128 KiB.")
        );
        let nested = |depth| format!("{}{}", "<a>".repeat(depth), "</a>".repeat(depth));
        assert!(convert(&nested(MAX_DEPTH)).is_ok());
        assert_eq!(
            convert(&nested(MAX_DEPTH + 1)),
            Err("XML nesting exceeds 32 elements.")
        );
    }
}
