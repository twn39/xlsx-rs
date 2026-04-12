use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(rename = "table")]
pub struct TableXml {
    #[serde(rename = "@xmlns", default = "default_xmlns")]
    pub xmlns: String,

    #[serde(rename = "@id")]
    pub id: u32,

    #[serde(rename = "@name")]
    pub name: String,

    #[serde(rename = "@displayName")]
    pub display_name: String,

    #[serde(rename = "@ref")]
    pub ref_range: String,

    #[serde(rename = "@headerRowCount", skip_serializing_if = "Option::is_none")]
    pub header_row_count: Option<u8>,

    #[serde(rename = "@totalsRowShown", skip_serializing_if = "Option::is_none")]
    pub totals_row_shown: Option<u8>,

    #[serde(rename = "autoFilter")]
    pub auto_filter: AutoFilterXml,

    #[serde(rename = "tableColumns")]
    pub table_columns: TableColumnsXml,

    #[serde(rename = "tableStyleInfo")]
    pub table_style_info: TableStyleInfoXml,
}

fn default_xmlns() -> String {
    "http://schemas.openxmlformats.org/spreadsheetml/2006/main".to_string()
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct AutoFilterXml {
    #[serde(rename = "@ref")]
    pub ref_range: String,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct TableColumnsXml {
    #[serde(rename = "@count")]
    pub count: usize,

    #[serde(rename = "tableColumn", default)]
    pub table_column: Vec<TableColumnXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct TableColumnXml {
    #[serde(rename = "@id")]
    pub id: u32,

    #[serde(rename = "@name")]
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct TableStyleInfoXml {
    #[serde(rename = "@name")]
    pub name: String,

    #[serde(rename = "@showFirstColumn")]
    pub show_first_column: u8,

    #[serde(rename = "@showLastColumn")]
    pub show_last_column: u8,

    #[serde(rename = "@showRowStripes")]
    pub show_row_stripes: u8,

    #[serde(rename = "@showColumnStripes")]
    pub show_column_stripes: u8,
}
