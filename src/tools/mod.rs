pub(crate) mod archive;
pub(crate) mod convert;
pub(crate) mod log;
pub(crate) mod xml_formatter;
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub(crate) enum Tool {
    #[default]
    Sql,
    Log,
    Json,
    Xml,
    XmlToJson,
    Wsdl,
    Compare,
    Regex,
    Base64,
    Timestamp,
    Uuid,
    Hash,
}
impl Tool {
    pub(crate) const ALL: [Self; 12] = [
        Self::Sql,
        Self::Log,
        Self::Json,
        Self::Xml,
        Self::XmlToJson,
        Self::Wsdl,
        Self::Compare,
        Self::Regex,
        Self::Base64,
        Self::Timestamp,
        Self::Uuid,
        Self::Hash,
    ];
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Sql => "SQL formatter",
            Self::Log => "Log viewer",
            Self::Json => "JSON formatter",
            Self::XmlToJson => "XML to JSON",
            Self::Xml => "XML formatter",
            Self::Wsdl => "WSDL viewer",
            Self::Compare => "Text compare",
            Self::Regex => "Regex tester",
            Self::Base64 => "Base64",
            Self::Timestamp => "Timestamp",
            Self::Uuid => "UUID generator",
            Self::Hash => "SHA-256",
        }
    }
}
