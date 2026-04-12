use crate::xml::shared_strings::{RichTextRunXml, StringItemTextXml};
use crate::xml::styles::{ColorXml, EmptyXml, FontXml, NameXml, SizeXml};

/// A builder to construct Rich Text (multiple styled segments within a single cell).
#[derive(Default, Clone)]
pub struct RichText {
    pub(crate) runs: Vec<RichTextRunXml>,
}

impl RichText {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a plain text segment without any formatting.
    pub fn add_text(mut self, text: &str) -> Self {
        self.runs.push(RichTextRunXml {
            pr: None,
            t: StringItemTextXml {
                text: text.to_string(),
                space: "preserve".to_string(),
            },
        });
        self
    }

    /// Adds a fully customized text segment.
    pub fn add_custom_text(
        mut self,
        text: &str,
        font_name: Option<&str>,
        size: Option<f64>,
        color: Option<&str>,
        bold: bool,
        italic: bool,
    ) -> Self {
        let mut font = FontXml::default();
        let mut has_pr = false;

        if let Some(name) = font_name {
            font.name = Some(NameXml {
                val: name.to_string(),
            });
            has_pr = true;
        }
        if let Some(sz) = size {
            font.sz = Some(SizeXml {
                val: sz.to_string(),
            });
            has_pr = true;
        }
        if let Some(c) = color {
            font.color = Some(ColorXml {
                rgb: Some(c.to_string()),
            });
            has_pr = true;
        }
        if bold {
            font.bold = Some(EmptyXml {});
            has_pr = true;
        }
        if italic {
            font.italic = Some(EmptyXml {});
            has_pr = true;
        }

        self.runs.push(RichTextRunXml {
            pr: if has_pr { Some(font) } else { None },
            t: StringItemTextXml {
                text: text.to_string(),
                space: "preserve".to_string(),
            },
        });
        self
    }
}
