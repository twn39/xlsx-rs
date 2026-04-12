#[derive(Debug, Clone)]
pub enum PivotSubtotal {
    Sum,
    Count,
    Average,
    Max,
    Min,
    Product,
    CountNums,
    StdDev,
    StdDevp,
    Var,
    Varp,
}

impl PivotSubtotal {
    pub fn as_str(&self) -> &'static str {
        match self {
            PivotSubtotal::Sum => "sum",
            PivotSubtotal::Count => "count",
            PivotSubtotal::Average => "average",
            PivotSubtotal::Max => "max",
            PivotSubtotal::Min => "min",
            PivotSubtotal::Product => "product",
            PivotSubtotal::CountNums => "countNums",
            PivotSubtotal::StdDev => "stdDev",
            PivotSubtotal::StdDevp => "stdDevp",
            PivotSubtotal::Var => "var",
            PivotSubtotal::Varp => "varp",
        }
    }
}

#[derive(Debug, Clone)]
pub struct PivotDataField {
    pub name: String,
    pub title: String,
    pub subtotal: PivotSubtotal,
    pub num_fmt_id: u32,
}

#[derive(Debug, Clone)]
pub struct PivotTableOptions {
    pub name: String,
    pub source_range: String, // e.g. "DataSheet!A1:E13"
    pub target_sheet: String,
    pub target_coord: String, // e.g. "B3"
    pub rows: Vec<String>,
    pub columns: Vec<String>,
    pub data_fields: Vec<PivotDataField>,
    pub filters: Vec<String>,
}

impl PivotTableOptions {
    pub fn new(name: &str, source_range: &str, target_sheet: &str, target_coord: &str) -> Self {
        Self {
            name: name.to_string(),
            source_range: source_range.to_string(),
            target_sheet: target_sheet.to_string(),
            target_coord: target_coord.to_string(),
            rows: Vec::new(),
            columns: Vec::new(),
            data_fields: Vec::new(),
            filters: Vec::new(),
        }
    }

    pub fn add_row_field(&mut self, name: &str) -> &mut Self {
        self.rows.push(name.to_string());
        self
    }

    pub fn add_column_field(&mut self, name: &str) -> &mut Self {
        self.columns.push(name.to_string());
        self
    }

    pub fn add_filter_field(&mut self, name: &str) -> &mut Self {
        self.filters.push(name.to_string());
        self
    }

    pub fn add_data_field(
        &mut self,
        name: &str,
        title: &str,
        subtotal: PivotSubtotal,
        num_fmt_id: u32,
    ) -> &mut Self {
        self.data_fields.push(PivotDataField {
            name: name.to_string(),
            title: title.to_string(),
            subtotal,
            num_fmt_id,
        });
        self
    }

    /// Helper to convert a coordinate like "B3" to "B3:D10" bounds for the PivotTable element
    pub fn get_table_ref(&self) -> String {
        // As a shortcut for the ref attribute, we can just use B3:B3 if we let Excel auto-expand it.
        // Or we could parse and add something arbitrarily large. B3:D10 works.
        format!("{}:{}", self.target_coord, self.target_coord)
    }

    pub fn generate_pivot_cache_definition(&self, _cache_id: u32, source_sheet: &str, source_ref: &str, headers: &[String]) -> Vec<u8> {
        let mut xml = String::new();
        xml.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
        xml.push('\n');
        xml.push_str(r#"<pivotCacheDefinition xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" r:id="rId1" refreshOnLoad="1" createdVersion="3" refreshedVersion="3" minRefreshableVersion="3" recordCount="0">"#);
        xml.push_str(&format!(r#"<cacheSource type="worksheet"><worksheetSource ref="{}" sheet="{}"/></cacheSource>"#, source_ref, source_sheet));
        
        xml.push_str(&format!(r#"<cacheFields count="{}">"#, headers.len()));
        for header in headers {
            xml.push_str(&format!(r#"<cacheField name="{}" numFmtId="0"><sharedItems count="0"/></cacheField>"#, header));
        }
        xml.push_str(r#"</cacheFields></pivotCacheDefinition>"#);
        xml.into_bytes()
    }

    pub fn generate_pivot_table(&self, _pt_id: u32, cache_id: u32, headers: &[String]) -> Vec<u8> {
        let mut xml = String::new();
        xml.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
        xml.push('\n');
        xml.push_str(&format!(r#"<pivotTableDefinition xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" name="{}" cacheId="{}" applyNumberFormats="0" applyBorderFormats="0" applyFontFormats="0" applyPatternFormats="0" applyAlignmentFormats="0" applyWidthHeightFormats="1" dataCaption="Values" showMissing="0" updatedVersion="3" minRefreshableVersion="3" useAutoFormatting="1">"#, self.name, cache_id));
        xml.push_str(&format!(r#"<location ref="{}" firstHeaderRow="1" firstDataRow="1" firstDataCol="1"/>"#, self.get_table_ref()));
        
        // Pivot Fields
        xml.push_str(&format!(r#"<pivotFields count="{}">"#, headers.len()));
        for header in headers {
            let mut show_all = true;
            let mut axis = "";
            if self.rows.contains(header) {
                axis = r#" axis="axisRow""#;
                show_all = false;
            } else if self.columns.contains(header) {
                axis = r#" axis="axisCol""#;
                show_all = false;
            } else if self.filters.contains(header) {
                axis = r#" axis="axisPage""#;
                show_all = false;
            }
            
            if show_all {
                            if self.data_fields.iter().any(|d| d.name == *header) {
                xml.push_str(r#"<pivotField dataField="1" showAll="0"/>"#);
            } else {
                xml.push_str(r#"<pivotField showAll="0"/>"#);
            }
            } else {
                xml.push_str(&format!(r#"<pivotField{} compact="0" outline="0" showAll="0"><items count="1"><item t="default"/></items></pivotField>"#, axis));
            }
        }
        xml.push_str(r#"</pivotFields>"#);
        
        // Row Fields
        if !self.rows.is_empty() {
            xml.push_str(&format!(r#"<rowFields count="{}">"#, self.rows.len()));
            for row in &self.rows {
                if let Some(idx) = headers.iter().position(|h| h == row) {
                    xml.push_str(&format!(r#"<field x="{}"/>"#, idx));
                }
            }
            xml.push_str(r#"</rowFields>"#);
            
            xml.push_str(r#"<rowItems count="2"><i><x/></i><i t="grand"><x/></i></rowItems>"#);
        }

        // Col Fields
        if !self.columns.is_empty() {
            xml.push_str(&format!(r#"<colFields count="{}">"#, self.columns.len()));
            for col in &self.columns {
                if let Some(idx) = headers.iter().position(|h| h == col) {
                    xml.push_str(&format!(r#"<field x="{}"/>"#, idx));
                }
            }
            xml.push_str(r#"</colFields>"#);
            xml.push_str(r#"<colItems count="2"><i><x/></i><i t="grand"><x/></i></colItems>"#);
        }
        
        // Page Fields (Filters)
        if !self.filters.is_empty() {
            xml.push_str(&format!(r#"<pageFields count="{}">"#, self.filters.len()));
            for filter in &self.filters {
                if let Some(idx) = headers.iter().position(|h| h == filter) {
                    xml.push_str(&format!(r#"<pageField fld="{}" hier="-1"/>"#, idx));
                }
            }
            xml.push_str(r#"</pageFields>"#);
        }
        
        // Data Fields
        if !self.data_fields.is_empty() {
            xml.push_str(&format!(r#"<dataFields count="{}">"#, self.data_fields.len()));
            for data in &self.data_fields {
                if let Some(idx) = headers.iter().position(|h| h == &data.name) {
                    xml.push_str(&format!(r#"<dataField name="{}" fld="{}" baseField="0" baseItem="0"/>"#, data.title, idx));
                }
            }
            xml.push_str(r#"</dataFields>"#);
        }
        
        xml.push_str(r#"<pivotTableStyleInfo name="PivotStyleLight16" showRowHeaders="1" showColHeaders="1" showRowStripes="0" showColStripes="0" showLastColumn="1"/>"#);
        xml.push_str(r#"</pivotTableDefinition>"#);
        xml.into_bytes()
    }
}

impl PivotTableOptions {
    pub fn split_source_range(&self) -> (String, String, String) {
        let parts: Vec<&str> = self.source_range.split('!').collect();
        if parts.len() == 2 {
            let range: Vec<&str> = parts[1].split(':').collect();
            if range.len() == 2 {
                return (parts[0].to_string(), range[0].to_string(), range[1].to_string());
            }
        }
        ("".to_string(), "".to_string(), "".to_string())
    }
}
