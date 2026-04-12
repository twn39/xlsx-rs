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
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated).compression_level(Some(1));
        self.zip.start_file(path, options)?;

        self.zip
            .write_all(b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n")?;
        self.zip.write_all(
            b"<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\n",
        )?;
        Ok(SheetStreamWriter {
            parent: self,
            row_idx: 1,
            sheet_id,
            data_started: false,
            col_widths: std::collections::BTreeMap::new(),
            freeze_panes: None,
            merge_cells: Vec::new(),
            hyperlinks: std::collections::BTreeMap::new(),
            print_options: None,
            page_margins: None,
            page_setup: None,
            header_footer: None,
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
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated).compression_level(Some(1));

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
            pivot_caches: None,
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
    sheet_id: u32,
    data_started: bool,
    pub col_widths: std::collections::BTreeMap<u32, f64>,
    pub freeze_panes: Option<(u32, u32, String)>,
    pub merge_cells: Vec<String>,
    pub hyperlinks: std::collections::BTreeMap<String, String>,
    pub print_options: Option<crate::xml::worksheet::PrintOptionsXml>,
    pub page_margins: Option<crate::xml::worksheet::PageMarginsXml>,
    pub page_setup: Option<crate::xml::worksheet::PageSetupXml>,
    pub header_footer: Option<crate::xml::worksheet::HeaderFooterXml>,
}

impl<'a, W: Write + Seek> SheetStreamWriter<'a, W> {
    fn write_pre_data_tags(&mut self) -> Result<()> {
        if let Some((row, col, ref top_left)) = self.freeze_panes {
            write!(
                self.parent.zip,
                "<sheetViews><sheetView workbookViewId=\"0\"><pane ySplit=\"{}\" xSplit=\"{}\" topLeftCell=\"{}\" activePane=\"{}\" state=\"frozenSplit\"/></sheetView></sheetViews>",
                row,
                col,
                top_left,
                if row > 0 && col > 0 {
                    "bottomRight"
                } else if row > 0 {
                    "bottomLeft"
                } else {
                    "topRight"
                }
            )?;
        }
        if !self.col_widths.is_empty() {
            write!(self.parent.zip, "<cols>")?;
            for (col, width) in &self.col_widths {
                write!(
                    self.parent.zip,
                    "<col min=\"{}\" max=\"{}\" width=\"{}\" customWidth=\"1\"/>",
                    col, col, width
                )?;
            }
            write!(self.parent.zip, "</cols>")?;
        }
        Ok(())
    }

    pub fn set_page_margins(
        &mut self,
        left: f64,
        right: f64,
        top: f64,
        bottom: f64,
        header: f64,
        footer: f64,
    ) -> &mut Self {
        self.page_margins = Some(crate::xml::worksheet::PageMarginsXml {
            left,
            right,
            top,
            bottom,
            header,
            footer,
        });
        self
    }

    pub fn set_page_setup(
        &mut self,
        orientation: &str,
        paper_size: Option<u32>,
        scale: Option<u32>,
    ) -> &mut Self {
        let mut setup = self.page_setup.clone().unwrap_or_default();
        setup.orientation = Some(orientation.to_string());
        if paper_size.is_some() {
            setup.paper_size = paper_size;
        }
        if scale.is_some() {
            setup.scale = scale;
        }
        self.page_setup = Some(setup);
        self
    }

    pub fn set_print_options(
        &mut self,
        grid_lines: bool,
        headings: bool,
        horizontal_centered: bool,
        vertical_centered: bool,
    ) -> &mut Self {
        self.print_options = Some(crate::xml::worksheet::PrintOptionsXml {
            grid_lines: if grid_lines { Some(1) } else { Some(0) },
            headings: if headings { Some(1) } else { Some(0) },
            horizontal_centered: if horizontal_centered {
                Some(1)
            } else {
                Some(0)
            },
            vertical_centered: if vertical_centered { Some(1) } else { Some(0) },
        });
        self
    }

    pub fn set_header_footer(&mut self, odd_header: &str, odd_footer: &str) -> &mut Self {
        let mut hf = self.header_footer.clone().unwrap_or_default();
        hf.odd_header = Some(odd_header.to_string());
        hf.odd_footer = Some(odd_footer.to_string());
        self.header_footer = Some(hf);
        self
    }
    pub fn set_col_width(&mut self, col: u32, width: f64) -> &mut Self {
        self.col_widths.insert(col, width);
        self
    }

    pub fn freeze_panes(&mut self, row_split: u32, col_split: u32) -> &mut Self {
        let top_left = crate::utils::coordinate::index_to_coordinate(col_split + 1, row_split + 1);
        self.freeze_panes = Some((row_split, col_split, top_left));
        self
    }

    pub fn add_merge_cell(&mut self, merge_range: &str) -> &mut Self {
        self.merge_cells.push(merge_range.to_string());
        self
    }

    pub fn add_hyperlink<C: crate::utils::coordinate::Coordinate>(
        &mut self,
        coord: C,
        url: &str,
    ) -> &mut Self {
        if let Ok((col, row)) = coord.into_tuple() {
            let coord_str = crate::utils::coordinate::index_to_coordinate(col, row);
            self.hyperlinks.insert(coord_str, url.to_string());
        }
        self
    }

    pub fn write_row(&mut self, row_idx: u32, cells: &[Cell]) -> Result<()> {
        if !self.data_started {
            self.write_pre_data_tags()?;
            self.parent.zip.write_all(b"<sheetData>\n")?;
            self.data_started = true;
        }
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

    pub fn finish(mut self) -> Result<()> {
        if !self.data_started {
            self.write_pre_data_tags()?;
            self.parent.zip.write_all(b"<sheetData>\n")?;
            self.data_started = true;
        }

        self.parent.zip.write_all(b"</sheetData>\n")?;

        if !self.merge_cells.is_empty() {
            write!(
                self.parent.zip,
                "<mergeCells count=\"{}\">",
                self.merge_cells.len()
            )?;
            for m in &self.merge_cells {
                write!(self.parent.zip, "<mergeCell ref=\"{}\"/>", m)?;
            }
            write!(self.parent.zip, "</mergeCells>")?;
        }

        let mut rel_manager = crate::api::relationship::RelationshipManager::new();

        if !self.hyperlinks.is_empty() {
            write!(self.parent.zip, "<hyperlinks>")?;
            for (coord, url) in &self.hyperlinks {
                let r_id = rel_manager.add(
                    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink",
                    url,
                    Some("External"),
                );
                write!(
                    self.parent.zip,
                    "<hyperlink ref=\"{}\" r:id=\"{}\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"/>",
                    coord, r_id
                )?;
            }
            write!(self.parent.zip, "</hyperlinks>")?;
        }

        if let Some(po) = &self.print_options {
            let mut po_buf = String::new();
            quick_xml::se::to_writer(&mut po_buf, po)?;
            po_buf = po_buf.replace("PrintOptionsXml", "printOptions");
            self.parent.zip.write_all(po_buf.as_bytes())?;
        }
        if let Some(pm) = &self.page_margins {
            let mut pm_buf = String::new();
            quick_xml::se::to_writer(&mut pm_buf, pm)?;
            pm_buf = pm_buf.replace("PageMarginsXml", "pageMargins");
            self.parent.zip.write_all(pm_buf.as_bytes())?;
        }
        if let Some(ps) = &self.page_setup {
            let mut ps_buf = String::new();
            quick_xml::se::to_writer(&mut ps_buf, ps)?;
            ps_buf = ps_buf.replace("PageSetupXml", "pageSetup");
            self.parent.zip.write_all(ps_buf.as_bytes())?;
        }
        if let Some(hf) = &self.header_footer {
            let mut hf_buf = String::new();
            quick_xml::se::to_writer(&mut hf_buf, hf)?;
            hf_buf = hf_buf.replace("HeaderFooterXml", "headerFooter");
            self.parent.zip.write_all(hf_buf.as_bytes())?;
        }
        self.parent.zip.write_all(b"</worksheet>")?;

        if !rel_manager.is_empty() {
            let rels_path = format!("xl/worksheets/_rels/sheet{}.xml.rels", self.sheet_id);
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated)
                .compression_level(Some(1));
            self.parent.zip.start_file(rels_path, options)?;
            self.parent
                .zip
                .write_all(rel_manager.to_xml_string().as_bytes())?;
        }

        Ok(())
    }
}
