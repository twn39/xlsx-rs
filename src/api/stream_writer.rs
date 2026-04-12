use crate::api::cell::{Cell, CellValue};
use crate::api::shared_strings::SharedStrings;
use crate::api::styles::{StyleBuilder, StyleManager};
use crate::error::Result;
use std::io::{Seek, Write};
use zip::{ZipWriter, write::SimpleFileOptions};

pub struct WorkbookStreamWriter<W: Write + Seek> {
    zip: ZipWriter<W>,
    pub shared_strings: SharedStrings,
    pub styles: StyleManager,
    sheets: Vec<(String, u32)>, // name, sheet_id
    sheet_id_counter: u32,
}

impl<W: Write + Seek> WorkbookStreamWriter<W> {
    pub fn new(writer: W) -> Self {
        Self {
            zip: ZipWriter::new(writer),
            shared_strings: SharedStrings::new(),
            styles: StyleManager::new(),
            sheets: Vec::new(),
            sheet_id_counter: 1,
        }
    }

    pub fn create_style(&mut self) -> StyleBuilder<'_> {
        StyleBuilder::new(&mut self.styles)
    }

    pub fn add_sheet(&mut self, name: &str) -> Result<SheetStreamWriter<'_, W>> {
        let sheet_id = self.sheet_id_counter;
        self.sheet_id_counter += 1;
        self.sheets.push((name.to_string(), sheet_id));

        let path = format!("xl/worksheets/sheet{}.xml", sheet_id);
        let options =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        self.zip.start_file(path, options)?;

        self.zip
            .write_all(b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n")?;
        self.zip.write_all(
            b"<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\n",
        )?;
        self.zip.write_all(b"<sheetData>\n")?;

        Ok(SheetStreamWriter {
            parent: self,
            row_idx: 1,
        })
    }

    pub fn finish(mut self) -> Result<()> {
        let mut sheets_xml = Vec::new();
        let mut workbook_rels = String::new();
        workbook_rels.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
        workbook_rels.push('\n');
        workbook_rels.push_str(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#);

        let mut content_types = String::new();
        content_types.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
        content_types.push('\n');
        content_types.push_str(
            r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">"#,
        );
        content_types.push_str(r#"<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>"#);
        content_types.push_str(r#"<Default Extension="xml" ContentType="application/xml"/>"#);
        content_types.push_str(r#"<Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>"#);
        content_types.push_str(r#"<Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/>"#);

        if !self.shared_strings.strings.is_empty() {
            content_types.push_str(r#"<Override PartName="/xl/sharedStrings.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml"/>"#);
        }

        let mut last_sheet_id = 0;
        for (name, sheet_id) in &self.sheets {
            let path = format!("xl/worksheets/sheet{}.xml", sheet_id);
            sheets_xml.push(crate::xml::workbook::SheetXml {
                name: name.clone(),
                sheet_id: *sheet_id,
                r_id: format!("rId{}", sheet_id),
            });
            workbook_rels.push_str(&format!(
                r#"<Relationship Id="rId{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet{}.xml"/>"#,
                sheet_id, sheet_id
            ));
            content_types.push_str(&format!(
                r#"<Override PartName="/{}" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>"#,
                path
            ));
            last_sheet_id = *sheet_id;
        }

        let mut next_rid = last_sheet_id + 1;
        let options =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

        // Add shared strings
        if !self.shared_strings.strings.is_empty() {
            workbook_rels.push_str(&format!(
                r#"<Relationship Id="rId{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings" Target="sharedStrings.xml"/>"#,
                next_rid
            ));

            self.zip.start_file("xl/sharedStrings.xml", options)?;
            let ss_data = self.shared_strings.to_xml_bytes()?;
            self.zip.write_all(&ss_data)?;
            next_rid += 1;
        }

        // Add styles
        workbook_rels.push_str(&format!(
            r#"<Relationship Id="rId{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>"#,
            next_rid
        ));

        self.zip.start_file("xl/styles.xml", options)?;
        let styles_data = self.styles.to_xml_bytes()?;
        self.zip.write_all(&styles_data)?;

        workbook_rels.push_str("</Relationships>");
        content_types.push_str("</Types>");

        self.zip.start_file("xl/_rels/workbook.xml.rels", options)?;
        self.zip.write_all(workbook_rels.as_bytes())?;

        self.zip.start_file("[Content_Types].xml", options)?;
        self.zip.write_all(content_types.as_bytes())?;

        let wb_xml = crate::xml::workbook::WorkbookXml {
            xmlns: "http://schemas.openxmlformats.org/spreadsheetml/2006/main".to_string(),
            xmlns_r: "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
                .to_string(),
            sheets: crate::xml::workbook::SheetsXml { sheets: sheets_xml },
        };
        let mut wb_buf = String::new();
        wb_buf.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
        wb_buf.push('\n');
        quick_xml::se::to_writer(&mut wb_buf, &wb_xml)?;
        self.zip.start_file("xl/workbook.xml", options)?;
        self.zip.write_all(wb_buf.as_bytes())?;

        let root_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
    <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>"#;
        self.zip.start_file("_rels/.rels", options)?;
        self.zip.write_all(root_rels.as_bytes())?;

        self.zip.finish()?;
        Ok(())
    }
}

pub struct SheetStreamWriter<'a, W: Write + Seek> {
    parent: &'a mut WorkbookStreamWriter<W>,
    row_idx: u32,
}

impl<'a, W: Write + Seek> SheetStreamWriter<'a, W> {
    pub fn write_row(&mut self, row_idx: u32, cells: &[Cell]) -> Result<()> {
        write!(self.parent.zip, "<row r=\"{}\">", row_idx)?;
        for (col_idx, cell) in cells.iter().enumerate() {
            let col = col_idx as u32 + 1;
            let cell_xml = cell.to_xml(row_idx, col);
            write!(self.parent.zip, "<c r=\"{}\"", cell_xml.r)?;
            if let Some(t) = &cell_xml.t {
                write!(self.parent.zip, " t=\"{}\"", t)?;
            }
            if let Some(s) = cell_xml.s {
                write!(self.parent.zip, " s=\"{}\"", s)?;
            }
            write!(self.parent.zip, ">")?;

            if let Some(f) = &cell_xml.f {
                write!(self.parent.zip, "<f>{}</f>", f)?;
            }
            if let Some(v) = &cell_xml.v {
                write!(self.parent.zip, "<v>{}</v>", v)?;
            }

            write!(self.parent.zip, "</c>")?;
        }
        write!(self.parent.zip, "</row>")?;
        self.row_idx = row_idx + 1;
        Ok(())
    }

    pub fn write_string_cell(&mut self, val: &str, style_id: Option<u32>) -> Cell {
        let idx = self.parent.shared_strings.add_string(val.to_string());
        let mut cell = Cell::new(CellValue::SharedString(idx));
        if let Some(s) = style_id {
            cell = cell.with_style(s);
        }
        cell
    }

    pub fn write_rich_string_cell(
        &mut self,
        rich_text: crate::api::rich_text::RichText,
        style_id: Option<u32>,
    ) -> Cell {
        let idx = self.parent.shared_strings.add_rich_text(rich_text.runs);
        let mut cell = Cell::new(CellValue::SharedString(idx));
        if let Some(s) = style_id {
            cell = cell.with_style(s);
        }
        cell
    }

    pub fn write_number_cell(&mut self, val: f64, style_id: Option<u32>) -> Cell {
        let mut cell = Cell::new(CellValue::Number(val));
        if let Some(s) = style_id {
            cell = cell.with_style(s);
        }
        cell
    }

    pub fn write_bool_cell(&mut self, val: bool, style_id: Option<u32>) -> Cell {
        let mut cell = Cell::new(CellValue::Boolean(val));
        if let Some(s) = style_id {
            cell = cell.with_style(s);
        }
        cell
    }

    pub fn write_formula_cell(&mut self, formula: &str, style_id: Option<u32>) -> Cell {
        let mut cell = Cell::new(CellValue::Empty);
        cell.formula = Some(formula.to_string());
        if let Some(s) = style_id {
            cell = cell.with_style(s);
        }
        cell
    }

    pub fn finish(self) -> Result<()> {
        self.parent.zip.write_all(b"</sheetData>\n</worksheet>")?;
        Ok(())
    }
}
