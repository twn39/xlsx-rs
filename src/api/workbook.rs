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
    pub media: Vec<(String, Vec<u8>)>, // (name, bytes), e.g. ("image1.png", [..])
    pub pivot_tables: Vec<crate::api::pivot_table::PivotTableOptions>,
}

impl Default for Workbook {
    fn default() -> Self {
        Self::new()
    }
}

impl Workbook {
    pub fn add_pivot_table(&mut self, options: crate::api::pivot_table::PivotTableOptions) {
        self.pivot_tables.push(options);
    }

    pub fn new() -> Self {
        let mut worksheets = HashMap::new();
        worksheets.insert("Sheet1".to_string(), Worksheet::new());

        Self {
            archive: ZipArchiveManager::new(),
            worksheets,
            shared_strings: SharedStrings::new(),
            styles: StyleManager::new(),
            media: Vec::new(),
            pivot_tables: Vec::new(),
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
        let parsed_worksheets: Result<Vec<(String, Worksheet)>> = sheet_metadata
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

        // 4. Load media files
        let mut media = Vec::new();
        for (path, bytes) in &archive.files {
            if path.starts_with("xl/media/") {
                let name = path.trim_start_matches("xl/media/").to_string();
                media.push((name, bytes.clone()));
            }
        }

        Ok(Self {
            archive,
            worksheets,
            shared_strings,
            styles,
            media,
            pivot_tables: Vec::new(),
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

    /// Returns a fluent builder to create a new differential format (dxf) for Conditional Formatting
    pub fn create_dxf(&mut self) -> crate::api::styles::DxfStyleBuilder<'_> {
        crate::api::styles::DxfStyleBuilder::new(&mut self.styles)
    }

    /// Registers a media file (like png, jpg) globally in the workbook and returns its index
    pub fn add_media(&mut self, filename: &str, bytes: Vec<u8>) -> u32 {
        let index = self.media.len() as u32;
        self.media.push((filename.to_string(), bytes));
        index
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

        let mut defaults_xml = String::new();
        defaults_xml.push_str(r#"<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>"#);
        defaults_xml.push_str(r#"<Default Extension="xml" ContentType="application/xml"/>"#);

        let mut pivot_caches_xml = String::new();
        let mut sheet_pivot_tables: std::collections::HashMap<String, Vec<(u32, u32)>> = std::collections::HashMap::new(); // sheet_name -> [(pt_id, pc_id)]
        let mut pt_overrides = String::new();

        let mut pt_data_list = Vec::new();
        for (idx, pt_opt) in self.pivot_tables.iter().enumerate() {
            let pt_id = (idx + 1) as u32;
            let pc_id = pt_id; // 1:1 mapping for simplicity

            let (source_sheet, start_coord, _) = pt_opt.split_source_range();
            let mut headers = Vec::new();
            
            if let Ok((start_col, start_row)) = crate::utils::coordinate::coordinate_to_index(&start_coord) {
                let mut col_idx = start_col;
                while let Some(mut header) = self.get_cell_value(&source_sheet, &crate::utils::coordinate::index_to_coordinate(col_idx, start_row)) {
                    if header.is_empty() {
                        header = format!("Column{}", col_idx);
                    }
                    headers.push(header);
                    col_idx += 1;
                }
            }
            
            let (source_sheet, start_coord, end_coord) = pt_opt.split_source_range();
            let pc_xml = pt_opt.generate_pivot_cache_definition(pc_id, &source_sheet, &format!("{}:{}", start_coord, end_coord), &headers);
            let pt_xml = pt_opt.generate_pivot_table(pt_id, pc_id, &headers);
            
            pt_data_list.push((pt_id, pc_id, pc_xml, pt_xml));

            sheet_pivot_tables.entry(pt_opt.target_sheet.clone()).or_default().push((pt_id, pc_id));

            pivot_caches_xml.push_str(&format!(
                r#"<pivotCache cacheId="{}" r:id="rId_pc_{}"/>"#,
                pc_id, pc_id
            ));

            workbook_rels.push_str(&format!(
                r#"<Relationship Id="rId_pc_{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/pivotCacheDefinition" Target="pivotCache/pivotCacheDefinition{}.xml"/>"#,
                pc_id, pc_id
            ));

            pt_overrides.push_str(&format!(
                r#"<Override PartName="/xl/pivotTables/pivotTable{}.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.pivotTable+xml"/>"#,
                pt_id
            ));
            pt_overrides.push_str(&format!(
                r#"<Override PartName="/xl/pivotCache/pivotCacheDefinition{}.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.pivotCacheDefinition+xml"/>"#,
                pc_id
            ));
            pt_overrides.push_str(&format!(
                r#"<Override PartName="/xl/pivotCache/pivotCacheRecords{}.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.pivotCacheRecords+xml"/>"#,
                pc_id
            ));
        }


        let mut overrides_xml = String::new();
        overrides_xml.push_str(r#"<Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>"#);
        overrides_xml.push_str(r#"<Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/>"#);

        if !self.shared_strings.strings.is_empty() {
            overrides_xml.push_str(r#"<Override PartName="/xl/sharedStrings.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml"/>"#);
        }

        // Parallelize Worksheet serialization (CPU heavy task)
        // Convert to a flat collection for par_iter mapping
        let sheets_ref: Vec<(&String, &Worksheet)> = self.worksheets.iter().collect();
        let sheet_results: Vec<(
            String,
            u32,
            String,
            Vec<u8>,
            Option<String>,
            Option<(String, String, String, Vec<(Vec<u8>, String, usize)>)>,
            Option<Vec<(String, String)>>, // tables: Vec<(table_xml, table_rel_id)>
        )> = sheets_ref
            .into_par_iter()
            .enumerate()
            .map(|(idx, (name, worksheet))| {
                let sheet_id = (idx + 1) as u32;
                let path = format!("xl/worksheets/sheet{}.xml", sheet_id);
                                let pt_xml_struct = if let Some(pts) = sheet_pivot_tables.get(name) {
                    let mut pt_refs = Vec::new();
                    for (pt_id, pc_id) in pts {
                        pt_refs.push(crate::xml::worksheet::PivotTableRefXml {
                            cache_id: *pc_id,
                            name: format!("PivotTable{}", pt_id),
                            r_id: format!("rId_pt_{}", pt_id),
                        });
                    }
                    println!("Constructed pt_xml_struct for {}: {:?}", name, pt_refs);
                    Some(crate::xml::worksheet::PivotTablesXml {
                        pivot_tables: pt_refs,
                    })
                } else {
                    None
                };

                let mut data = String::from_utf8(worksheet.to_xml_bytes(pt_xml_struct).unwrap_or_default())
                    .unwrap_or_default();

                let mut sheet_rels = String::new();
                sheet_rels.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
                sheet_rels.push('\n');
                sheet_rels.push_str(
                    r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#,
                );

                let mut rel_id = 1;
                let mut has_rels = false;

                if let Some(pts) = sheet_pivot_tables.get(name) {
                    for (pt_id, _) in pts {
                        sheet_rels.push_str(&format!(
                            r#"<Relationship Id="rId_pt_{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/pivotTable" Target="../pivotTables/pivotTable{}.xml"/>"#,
                            pt_id, pt_id
                        ));
                        has_rels = true;
                    }
                }

                for (_coord, url) in worksheet.hyperlinks.iter() {
                    sheet_rels.push_str(&format!(
                        r#"<Relationship Id="rId{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink" Target="{}" TargetMode="External"/>"#,
                        rel_id, url
                    ));
                    rel_id += 1;
                    has_rels = true;
                }

                // Handle tables
                let mut tables_data = None;
                if !worksheet.tables.is_empty() {
                    let mut tables_list = Vec::new();
                    for (t_idx, table) in worksheet.tables.iter().enumerate() {
                        let t_id = (sheet_id * 100) + t_idx as u32 + 1; // Unique ID trick
                        let r_id = format!("rId{}", rel_id);
                        rel_id += 1;

                        sheet_rels.push_str(&format!(
                            r#"<Relationship Id="{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/table" Target="../tables/table{}.xml"/>"#,
                            r_id, t_id
                        ));
                        has_rels = true;

                        let mut columns = Vec::new();
                        for (c_idx, c_name) in table.columns.iter().enumerate() {
                            columns.push(crate::xml::tables::TableColumnXml {
                                id: c_idx as u32 + 1,
                                name: c_name.clone(),
                            });
                        }

                        let table_xml = crate::xml::tables::TableXml {
                            xmlns: "http://schemas.openxmlformats.org/spreadsheetml/2006/main".to_string(),
                            id: t_id,
                            name: table.name.clone(),
                            display_name: table.display_name.clone(),
                            ref_range: table.ref_range.clone(),
                            totals_row_shown: None,
                            header_row_count: Some(1),
                            auto_filter: crate::xml::tables::AutoFilterXml { ref_range: table.ref_range.clone() },
                            table_columns: crate::xml::tables::TableColumnsXml { count: columns.len(), table_column: columns },
                            table_style_info: crate::xml::tables::TableStyleInfoXml {
                                name: table.style_name.clone(),
                                show_first_column: 0,
                                show_last_column: 0,
                                show_row_stripes: 1,
                                show_column_stripes: 0,
                            },
                        };

                        let mut t_buf = String::new();
                        t_buf.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
                        t_buf.push('\n');
                        quick_xml::se::to_writer(&mut t_buf, &table_xml).unwrap();

                        // replace tablePart inside worksheet XML with the assigned auto r_id
                        data = data.replace(&format!(r#"<tablePart id="rId_table_{}""#, t_idx + 1), &format!(r#"<tablePart r:id="{}""#, r_id));
                        data = data.replace(&format!(r#"<tablePart r:id="rId_table_{}""#, t_idx + 1), &format!(r#"<tablePart r:id="{}""#, r_id));

                        tables_list.push((t_buf, format!("table{}.xml", t_id)));
                    }
                    tables_data = Some(tables_list);
                } else {
                    data = data.replace(r#"<tableParts count="0"/>"#, "");
                }

                // quick-xml strips out namespace prefixes on attributes if not defined on the struct exactly.
                // Replace them for drawing and tablePart.
                data = data.replace("<tablePart id=", "<tablePart r:id=");
                data = data.replace("<drawing id=", "<drawing r:id=");

                // Hyperlink could be `<hyperlink ref="A6" id="rId1"/>` or `<hyperlink id="rId1" ref="A6"/>`
                data = data.replace(r#" id="rId"#, r#" r:id="rId"#);

                // Handle drawings mapping
                let drawing_data = if !worksheet.images.is_empty() || !worksheet.charts.is_empty() {
                    let assigned_r_id = rel_id;
                    rel_id += 1;
                    sheet_rels.push_str(&format!(
                        r#"<Relationship Id="rId{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/drawing" Target="../drawings/drawing{}.xml"/>"#,
                        assigned_r_id, sheet_id
                    ));
                    has_rels = true;

                    // Generate drawing1.xml internally
                    let mut drawing_xml = crate::xml::drawings::WsDrXml::default();
                    let mut drawing_rels = String::new();
                    drawing_rels.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
                    drawing_rels.push('\n');
                    drawing_rels.push_str(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#);

                    let mut chart_data_list = Vec::new();
                    let mut c_idx = 1;

                    for (img_idx, img) in worksheet.images.iter().enumerate() {
                        let inner_r_id = img_idx + 1;
                        let media_name = format!("image{}.png", img.media_index + 1); // Default extensions

                        // We map drawing relations to media
                        drawing_rels.push_str(&format!(
                            r#"<Relationship Id="rId{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="../media/{}"/>"#,
                            inner_r_id, media_name
                        ));

                        // Add simple TwoCellAnchor
                        let anchor = crate::xml::drawings::TwoCellAnchorXml {
                            from: crate::xml::drawings::MarkerXml {
                                col: img.col - 1,
                                col_off: 0,
                                row: img.row - 1,
                                row_off: 0,
                            },
                            // Endpoint with sizes
                            to: crate::xml::drawings::MarkerXml {
                                col: img.col - 1,
                                col_off: img.width_emu,
                                row: img.row - 1,
                                row_off: img.height_emu,
                            },
                            pic: crate::xml::drawings::PicXml {
                                nv_pic_pr: crate::xml::drawings::NvPicPrXml {
                                    c_nv_pr: crate::xml::drawings::CNvPrXml {
                                        id: inner_r_id as u32 + 1,
                                        name: format!("Picture {}", inner_r_id),
                                        descr: None,
                                        ext_lst: Some(crate::xml::drawings::ExtLstXml {
                                            ext: crate::xml::drawings::ExtXml {
                                                uri: "{FF2B5EF4-FFF2-40B4-BE49-F238E27FC236}".to_string(),
                                                creation_id: crate::xml::drawings::CreationIdXml {
                                                    xmlns_a16: "http://schemas.microsoft.com/office/drawing/2014/main".to_string(),
                                                    id: "{00000000-0008-0000-0000-000002000000}".to_string(),
                                                },
                                            },
                                        }),
                                    },
                                    c_nv_pic_pr: crate::xml::drawings::CNvPicPrXml {
                                        pic_locks: Some(crate::xml::drawings::PicLocksXml { no_change_aspect: 1 }),
                                    },
                                },
                                blip_fill: crate::xml::drawings::BlipFillXml {
                                    blip: crate::xml::drawings::BlipXml {
                                        xmlns_r: "http://schemas.openxmlformats.org/officeDocument/2006/relationships".to_string(),
                                        embed: format!("rId{}", inner_r_id),
                                    },
                                    stretch: crate::xml::drawings::StretchXml {
                                        fill_rect: crate::xml::drawings::FillRectXml {},
                                    },
                                },
                                sp_pr: crate::xml::drawings::SpPrXml {
                                    prst_geom: crate::xml::drawings::PrstGeomXml {
                                        prst: "rect".to_string(),
                                        av_lst: crate::xml::drawings::EmptyXml {},
                                    },
                                },
                            },
                            client_data: crate::xml::drawings::EmptyXml {},
                        };
                        drawing_xml.two_cell_anchors.push(anchor);
                    }

                    for chart_placement in worksheet.charts.iter() {
                        let inner_r_id = worksheet.images.len() + c_idx;
                        let chart_name = format!("chart{}.xml", (sheet_id - 1) * 10 + c_idx as u32);

                        drawing_rels.push_str(&format!(
                            r#"<Relationship Id="rId{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/chart" Target="../charts/{}"/>"#,
                            inner_r_id, chart_name
                        ));

                        // Add TwoCellAnchor for Char
                        let anchor = crate::xml::drawings::TwoCellAnchorXml {
                            from: crate::xml::drawings::MarkerXml {
                                col: chart_placement.col - 1,
                                col_off: 0,
                                row: chart_placement.row - 1,
                                row_off: 0,
                            },
                            to: crate::xml::drawings::MarkerXml {
                                col: chart_placement.col - 1 + 8, // Arbitrary width ~8 cols
                                col_off: chart_placement.width_emu,
                                row: chart_placement.row - 1 + 15, // Arbitrary height ~15 rows
                                row_off: chart_placement.height_emu,
                            },
                            pic: crate::xml::drawings::PicXml::default(), // Not used for chart, but struct requires it currently
                            client_data: crate::xml::drawings::EmptyXml::default(),
                        };
                        drawing_xml.two_cell_anchors.push(anchor);

                        chart_data_list.push((chart_placement.chart.to_xml_bytes(), chart_name, inner_r_id));
                        c_idx += 1;
                    }

                    drawing_rels.push_str("</Relationships>");

                    let mut d_buf = String::new();
                    d_buf.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
                    d_buf.push('\n');

                    let mut inner_buf = String::new();
                    quick_xml::se::to_writer(&mut inner_buf, &drawing_xml).unwrap();
                    // Inject missing namespaces
                    for (_, _, inner_r_id) in chart_data_list.iter() {
                        let pic_tag = r#"<xdr:pic><xdr:nvPicPr><xdr:cNvPr id="0" name=""/><xdr:cNvPicPr/></xdr:nvPicPr><xdr:blipFill><a:blip xmlns:r="" r:embed=""/><a:stretch><a:fillRect/></a:stretch></xdr:blipFill><xdr:spPr><a:prstGeom prst=""><a:avLst/></a:prstGeom></xdr:spPr></xdr:pic>"#;
                        let graphic_frame = format!(
                            r#"<xdr:graphicFrame><xdr:nvGraphicFramePr><xdr:cNvPr id="{}" name="Chart {}"/><xdr:cNvGraphicFramePr/></xdr:nvGraphicFramePr><xdr:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/></xdr:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" r:id="rId{}"/></a:graphicData></a:graphic></xdr:graphicFrame>"#,
                            inner_r_id, inner_r_id, inner_r_id
                        );
                        inner_buf = inner_buf.replacen(pic_tag, &graphic_frame, 1);
                    }

                    inner_buf = inner_buf.replace("<xdr:wsDr>", r#"<xdr:wsDr xmlns:xdr="http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">"#);
                    d_buf.push_str(&inner_buf);

                    Some((d_buf, drawing_rels, format!("rId{}", assigned_r_id), chart_data_list))
                    } else {
                    None
                    };

                    if let Some((_, _, ref d_r_id, _)) = drawing_data {
                    data = data.replace(r#"r:id="rId_drawing""#, &format!(r#"r:id="{}""#, d_r_id));
                    } else {
                    data = data.replace(r#"<drawing r:id="rId_drawing"/>"#, "");
                    data = data.replace(r#"<drawing id="rId_drawing"/>"#, "");
                    }

                    sheet_rels.push_str("</Relationships>");

                let rels_xml = if has_rels { Some(sheet_rels) } else { None };

                (
                    name.clone(),
                    sheet_id,
                    path,
                    data.into_bytes(),
                    rels_xml,
                    drawing_data,
                    tables_data,
                )
            })
            .collect();

        let mut sheet_id_counter = 1;
        for (name, sheet_id, path, data, rels_xml, drawing_data, tables_data) in sheet_results {
            self.archive.write_file(&path, data);
            if let Some(rels) = rels_xml {
                self.archive.write_file(
                    &format!("xl/worksheets/_rels/sheet{}.xml.rels", sheet_id),
                    rels.into_bytes(),
                );
            }

            if let Some((draw_xml, draw_rels, _, charts)) = drawing_data {
                self.archive.write_file(
                    &format!("xl/drawings/drawing{}.xml", sheet_id),
                    draw_xml.into_bytes(),
                );
                self.archive.write_file(
                    &format!("xl/drawings/_rels/drawing{}.xml.rels", sheet_id),
                    draw_rels.into_bytes(),
                );

                overrides_xml.push_str(&format!(
                    r#"<Override PartName="/xl/drawings/drawing{}.xml" ContentType="application/vnd.openxmlformats-officedocument.drawing+xml"/>"#,
                    sheet_id
                ));

                for (chart_xml, chart_name, _) in charts {
                    self.archive
                        .write_file(&format!("xl/charts/{}", chart_name), chart_xml);
                    overrides_xml.push_str(&format!(
                        r#"<Override PartName="/xl/charts/{}" ContentType="application/vnd.openxmlformats-officedocument.drawingml.chart+xml"/>"#,
                        chart_name
                    ));
                }
            }

            if let Some(tables) = tables_data {
                for (table_xml, table_filename) in tables {
                    self.archive.write_file(
                        &format!("xl/tables/{}", table_filename),
                        table_xml.into_bytes(),
                    );
                    overrides_xml.push_str(&format!(
                        r#"<Override PartName="/xl/tables/{}" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.table+xml"/>"#,
                        table_filename
                    ));
                }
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

            overrides_xml.push_str(&format!(
                r#"<Override PartName="/{}" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>"#,
                path
            ));

            sheet_id_counter = sheet_id + 1;
        }

        // Write media files to zip
        for (name, bytes) in self.media.iter() {
            let path = format!("xl/media/{}", name);
            self.archive.write_file(&path, bytes.clone());

            // Simple mapping for Content_Types (e.g., png/jpeg)
            if name.ends_with(".png") && !defaults_xml.contains("Extension=\"png\"") {
                defaults_xml.push_str(r#"<Default Extension="png" ContentType="image/png"/>"#);
            } else if (name.ends_with(".jpg") || name.ends_with(".jpeg"))
                && !defaults_xml.contains("Extension=\"jpeg\"")
            {
                defaults_xml.push_str(r#"<Default Extension="jpeg" ContentType="image/jpeg"/>"#);
            }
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

        let mut content_types = String::new();
        content_types.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
        content_types.push('\n');
        content_types.push_str(
            r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">"#,
        );
        content_types.push_str(&defaults_xml);
        content_types.push_str(&pt_overrides);
        content_types.push_str(&overrides_xml);
        content_types.push_str("</Types>");

        self.archive
            .write_file("xl/_rels/workbook.xml.rels", workbook_rels.into_bytes());
        self.archive
            .write_file("[Content_Types].xml", content_types.into_bytes());

        // Save PivotTables
        let mut pivot_caches = Vec::new();
        for (pt_id, pc_id, pc_xml, pt_xml) in pt_data_list {
            self.archive.write_file(&format!("xl/pivotCache/pivotCacheDefinition{}.xml", pc_id), pc_xml);
            self.archive.write_file(&format!("xl/pivotCache/pivotCacheRecords{}.xml", pc_id), br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<pivotCacheRecords xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" count="0"/>"#.to_vec());
            self.archive.write_file(&format!("xl/pivotTables/pivotTable{}.xml", pt_id), pt_xml);
            
            let mut pc_rels = String::new();
            pc_rels.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
"#);
            pc_rels.push_str(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#);
            pc_rels.push_str(&format!(r#"<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/pivotCacheRecords" Target="pivotCacheRecords{}.xml"/>"#, pc_id));
            pc_rels.push_str("</Relationships>");
            self.archive.write_file(&format!("xl/pivotCache/_rels/pivotCacheDefinition{}.xml.rels", pc_id), pc_rels.into_bytes());
            
            let mut pt_rels = String::new();
            pt_rels.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
"#);
            pt_rels.push_str(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#);
            pt_rels.push_str(&format!(r#"<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/pivotCacheDefinition" Target="../pivotCache/pivotCacheDefinition{}.xml"/>"#, pc_id));
            pt_rels.push_str("</Relationships>");
            
            self.archive.write_file(&format!("xl/pivotTables/_rels/pivotTable{}.xml.rels", pt_id), pt_rels.into_bytes());

            pivot_caches.push(crate::xml::workbook::PivotCacheXml {
                cache_id: pc_id,
                r_id: format!("rId_pc_{}", pc_id),
            });
        }

        // write workbook.xml
        let wb_xml = WorkbookXml {
            xmlns: "http://schemas.openxmlformats.org/spreadsheetml/2006/main".to_string(),
            xmlns_r: "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
                .to_string(),
            sheets: crate::xml::workbook::SheetsXml { sheets: sheets_xml },
            pivot_caches: if pivot_caches.is_empty() { None } else { Some(crate::xml::workbook::PivotCachesXml { pivot_caches }) },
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
