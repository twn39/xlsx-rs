use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(rename = "sst")]
pub struct SharedStringsXml {
    #[serde(rename = "@xmlns", default = "default_xmlns")]
    pub xmlns: String,

    #[serde(rename = "@count", skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,

    #[serde(rename = "@uniqueCount", skip_serializing_if = "Option::is_none")]
    pub unique_count: Option<usize>,

    #[serde(rename = "si", default)]
    pub string_item: Vec<StringItemXml>,
}

fn default_xmlns() -> String {
    "http://schemas.openxmlformats.org/spreadsheetml/2006/main".to_string()
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq, Eq, Hash)]
pub struct StringItemXml {
    #[serde(rename = "t", skip_serializing_if = "Option::is_none")]
    pub t: Option<StringItemTextXml>,

    #[serde(rename = "r", skip_serializing_if = "Vec::is_empty", default)]
    pub runs: Vec<RichTextRunXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq, Eq, Hash)]
pub struct StringItemTextXml {
    #[serde(rename = "$value")]
    pub text: String,
    // Add xml:space="preserve" to avoid whitespace trimming issues
    #[serde(rename = "@xml:space", default = "default_space")]
    pub space: String,
}

fn default_space() -> String {
    "preserve".to_string()
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq, Eq, Hash)]
pub struct RichTextRunXml {
    #[serde(rename = "rPr", skip_serializing_if = "Option::is_none")]
    pub pr: Option<crate::xml::styles::FontXml>,

    #[serde(rename = "t")]
    pub t: StringItemTextXml,
}
