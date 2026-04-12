use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(rename = "worksheet")]
pub struct WorksheetXml {
    #[serde(rename = "@xmlns", default = "default_xmlns")]
    pub xmlns: String,

    #[serde(rename = "@xmlns:r", default = "default_xmlns_r")]
    pub xmlns_r: String,

    #[serde(rename = "sheetViews", skip_serializing_if = "Option::is_none")]
    pub sheet_views: Option<SheetViewsXml>,

    #[serde(rename = "sheetFormatPr", skip_serializing_if = "Option::is_none")]
    pub sheet_format_pr: Option<SheetFormatPrXml>,

    #[serde(rename = "cols", skip_serializing_if = "Option::is_none")]
    pub cols: Option<ColsXml>,

    #[serde(rename = "sheetData")]
    pub sheet_data: SheetDataXml,

    #[serde(rename = "mergeCells", skip_serializing_if = "Option::is_none")]
    pub merge_cells: Option<MergeCellsXml>,

    #[serde(
        rename = "conditionalFormatting",
        skip_serializing_if = "Vec::is_empty",
        default
    )]
    pub conditional_formatting: Vec<ConditionalFormattingXml>,

    #[serde(rename = "dataValidations", skip_serializing_if = "Option::is_none")]
    pub data_validations: Option<DataValidationsXml>,

    #[serde(rename = "hyperlinks", skip_serializing_if = "Option::is_none")]
    pub hyperlinks: Option<HyperlinksXml>,

    #[serde(rename = "printOptions", skip_serializing_if = "Option::is_none")]
    pub print_options: Option<PrintOptionsXml>,

    #[serde(rename = "pageMargins", skip_serializing_if = "Option::is_none")]
    pub page_margins: Option<PageMarginsXml>,

    #[serde(rename = "pageSetup", skip_serializing_if = "Option::is_none")]
    pub page_setup: Option<PageSetupXml>,

    #[serde(rename = "headerFooter", skip_serializing_if = "Option::is_none")]
    pub header_footer: Option<HeaderFooterXml>,

    #[serde(rename = "drawing", skip_serializing_if = "Option::is_none")]
    pub drawing: Option<DrawingXml>,

    #[serde(rename = "legacyDrawing", skip_serializing_if = "Option::is_none")]
    pub legacy_drawing: Option<DrawingXml>,

    #[serde(rename = "pivotTables", skip_serializing_if = "Option::is_none")]
    pub pivot_tables: Option<PivotTablesXml>,

    #[serde(rename = "tableParts", skip_serializing_if = "Option::is_none")]
    pub table_parts: Option<TablePartsXml>,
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


fn default_xmlns() -> String {
    "http://schemas.openxmlformats.org/spreadsheetml/2006/main".to_string()
}

fn default_xmlns_r() -> String {
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships".to_string()
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct SheetViewsXml {
    #[serde(rename = "sheetView", default)]
    pub sheet_views: Vec<SheetViewXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct SheetViewXml {
    #[serde(rename = "@tabSelected", skip_serializing_if = "Option::is_none")]
    pub tab_selected: Option<u8>,

    #[serde(rename = "@workbookViewId")]
    pub workbook_view_id: u32,

    #[serde(rename = "pane", skip_serializing_if = "Option::is_none")]
    pub pane: Option<PaneXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct PaneXml {
    #[serde(rename = "@xSplit", skip_serializing_if = "Option::is_none")]
    pub x_split: Option<u32>,

    #[serde(rename = "@ySplit", skip_serializing_if = "Option::is_none")]
    pub y_split: Option<u32>,

    #[serde(rename = "@topLeftCell", skip_serializing_if = "Option::is_none")]
    pub top_left_cell: Option<String>,

    #[serde(rename = "@activePane", skip_serializing_if = "Option::is_none")]
    pub active_pane: Option<String>,

    #[serde(rename = "@state", skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct SheetFormatPrXml {
    #[serde(rename = "@defaultRowHeight")]
    pub default_row_height: f64,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct ColsXml {
    #[serde(rename = "col", default)]
    pub cols: Vec<ColXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct ColXml {
    #[serde(rename = "@min")]
    pub min: u32,

    #[serde(rename = "@max")]
    pub max: u32,

    #[serde(rename = "@width")]
    pub width: f64,

    #[serde(rename = "@customWidth", skip_serializing_if = "Option::is_none")]
    pub custom_width: Option<u8>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct SheetDataXml {
    #[serde(rename = "row", default)]
    pub rows: Vec<RowXml>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct RowXml {
    #[serde(rename = "@r")]
    pub r: u32,

    #[serde(rename = "@ht", skip_serializing_if = "Option::is_none")]
    pub ht: Option<f64>,

    #[serde(rename = "@customHeight", skip_serializing_if = "Option::is_none")]
    pub custom_height: Option<u8>,

    #[serde(rename = "c", default)]
    pub cells: Vec<CellXml>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct CellXml {
    #[serde(rename = "@r")]
    pub r: String,

    #[serde(rename = "@t", skip_serializing_if = "Option::is_none")]
    pub t: Option<String>,

    #[serde(rename = "@s", skip_serializing_if = "Option::is_none")]
    pub s: Option<u32>,

    #[serde(rename = "f", skip_serializing_if = "Option::is_none")]
    pub f: Option<String>,

    #[serde(rename = "v", skip_serializing_if = "Option::is_none")]
    pub v: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct MergeCellsXml {
    #[serde(rename = "@count", skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,

    #[serde(rename = "mergeCell", default)]
    pub merge_cell: Vec<MergeCellXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct MergeCellXml {
    #[serde(rename = "@ref")]
    pub ref_str: String,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct HyperlinksXml {
    #[serde(rename = "hyperlink", default)]
    pub hyperlinks: Vec<HyperlinkXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct HyperlinkXml {
    #[serde(rename = "@ref")]
    pub ref_str: String,

    #[serde(rename = "@id")]
    pub r_id: String,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct DrawingXml {
    #[serde(rename = "@id")]
    pub r_id: String,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct TablePartsXml {
    #[serde(rename = "@count")]
    pub count: usize,

    #[serde(rename = "tablePart", default)]
    pub table_parts: Vec<TablePartXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct TablePartXml {
    #[serde(rename = "@id")]
    pub r_id: String,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct ConditionalFormattingXml {
    #[serde(rename = "@sqref")]
    pub sqref: String,
    #[serde(rename = "cfRule", default)]
    pub cf_rules: Vec<CfRuleXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct CfRuleXml {
    #[serde(rename = "@type")]
    pub type_str: String,
    #[serde(rename = "@dxfId", skip_serializing_if = "Option::is_none")]
    pub dxf_id: Option<u32>,
    #[serde(rename = "@priority")]
    pub priority: u32,
    #[serde(rename = "@operator", skip_serializing_if = "Option::is_none")]
    pub operator: Option<String>,
    #[serde(rename = "@stopIfTrue", skip_serializing_if = "Option::is_none")]
    pub stop_if_true: Option<u8>,
    #[serde(rename = "@text", skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(rename = "formula", skip_serializing_if = "Vec::is_empty", default)]
    pub formula: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct DataValidationsXml {
    #[serde(rename = "@count", skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
    #[serde(rename = "dataValidation", default)]
    pub data_validation: Vec<DataValidationXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct DataValidationXml {
    #[serde(rename = "@type", skip_serializing_if = "Option::is_none")]
    pub type_str: Option<String>,
    #[serde(rename = "@allowBlank", skip_serializing_if = "Option::is_none")]
    pub allow_blank: Option<u8>,
    #[serde(rename = "@showInputMessage", skip_serializing_if = "Option::is_none")]
    pub show_input_message: Option<u8>,
    #[serde(rename = "@showErrorMessage", skip_serializing_if = "Option::is_none")]
    pub show_error_message: Option<u8>,
    #[serde(rename = "@sqref")]
    pub sqref: String,
    #[serde(rename = "formula1", skip_serializing_if = "Option::is_none")]
    pub formula1: Option<String>,
    #[serde(rename = "formula2", skip_serializing_if = "Option::is_none")]
    pub formula2: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct PrintOptionsXml {
    #[serde(rename = "@headings", skip_serializing_if = "Option::is_none")]
    pub headings: Option<u8>,
    #[serde(rename = "@gridLines", skip_serializing_if = "Option::is_none")]
    pub grid_lines: Option<u8>,
    #[serde(
        rename = "@horizontalCentered",
        skip_serializing_if = "Option::is_none"
    )]
    pub horizontal_centered: Option<u8>,
    #[serde(rename = "@verticalCentered", skip_serializing_if = "Option::is_none")]
    pub vertical_centered: Option<u8>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PageMarginsXml {
    #[serde(rename = "@left")]
    pub left: f64,
    #[serde(rename = "@right")]
    pub right: f64,
    #[serde(rename = "@top")]
    pub top: f64,
    #[serde(rename = "@bottom")]
    pub bottom: f64,
    #[serde(rename = "@header")]
    pub header: f64,
    #[serde(rename = "@footer")]
    pub footer: f64,
}

impl Default for PageMarginsXml {
    fn default() -> Self {
        Self {
            left: 0.7,
            right: 0.7,
            top: 0.75,
            bottom: 0.75,
            header: 0.3,
            footer: 0.3,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct PageSetupXml {
    #[serde(rename = "@paperSize", skip_serializing_if = "Option::is_none")]
    pub paper_size: Option<u32>,
    #[serde(rename = "@scale", skip_serializing_if = "Option::is_none")]
    pub scale: Option<u32>,
    #[serde(rename = "@fitToWidth", skip_serializing_if = "Option::is_none")]
    pub fit_to_width: Option<u32>,
    #[serde(rename = "@fitToHeight", skip_serializing_if = "Option::is_none")]
    pub fit_to_height: Option<u32>,
    #[serde(rename = "@pageOrder", skip_serializing_if = "Option::is_none")]
    pub page_order: Option<String>,
    #[serde(rename = "@orientation", skip_serializing_if = "Option::is_none")]
    pub orientation: Option<String>,
    #[serde(
        rename = "@useFirstPageNumber",
        skip_serializing_if = "Option::is_none"
    )]
    pub use_first_page_number: Option<u8>,
    #[serde(rename = "@horizontalDpi", skip_serializing_if = "Option::is_none")]
    pub horizontal_dpi: Option<u32>,
    #[serde(rename = "@verticalDpi", skip_serializing_if = "Option::is_none")]
    pub vertical_dpi: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct HeaderFooterXml {
    #[serde(rename = "@alignWithMargins", skip_serializing_if = "Option::is_none")]
    pub align_with_margins: Option<u8>,
    #[serde(rename = "@differentOddEven", skip_serializing_if = "Option::is_none")]
    pub different_odd_even: Option<u8>,
    #[serde(rename = "@differentFirst", skip_serializing_if = "Option::is_none")]
    pub different_first: Option<u8>,

    #[serde(rename = "oddHeader", skip_serializing_if = "Option::is_none")]
    pub odd_header: Option<String>,
    #[serde(rename = "oddFooter", skip_serializing_if = "Option::is_none")]
    pub odd_footer: Option<String>,
    #[serde(rename = "evenHeader", skip_serializing_if = "Option::is_none")]
    pub even_header: Option<String>,
    #[serde(rename = "evenFooter", skip_serializing_if = "Option::is_none")]
    pub even_footer: Option<String>,
    #[serde(rename = "firstHeader", skip_serializing_if = "Option::is_none")]
    pub first_header: Option<String>,
    #[serde(rename = "firstFooter", skip_serializing_if = "Option::is_none")]
    pub first_footer: Option<String>,
}
