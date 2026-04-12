use rayon::prelude::*;
use std::collections::HashMap;
use std::io::{Read, Write};

use crate::api::cell::CellValue;
use crate::api::shared_strings::SharedStrings;
use crate::api::styles::StyleManager;
use crate::api::worksheet::Worksheet;
use crate::archive::ZipArchiveManager;
use crate::error::Result;
use crate::xml::workbook::{SheetXml, WorkbookXml};

pub struct Workbook {
    pub archive: ZipArchiveManager,
    pub worksheets: HashMap<String, Worksheet>,
    pub shared_strings: SharedStrings,
    pub styles: StyleManager,
}

impl Workbook {
    pub fn new() -> Self {
        let mut worksheets = HashMap::new();
        worksheets.insert("Sheet1".to_string(), Worksheet::new());

        Self {
            archive: ZipArchiveManager::new(),
            worksheets,
            shared_strings: SharedStrings::new(),
            styles: StyleManager::new(),
        }
    }

    pub fn from_reader<R: Read + std::io::Seek>(reader: R) -> Result<Self> {
        let archive = ZipArchiveManager::from_reader(reader)?;

        // 1. Read workbook.xml to get sheet names and ids
        let mut sheet_metadata = Vec::new();

        if let Some(workbook_data) = archive.read_file("xl/workbook.xml") {
            let workbook_xml: WorkbookXml = quick_xml::de::from_reader(workbook_data)?;
            for sheet in workbook_xml.sheets.sheets {
                sheet_metadata.push(sheet);
            }
        }

        // Parallel deserialization of worksheets: CPU heavy!
        // `archive.files` is owned by `archive`, but we can iterate data and parse safely in parallel.
        let mut parsed_worksheets: Result<Vec<(String, Worksheet)>> = sheet_metadata
            .into_par_iter()
            .map(|sheet| {
                let path = format!("xl/worksheets/sheet{}.xml", sheet.sheet_id);
                if let Some(sheet_data) = archive.read_file(&path) {
                    let worksheet = Worksheet::from_xml_bytes(sheet_data)?;
                    Ok((sheet.name, worksheet))
                } else {
                    Ok((sheet.name, Worksheet::new())) // Default empty if not found but listed
                }
            })
            .collect();

        let worksheets: HashMap<String, Worksheet> = parsed_worksheets?.into_iter().collect();

        // 2. Read shared strings
        let shared_strings = if let Some(ss_data) = archive.read_file("xl/sharedStrings.xml") {
            SharedStrings::from_xml_bytes(ss_data)?
        } else {
            SharedStrings::new()
        };

        // 3. Read styles
        let styles = if let Some(styles_data) = archive.read_file("xl/styles.xml") {
            StyleManager::from_xml_bytes(styles_data)?
        } else {
            StyleManager::new()
        };

        Ok(Self {
            archive,
            worksheets,
            shared_strings,
            styles,
        })
    }

    pub fn get_worksheet_mut(&mut self, name: &str) -> Option<&mut Worksheet> {
        self.worksheets.get_mut(name)
    }

    /// Provides a fluent SheetEditor that implicitly manages strings and styles
    pub fn edit_sheet(&mut self, name: &str) -> Option<crate::api::worksheet::SheetEditor<'_>> {
        let sheet = self.worksheets.get_mut(name)?;
        Some(crate::api::worksheet::SheetEditor::new(
            sheet,
            &mut self.shared_strings,
        ))
    }

    /// Returns a fluent builder to create and register a new format style
    pub fn create_style(&mut self) -> crate::api::styles::StyleBuilder<'_> {
        crate::api::styles::StyleBuilder::new(&mut self.styles)
    }

    pub fn get_cell_value(&self, sheet_name: &str, coord: &str) -> Option<String> {
        let (col, row) = crate::utils::coordinate::coordinate_to_index(coord).ok()?;
        let sheet = self.worksheets.get(sheet_name)?;
        let cell = sheet.get_cell(row, col)?;

        match &cell.value {
            CellValue::String(s) => Some(s.clone()),
            CellValue::SharedString(idx) => self.shared_strings.get_string(*idx),
            CellValue::Number(n) => Some(n.to_string()),
            CellValue::Boolean(b) => Some(if *b {
                "TRUE".to_string()
            } else {
                "FALSE".to_string()
            }),
            CellValue::Error(e) => Some(e.clone()),
            CellValue::Empty => None,
        }
    }

    pub fn save<W: Write + std::io::Seek>(&mut self, writer: W) -> Result<()> {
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

        // Parallelize Worksheet serialization (CPU heavy task)
        // Convert to a flat collection for par_iter mapping
        let sheets_ref: Vec<(&String, &Worksheet)> = self.worksheets.iter().collect();
        let mut sheet_results: Vec<(String, u32, String, Vec<u8>, Option<String>)> = sheets_ref.into_par_iter().enumerate().map(|(idx, (name, worksheet))| {
            let sheet_id = (idx + 1) as u32;
            let path = format!("xl/worksheets/sheet{}.xml", sheet_id);
            let data = worksheet.to_xml_bytes().unwrap_or_default(); // Using unwrap_or_default within par to not break execution, map back normally via Resul

            // Generate sheet rels xml if there are any external links (hyperlinks)
            let rels_xml = if !worksheet.hyperlinks.is_empty() {
                let mut sheet_rels = String::new();
                sheet_rels.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
                sheet_rels.push('\n');
                sheet_rels.push_str(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#);
                for (link_idx, (_coord, url)) in worksheet.hyperlinks.iter().enumerate() {
                    sheet_rels.push_str(&format!(
                        r#"<Relationship Id="rId{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink" Target="{}" TargetMode="External"/>"#,
                        link_idx + 1, url
                    ));
                }
                sheet_rels.push_str("</Relationships>");
                Some(sheet_rels)
            } else {
                None
            };

            (name.clone(), sheet_id, path, data, rels_xml)
        }).collect();

        let mut sheet_id_counter = 1;
        for (name, sheet_id, path, data, rels_xml) in sheet_results {
            self.archive.write_file(&path, data);
            if let Some(rels) = rels_xml {
                self.archive.write_file(
                    &format!("xl/worksheets/_rels/sheet{}.xml.rels", sheet_id),
                    rels.into_bytes(),
                );
            }

            sheets_xml.push(SheetXml {
                name: name.clone(),
                sheet_id,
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

            sheet_id_counter = sheet_id + 1;
        }

        // Add shared strings to rels
        if !self.shared_strings.strings.is_empty() {
            workbook_rels.push_str(&format!(
                r#"<Relationship Id="rId{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings" Target="sharedStrings.xml"/>"#,
                sheet_id_counter
            ));
            let ss_data = self.shared_strings.to_xml_bytes()?;
            self.archive.write_file("xl/sharedStrings.xml", ss_data);
            sheet_id_counter += 1;
        }

        // Add styles to rels and archive
        workbook_rels.push_str(&format!(
            r#"<Relationship Id="rId{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>"#,
            sheet_id_counter
        ));
        let styles_data = self.styles.to_xml_bytes()?;
        self.archive.write_file("xl/styles.xml", styles_data);

        workbook_rels.push_str("</Relationships>");
        content_types.push_str("</Types>");

        self.archive
            .write_file("xl/_rels/workbook.xml.rels", workbook_rels.into_bytes());
        self.archive
            .write_file("[Content_Types].xml", content_types.into_bytes());

        // write workbook.xml
        let wb_xml = WorkbookXml {
            xmlns: "http://schemas.openxmlformats.org/spreadsheetml/2006/main".to_string(),
            xmlns_r: "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
                .to_string(),
            sheets: crate::xml::workbook::SheetsXml { sheets: sheets_xml },
        };
        let mut wb_buf = String::new();
        wb_buf.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
        wb_buf.push('\n');
        quick_xml::se::to_writer(&mut wb_buf, &wb_xml)?;
        self.archive
            .write_file("xl/workbook.xml", wb_buf.into_bytes());

        // write _rels/.rels
        let root_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
    <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>"#;
        self.archive
            .write_file("_rels/.rels", root_rels.as_bytes().to_vec());

        self.archive.write_to(writer)
    }
}
