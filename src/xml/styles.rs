use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(rename = "styleSheet")]
pub struct StyleSheetXml {
    #[serde(rename = "@xmlns", default = "default_xmlns")]
    pub xmlns: String,

    #[serde(rename = "numFmts", skip_serializing_if = "Option::is_none")]
    pub num_fmts: Option<NumFmtsXml>,

    #[serde(rename = "fonts", skip_serializing_if = "Option::is_none")]
    pub fonts: Option<FontsXml>,

    #[serde(rename = "fills", skip_serializing_if = "Option::is_none")]
    pub fills: Option<FillsXml>,

    #[serde(rename = "borders", skip_serializing_if = "Option::is_none")]
    pub borders: Option<BordersXml>,

    #[serde(rename = "cellStyleXfs", skip_serializing_if = "Option::is_none")]
    pub cell_style_xfs: Option<CellStyleXfsXml>,
    
    #[serde(rename = "cellXfs", skip_serializing_if = "Option::is_none")]
    pub cell_xfs: Option<CellXfsXml>,

    #[serde(rename = "cellStyles", skip_serializing_if = "Option::is_none")]
    pub cell_styles: Option<CellStylesXml>,

    #[serde(rename = "dxfs", skip_serializing_if = "Option::is_none")]
    pub dxfs: Option<DxfsXml>,

    #[serde(rename = "tableStyles", skip_serializing_if = "Option::is_none")]
    pub table_styles: Option<TableStylesXml>,
}

fn default_xmlns() -> String {
    "http://schemas.openxmlformats.org/spreadsheetml/2006/main".to_string()
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq, Eq, Hash)]
pub struct NumFmtsXml {
    #[serde(rename = "@count", skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,

    #[serde(rename = "numFmt", default)]
    pub num_fmts: Vec<NumFmtXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq, Eq, Hash)]
pub struct NumFmtXml {
    #[serde(rename = "@numFmtId")]
    pub num_fmt_id: u32,

    #[serde(rename = "@formatCode")]
    pub format_code: String,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq, Eq, Hash)]
pub struct FontsXml {
    #[serde(rename = "@count", skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,

    #[serde(rename = "font", default)]
    pub fonts: Vec<FontXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq, Eq, Hash)]
pub struct FontXml {
    #[serde(rename = "b", skip_serializing_if = "Option::is_none")]
    pub bold: Option<EmptyXml>,

    #[serde(rename = "i", skip_serializing_if = "Option::is_none")]
    pub italic: Option<EmptyXml>,

    #[serde(rename = "color", skip_serializing_if = "Option::is_none")]
    pub color: Option<ColorXml>,

    #[serde(rename = "name", skip_serializing_if = "Option::is_none")]
    pub name: Option<NameXml>,

    #[serde(rename = "sz", skip_serializing_if = "Option::is_none")]
    pub sz: Option<SizeXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq, Eq, Hash)]
pub struct EmptyXml {}

#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq, Eq, Hash)]
pub struct ColorXml {
    #[serde(rename = "@rgb", skip_serializing_if = "Option::is_none")]
    pub rgb: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq, Eq, Hash)]
pub struct NameXml {
    #[serde(rename = "@val")]
    pub val: String,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq, Eq, Hash)]
pub struct SizeXml {
    #[serde(rename = "@val")]
    pub val: String, // Changed to String to allow Eq and Hash
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq, Eq, Hash)]
pub struct FillsXml {
    #[serde(rename = "@count", skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,

    #[serde(rename = "fill", default)]
    pub fills: Vec<FillXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq, Eq, Hash)]
pub struct FillXml {
    #[serde(rename = "patternFill", skip_serializing_if = "Option::is_none")]
    pub pattern_fill: Option<PatternFillXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq, Eq, Hash)]
pub struct PatternFillXml {
    #[serde(rename = "@patternType", skip_serializing_if = "String::is_empty")]
    pub pattern_type: String,

    #[serde(rename = "fgColor", skip_serializing_if = "Option::is_none")]
    pub fg_color: Option<ColorXml>,

    #[serde(rename = "bgColor", skip_serializing_if = "Option::is_none")]
    pub bg_color: Option<ColorXml>,
}
#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq, Eq, Hash)]
pub struct BordersXml {
    #[serde(rename = "@count", skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,

    #[serde(rename = "border", default)]
    pub borders: Vec<BorderXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq, Eq, Hash)]
pub struct BorderXml {
    #[serde(rename = "left", skip_serializing_if = "Option::is_none")]
    pub left: Option<BorderPrXml>,
    #[serde(rename = "right", skip_serializing_if = "Option::is_none")]
    pub right: Option<BorderPrXml>,
    #[serde(rename = "top", skip_serializing_if = "Option::is_none")]
    pub top: Option<BorderPrXml>,
    #[serde(rename = "bottom", skip_serializing_if = "Option::is_none")]
    pub bottom: Option<BorderPrXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq, Eq, Hash)]
pub struct BorderPrXml {
    #[serde(rename = "@style", skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    #[serde(rename = "color", skip_serializing_if = "Option::is_none")]
    pub color: Option<ColorXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq, Eq, Hash)]
pub struct CellStyleXfsXml {
    #[serde(rename = "@count", skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,

    #[serde(rename = "xf", default)]
    pub xfs: Vec<XfXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq, Eq, Hash)]
pub struct CellStylesXml {
    #[serde(rename = "@count", skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,

    #[serde(rename = "cellStyle", default)]
    pub cell_styles: Vec<CellStyleXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq, Eq, Hash)]
pub struct CellStyleXml {
    #[serde(rename = "@name")]
    pub name: String,

    #[serde(rename = "@xfId")]
    pub xf_id: u32,

    #[serde(rename = "@builtinId", skip_serializing_if = "Option::is_none")]
    pub builtin_id: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq, Eq, Hash)]
pub struct CellXfsXml {
    #[serde(rename = "@count", skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,

    #[serde(rename = "xf", default)]
    pub xfs: Vec<XfXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq, Eq, Hash)]
pub struct AlignmentXml {
    #[serde(rename = "@horizontal", skip_serializing_if = "Option::is_none")]
    pub horizontal: Option<String>,
    #[serde(rename = "@vertical", skip_serializing_if = "Option::is_none")]
    pub vertical: Option<String>,
    #[serde(rename = "@wrapText", skip_serializing_if = "Option::is_none")]
    pub wrap_text: Option<u8>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq, Eq, Hash)]
pub struct TableStylesXml {
    #[serde(rename = "@count")]
    pub count: usize,
    #[serde(rename = "@defaultTableStyle")]
    pub default_table_style: String,
    #[serde(rename = "@defaultPivotStyle")]
    pub default_pivot_style: String,
}
#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq, Eq, Hash)]
pub struct DxfsXml {
    #[serde(rename = "@count", skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,

    #[serde(rename = "dxf", default)]
    pub dxfs: Vec<DxfXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq, Eq, Hash)]
pub struct DxfXml {
    #[serde(rename = "font", skip_serializing_if = "Option::is_none")]
    pub font: Option<FontXml>,
    
    #[serde(rename = "fill", skip_serializing_if = "Option::is_none")]
    pub fill: Option<FillXml>,
    
    #[serde(rename = "border", skip_serializing_if = "Option::is_none")]
    pub border: Option<BorderXml>,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq, Eq, Hash)]
pub struct XfXml {
    #[serde(rename = "@numFmtId", skip_serializing_if = "Option::is_none")]
    pub num_fmt_id: Option<u32>,

    #[serde(rename = "@fontId", skip_serializing_if = "Option::is_none")]
    pub font_id: Option<u32>,

    #[serde(rename = "@fillId", skip_serializing_if = "Option::is_none")]
    pub fill_id: Option<u32>,

    #[serde(rename = "@borderId", skip_serializing_if = "Option::is_none")]
    pub border_id: Option<u32>,

    #[serde(rename = "@applyNumberFormat", skip_serializing_if = "Option::is_none")]
    pub apply_number_format: Option<u8>,

    #[serde(rename = "@applyFont", skip_serializing_if = "Option::is_none")]
    pub apply_font: Option<u8>,

    #[serde(rename = "@applyFill", skip_serializing_if = "Option::is_none")]
    pub apply_fill: Option<u8>,

    #[serde(rename = "@applyBorder", skip_serializing_if = "Option::is_none")]
    pub apply_border: Option<u8>,

    #[serde(rename = "@applyAlignment", skip_serializing_if = "Option::is_none")]
    pub apply_alignment: Option<u8>,

    #[serde(rename = "alignment", skip_serializing_if = "Option::is_none")]
    pub alignment: Option<AlignmentXml>,
}
