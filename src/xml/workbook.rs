use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(rename = "workbook")]
pub struct WorkbookXml {
    #[serde(rename = "@xmlns", default = "default_xmlns")]
    pub xmlns: String,

    #[serde(rename = "@xmlns:r", default = "default_xmlns_r")]
    pub xmlns_r: String,

    #[serde(rename = "sheets", default)]
    pub sheets: SheetsXml,

    #[serde(rename = "pivotCaches", skip_serializing_if = "Option::is_none")]
    pub pivot_caches: Option<PivotCachesXml>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct PivotCachesXml {
    #[serde(rename = "pivotCache", default)]
    pub pivot_caches: Vec<PivotCacheXml>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct PivotCacheXml {
    #[serde(rename = "@cacheId")]
    pub cache_id: u32,
    #[serde(rename = "@r:id")]
    pub r_id: String,
}


fn default_xmlns() -> String {
    "http://schemas.openxmlformats.org/spreadsheetml/2006/main".to_string()
}

fn default_xmlns_r() -> String {
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships".to_string()
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct SheetsXml {
    #[serde(rename = "sheet", default)]
    pub sheets: Vec<SheetXml>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct SheetXml {
    #[serde(rename = "@name")]
    pub name: String,

    #[serde(rename = "@sheetId")]
    pub sheet_id: u32,

    #[serde(rename = "@r:id", alias = "@id")]
    pub r_id: String,
}
