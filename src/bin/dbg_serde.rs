use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct WorksheetXml {
    #[serde(rename = "pivotTables", skip_serializing_if = "Option::is_none")]
    pub pivot_tables: Option<PivotTablesXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct PivotTablesXml {
    #[serde(rename = "pivotTable", default)]
    pub pivot_tables: Vec<PivotTableRefXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct PivotTableRefXml {
    #[serde(rename = "@cacheId")]
    pub cache_id: u32,
    #[serde(rename = "@name")]
    pub name: String,
    #[serde(rename = "@r:id")]
    pub r_id: String,
}

fn main() {
    let p = WorksheetXml {
        pivot_tables: Some(PivotTablesXml {
            pivot_tables: vec![PivotTableRefXml { cache_id: 1, name: "T".into(), r_id: "rId1".into() }]
        })
    };
    let mut buf = String::new();
    quick_xml::se::to_writer(&mut buf, &p).unwrap();
    println!("{}", buf);
}
