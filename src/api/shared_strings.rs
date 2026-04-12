use crate::error::Result;
use crate::xml::shared_strings::{
    RichTextRunXml, SharedStringsXml, StringItemTextXml, StringItemXml,
};
use rustc_hash::FxHashMap;

pub struct SharedStrings {
    pub strings: Vec<StringItemXml>,
    map: FxHashMap<StringItemXml, usize>,
}

impl Default for SharedStrings {
    fn default() -> Self {
        Self::new()
    }
}

impl SharedStrings {
    pub fn new() -> Self {
        Self {
            strings: Vec::new(),
            map: FxHashMap::default(),
        }
    }

    pub fn from_xml_bytes(data: &[u8]) -> Result<Self> {
        let xml: SharedStringsXml = quick_xml::de::from_reader(data)?;
        let mut strings = Vec::with_capacity(xml.string_item.len());

        let mut map = FxHashMap::default();
        map.reserve(xml.string_item.len());

        for (idx, item) in xml.string_item.into_iter().enumerate() {
            map.insert(item.clone(), idx);
            strings.push(item);
        }

        Ok(Self { strings, map })
    }

    pub fn to_xml_bytes(&self) -> Result<Vec<u8>> {
        let count = self.strings.len();
        let xml = SharedStringsXml {
            xmlns: "http://schemas.openxmlformats.org/spreadsheetml/2006/main".to_string(),
            count: Some(count),
            unique_count: Some(count),
            string_item: self.strings.clone(),
        };

        let mut buf = String::new();
        buf.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
        buf.push('\n');
        quick_xml::se::to_writer(&mut buf, &xml)?;
        Ok(buf.into_bytes())
    }

    pub fn add_string(&mut self, s: String) -> usize {
        let item = StringItemXml {
            t: Some(StringItemTextXml {
                text: s,
                space: "preserve".to_string(),
            }),
            runs: vec![],
        };
        self.add_item(item)
    }

    pub fn add_rich_text(&mut self, runs: Vec<RichTextRunXml>) -> usize {
        let item = StringItemXml { t: None, runs };
        self.add_item(item)
    }

    fn add_item(&mut self, item: StringItemXml) -> usize {
        if let Some(&idx) = self.map.get(&item) {
            idx
        } else {
            let idx = self.strings.len();
            self.map.insert(item.clone(), idx);
            self.strings.push(item);
            idx
        }
    }

    /// Retrieve the plain string value (dropping rich text formatting)
    pub fn get_string(&self, index: usize) -> Option<String> {
        self.strings.get(index).map(|item| {
            if let Some(t) = &item.t {
                t.text.clone()
            } else {
                item.runs
                    .iter()
                    .map(|r| r.t.text.clone())
                    .collect::<Vec<String>>()
                    .join("")
            }
        })
    }
}
