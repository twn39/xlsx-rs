use crate::xml::worksheet::CellXml;

#[derive(Debug, Clone)]
pub enum CellValue {
    String(String),
    Number(f64),
    Boolean(bool),
    SharedString(usize),
    Error(String),
    Empty,
}

#[derive(Debug, Clone)]
pub struct Cell {
    pub value: CellValue,
    pub formula: Option<String>,
    pub style_id: Option<u32>,
}

impl Cell {
    pub fn new(value: CellValue) -> Self {
        Self {
            value,
            formula: None,
            style_id: None,
        }
    }

    pub fn with_style(mut self, style_id: u32) -> Self {
        self.style_id = Some(style_id);
        self
    }

    pub fn set_style(&mut self, style_id: u32) -> &mut Self {
        self.style_id = Some(style_id);
        self
    }

    pub fn from_xml(xml: &CellXml) -> Self {
        let value = match xml.t.as_deref() {
            Some("s") => {
                if let Some(v) = &xml.v {
                    if let Ok(idx) = v.parse::<usize>() {
                        CellValue::SharedString(idx)
                    } else {
                        CellValue::Empty
                    }
                } else {
                    CellValue::Empty
                }
            }
            Some("b") => {
                if let Some(v) = &xml.v {
                    CellValue::Boolean(v == "1")
                } else {
                    CellValue::Empty
                }
            }
            // Add other types as needed: "n" for number, "e" for error, etc.
            Some("n") | None => {
                if let Some(v) = &xml.v {
                    if let Ok(num) = v.parse::<f64>() {
                        CellValue::Number(num)
                    } else {
                        CellValue::String(v.clone())
                    }
                } else {
                    CellValue::Empty
                }
            }
            _ => {
                if let Some(v) = &xml.v {
                    CellValue::String(v.clone())
                } else {
                    CellValue::Empty
                }
            }
        };

        Self {
            value,
            formula: xml.f.clone(),
            style_id: xml.s,
        }
    }

    pub fn to_xml(&self, row: u32, col: u32) -> CellXml {
        let r = crate::utils::coordinate::index_to_coordinate(col, row);
        let (t, v) = match &self.value {
            CellValue::String(s) => (Some("str".to_string()), Some(s.clone())),
            CellValue::SharedString(idx) => (Some("s".to_string()), Some(idx.to_string())),
            CellValue::Number(n) => (Some("n".to_string()), Some(n.to_string())),
            CellValue::Boolean(b) => (
                Some("b".to_string()),
                Some(if *b { "1".to_string() } else { "0".to_string() }),
            ),
            CellValue::Empty => (None, None),
            CellValue::Error(e) => (Some("e".to_string()), Some(e.clone())),
        };

        CellXml {
            r,
            t,
            s: self.style_id,
            f: self.formula.clone(),
            v,
        }
    }
}
