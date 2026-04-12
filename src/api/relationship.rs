use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct Relationship {
    pub id: String,
    pub rel_type: String,
    pub target: String,
    pub target_mode: Option<String>,
}

#[derive(Default, Debug, Clone)]
pub struct RelationshipManager {
    pub relationships: Vec<Relationship>,
    next_id: u32,
}

impl RelationshipManager {
    pub fn new() -> Self {
        Self {
            relationships: Vec::new(),
            next_id: 1,
        }
    }

    pub fn add(&mut self, rel_type: &str, target: &str, target_mode: Option<&str>) -> String {
        let r_id = format!("rId{}", self.next_id);
        self.next_id += 1;
        self.relationships.push(Relationship {
            id: r_id.clone(),
            rel_type: rel_type.to_string(),
            target: target.to_string(),
            target_mode: target_mode.map(|s| s.to_string()),
        });
        r_id
    }

    pub fn to_xml_string(&self) -> String {
        let mut xml = String::new();
        xml.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n"#);
        xml.push_str(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#);
        for rel in &self.relationships {
            xml.push_str(&format!(
                r#"<Relationship Id="{}" Type="{}" Target="{}""#,
                rel.id, rel.rel_type, rel.target
            ));
            if let Some(ref tm) = rel.target_mode {
                xml.push_str(&format!(r#" TargetMode="{}""#, tm));
            }
            xml.push_str("/>");
        }
        xml.push_str("</Relationships>");
        xml
    }
    
    pub fn is_empty(&self) -> bool {
        self.relationships.is_empty()
    }
}
