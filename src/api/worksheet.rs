use crate::api::cell::Cell;
use crate::error::Result;
use crate::xml::worksheet::{
    CfRuleXml, ColXml, ColsXml, ConditionalFormattingXml, DataValidationXml, DataValidationsXml,
    DrawingXml, HyperlinkXml, HyperlinksXml, MergeCellXml, MergeCellsXml, PaneXml, RowXml,
    SheetDataXml, SheetFormatPrXml, SheetViewXml, SheetViewsXml, TablePartXml, TablePartsXml,
    WorksheetXml,
};

use crate::api::chart::Chart;
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct ChartPlacement {
    pub col: u32,
    pub row: u32,
    pub width_emu: u32,
    pub height_emu: u32,
    pub chart: Chart,
}

#[derive(Debug, Clone)]
pub struct ImagePlacement {
    pub col: u32,
    pub row: u32,
    pub media_index: u32,
    pub width_emu: u32,
    pub height_emu: u32,
}

#[derive(Debug, Clone)]
pub struct Table {
    pub name: String,
    pub display_name: String,
    pub ref_range: String,
    pub columns: Vec<String>,
    pub style_name: String,
}

pub struct Worksheet {
    /// BTreeMap stores cells by (row, col)
    pub cells: BTreeMap<(u32, u32), Cell>,
    pub col_widths: BTreeMap<u32, f64>,
    pub row_heights: BTreeMap<u32, f64>,
    pub merge_cells: Vec<String>,
    /// (split_row, split_col, top_left_cell)
    pub freeze_panes: Option<(u32, u32, String)>,
    /// Maps Cell coord (e.g. "A1") to URL
    pub hyperlinks: BTreeMap<String, String>,
    /// Stores the list of images placed on this worksheet
    pub images: Vec<ImagePlacement>,
    /// Tables applied to this worksheet
    pub tables: Vec<Table>,
    pub charts: Vec<ChartPlacement>,
    pub data_validations: Vec<DataValidationXml>,
    pub conditional_formatting: Vec<ConditionalFormattingXml>,
    pub print_options: Option<crate::xml::worksheet::PrintOptionsXml>,
    pub page_margins: Option<crate::xml::worksheet::PageMarginsXml>,
    pub page_setup: Option<crate::xml::worksheet::PageSetupXml>,
    pub header_footer: Option<crate::xml::worksheet::HeaderFooterXml>,
}

impl Default for Worksheet {
    fn default() -> Self {
        Self::new()
    }
}

impl Worksheet {
    pub fn new() -> Self {
        Self {
            cells: BTreeMap::new(),
            col_widths: BTreeMap::new(),
            row_heights: BTreeMap::new(),
            merge_cells: Vec::new(),
            freeze_panes: None,
            hyperlinks: BTreeMap::new(),
            images: Vec::new(),
            charts: Vec::new(),
            tables: Vec::new(),
            data_validations: Vec::new(),
            conditional_formatting: Vec::new(),
            print_options: None,
            page_margins: None,
            page_setup: None,
            header_footer: None,
        }
    }

    pub fn from_xml_bytes(data: &[u8]) -> Result<Self> {
        let xml: WorksheetXml = quick_xml::de::from_reader(data)?;
        let mut cells = BTreeMap::new();
        let mut col_widths = BTreeMap::new();
        let mut row_heights = BTreeMap::new();
        let mut merge_cells = Vec::new();
        let mut freeze_panes = None;
        let hyperlinks = BTreeMap::new();
        let images = Vec::new();
        let tables = Vec::new();

        let data_validations = xml
            .data_validations
            .map(|d| d.data_validation)
            .unwrap_or_default();
        let conditional_formatting = xml.conditional_formatting;

        if let Some(views) = xml.sheet_views
            && let Some(view) = views.sheet_views.first()
                && let Some(pane) = &view.pane
                    && (pane.state.as_deref() == Some("frozen")
                        || pane.state.as_deref() == Some("frozenSplit"))
                    {
                        freeze_panes = Some((
                            pane.y_split.unwrap_or(0),
                            pane.x_split.unwrap_or(0),
                            pane.top_left_cell.clone().unwrap_or_default(),
                        ));
                    }

        if let Some(cols) = xml.cols {
            for col in cols.cols {
                for c in col.min..=col.max {
                    col_widths.insert(c, col.width);
                }
            }
        }

        if let Some(merges) = xml.merge_cells {
            for m in merges.merge_cell {
                merge_cells.push(m.ref_str);
            }
        }

        for row in xml.sheet_data.rows {
            let r_index = row.r;
            if let Some(ht) = row.ht {
                row_heights.insert(r_index, ht);
            }
            for cell_xml in row.cells {
                // Determine col index from cell_xml.r (e.g. "A1")
                if let Ok((col_idx, row_idx)) =
                    crate::utils::coordinate::coordinate_to_index(&cell_xml.r)
                {
                    cells.insert((row_idx, col_idx), Cell::from_xml(&cell_xml));
                }
            }
        }

        Ok(Self {
            cells,
            col_widths,
            row_heights,
            merge_cells,
            freeze_panes,
            hyperlinks,
            images,
            charts: Vec::new(),
            tables,
            data_validations,
            conditional_formatting,
            print_options: xml.print_options,
            page_margins: xml.page_margins,
            page_setup: xml.page_setup,
            header_footer: xml.header_footer,
        })
    }

    pub fn to_xml_bytes(&self, pivot_tables: Option<crate::xml::worksheet::PivotTablesXml>) -> Result<Vec<u8>> {
        let mut rows = Vec::new();
        let mut current_row_idx = None;
        let mut current_cells = Vec::new();

        // `self.cells` is a BTreeMap ordered by `(row, col)`, which means iterating it
        // perfectly produces sequential rows and cells.
        for (&(row_idx, col_idx), cell) in &self.cells {
            if Some(row_idx) != current_row_idx {
                if let Some(r) = current_row_idx {
                    let ht = self.row_heights.get(&r).copied();
                    let custom_height = if ht.is_some() { Some(1) } else { None };
                    rows.push(RowXml {
                        r,
                        ht,
                        custom_height,
                        cells: current_cells,
                    });
                }
                current_row_idx = Some(row_idx);
                current_cells = Vec::new();
            }
            current_cells.push(cell.to_xml(row_idx, col_idx));
        }

        // Push the last row
        if let Some(r) = current_row_idx {
            let ht = self.row_heights.get(&r).copied();
            let custom_height = if ht.is_some() { Some(1) } else { None };
            rows.push(RowXml {
                r,
                ht,
                custom_height,
                cells: current_cells,
            });
        }

        let sheet_views = if let Some((r, c, ref top_left)) = self.freeze_panes {
            Some(SheetViewsXml {
                sheet_views: vec![SheetViewXml {
                    tab_selected: Some(1),
                    workbook_view_id: 0,
                    pane: Some(PaneXml {
                        y_split: if r > 0 { Some(r) } else { None },
                        x_split: if c > 0 { Some(c) } else { None },
                        top_left_cell: if !top_left.is_empty() {
                            Some(top_left.clone())
                        } else {
                            None
                        },
                        active_pane: Some("bottomRight".to_string()),
                        state: Some("frozen".to_string()),
                    }),
                }],
            })
        } else {
            None
        };

        let cols = if !self.col_widths.is_empty() {
            let mut col_xmls = Vec::new();
            for (&col_idx, &width) in &self.col_widths {
                col_xmls.push(ColXml {
                    min: col_idx,
                    max: col_idx,
                    width,
                    custom_width: Some(1),
                });
            }
            Some(ColsXml { cols: col_xmls })
        } else {
            None
        };

        let merge_cells = if !self.merge_cells.is_empty() {
            Some(MergeCellsXml {
                count: Some(self.merge_cells.len()),
                merge_cell: self
                    .merge_cells
                    .iter()
                    .map(|ref_str| MergeCellXml {
                        ref_str: ref_str.clone(),
                    })
                    .collect(),
            })
        } else {
            None
        };

        let hyperlinks = if !self.hyperlinks.is_empty() {
            let mut items = Vec::new();
            for (idx, (coord, _url)) in self.hyperlinks.iter().enumerate() {
                items.push(HyperlinkXml {
                    ref_str: coord.clone(),
                    r_id: format!("rId{}", idx + 1), // This will be mapped correctly in the workbook save logic
                });
            }
            Some(HyperlinksXml { hyperlinks: items })
        } else {
            None
        };

        let drawing = if !self.images.is_empty() || !self.charts.is_empty() {
            // We just link to the first drawing file. The ID will be updated in workbook save.
            Some(DrawingXml {
                r_id: "rId_drawing".to_string(),
            })
        } else {
            None
        };

        let table_parts = if !self.tables.is_empty() {
            let mut parts = Vec::new();
            for (idx, _) in self.tables.iter().enumerate() {
                // IDs will be replaced in workbook
                parts.push(TablePartXml {
                    r_id: format!("rId_table_{}", idx + 1),
                });
            }
            Some(TablePartsXml {
                count: parts.len(),
                table_parts: parts,
            })
        } else {
            None
        };

        let data_validations = if !self.data_validations.is_empty() {
            Some(DataValidationsXml {
                count: Some(self.data_validations.len()),
                data_validation: self.data_validations.clone(),
            })
        } else {
            None
        };

        let xml = WorksheetXml {
            xmlns: "http://schemas.openxmlformats.org/spreadsheetml/2006/main".to_string(),
            xmlns_r: "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
                .to_string(),
            sheet_views,
            sheet_format_pr: Some(SheetFormatPrXml {
                default_row_height: 15.0,
            }),
            cols,
            sheet_data: SheetDataXml { rows },
            merge_cells,
            conditional_formatting: self.conditional_formatting.clone(),
            print_options: self.print_options.clone(),
            page_margins: self.page_margins.clone(),
            page_setup: self.page_setup.clone(),
            header_footer: self.header_footer.clone(),
            data_validations,
            hyperlinks,
            drawing,
            legacy_drawing: None,
            pivot_tables,
            table_parts,
        };

        let mut buf = String::new();
        buf.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
        buf.push('\n');
        quick_xml::se::to_writer(&mut buf, &xml)?;
        Ok(buf.into_bytes())
    }

    pub fn get_cell(&self, row: u32, col: u32) -> Option<&Cell> {
        self.cells.get(&(row, col))
    }

    pub fn set_cell(&mut self, row: u32, col: u32, cell: Cell) {
        self.cells.insert((row, col), cell);
    }

    pub fn write_string(
        &mut self,
        row: u32,
        col: u32,
        val: &str,
        shared_strings: &mut crate::api::shared_strings::SharedStrings,
    ) {
        let idx = shared_strings.add_string(val.to_string());
        self.set_cell(
            row,
            col,
            Cell::new(crate::api::cell::CellValue::SharedString(idx)),
        );
    }

    pub fn write_number(&mut self, row: u32, col: u32, val: f64) {
        self.set_cell(
            row,
            col,
            Cell::new(crate::api::cell::CellValue::Number(val)),
        );
    }
}

/// A fluent API writer that safely borrows parts of Workbook so you don't have to pass SharedStrings manually
pub struct SheetEditor<'a> {
    sheet: &'a mut Worksheet,
    shared_strings: &'a mut crate::api::shared_strings::SharedStrings,
}

impl<'a> SheetEditor<'a> {
    pub fn new(
        sheet: &'a mut Worksheet,
        shared_strings: &'a mut crate::api::shared_strings::SharedStrings,
    ) -> Self {
        Self {
            sheet,
            shared_strings,
        }
    }

    pub fn write_string(&mut self, coord: &str, val: &str) -> Result<&mut Cell> {
        let (col, row) = crate::utils::coordinate::coordinate_to_index(coord)?;
        let idx = self.shared_strings.add_string(val.to_string());
        let cell = Cell::new(crate::api::cell::CellValue::SharedString(idx));
        self.sheet.set_cell(row, col, cell);
        Ok(self.sheet.cells.get_mut(&(row, col)).unwrap())
    }

    pub fn write_rich_string(
        &mut self,
        coord: &str,
        rich_text: crate::api::rich_text::RichText,
    ) -> Result<&mut Cell> {
        let (col, row) = crate::utils::coordinate::coordinate_to_index(coord)?;
        let idx = self.shared_strings.add_rich_text(rich_text.runs);
        let cell = Cell::new(crate::api::cell::CellValue::SharedString(idx));
        self.sheet.set_cell(row, col, cell);
        Ok(self.sheet.cells.get_mut(&(row, col)).unwrap())
    }

    pub fn write_number(&mut self, coord: &str, val: f64) -> Result<&mut Cell> {
        let (col, row) = crate::utils::coordinate::coordinate_to_index(coord)?;
        let cell = Cell::new(crate::api::cell::CellValue::Number(val));
        self.sheet.set_cell(row, col, cell);
        Ok(self.sheet.cells.get_mut(&(row, col)).unwrap())
    }

    pub fn write_bool(&mut self, coord: &str, val: bool) -> Result<&mut Cell> {
        let (col, row) = crate::utils::coordinate::coordinate_to_index(coord)?;
        let cell = Cell::new(crate::api::cell::CellValue::Boolean(val));
        self.sheet.set_cell(row, col, cell);
        Ok(self.sheet.cells.get_mut(&(row, col)).unwrap())
    }

    pub fn write_formula(&mut self, coord: &str, formula: &str) -> Result<&mut Cell> {
        let (col, row) = crate::utils::coordinate::coordinate_to_index(coord)?;
        let mut cell = Cell::new(crate::api::cell::CellValue::Empty);
        cell.formula = Some(formula.to_string());
        self.sheet.set_cell(row, col, cell);
        Ok(self.sheet.cells.get_mut(&(row, col)).unwrap())
    }

    /// Sets the width of a single column (1-based index, e.g. 'A' is 1)
    pub fn set_col_width(&mut self, col: u32, width: f64) -> &mut Self {
        self.sheet.col_widths.insert(col, width);
        self
    }

    /// Sets the height of a single row (1-based index)
    pub fn set_row_height(&mut self, row: u32, height: f64) -> &mut Self {
        self.sheet.row_heights.insert(row, height);
        self
    }

    /// Merges cells based on a reference range like "A1:D1"
    pub fn merge_cells(&mut self, range: &str) -> &mut Self {
        self.sheet.merge_cells.push(range.to_string());
        self
    }

    /// Configures the page margins for printing
    /// Configures the page margins for printing
    pub fn set_page_margins(
        &mut self,
        left: f64,
        right: f64,
        top: f64,
        bottom: f64,
        header: f64,
        footer: f64,
    ) -> &mut Self {
        self.sheet.page_margins = Some(crate::xml::worksheet::PageMarginsXml {
            left,
            right,
            top,
            bottom,
            header,
            footer,
        });
        self
    }

    /// Configures the page setup (orientation, paper size, scale)
    pub fn set_page_setup(
        &mut self,
        orientation: &str,
        paper_size: Option<u32>,
        scale: Option<u32>,
    ) -> &mut Self {
        let mut setup = self.sheet.page_setup.clone().unwrap_or_default();
        setup.orientation = Some(orientation.to_string());
        if paper_size.is_some() {
            setup.paper_size = paper_size;
        }
        if scale.is_some() {
            setup.scale = scale;
        }
        self.sheet.page_setup = Some(setup);
        self
    }

    /// Configures print options like grid lines and headings
    pub fn set_print_options(
        &mut self,
        grid_lines: bool,
        headings: bool,
        horizontal_centered: bool,
        vertical_centered: bool,
    ) -> &mut Self {
        self.sheet.print_options = Some(crate::xml::worksheet::PrintOptionsXml {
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

    /// Configures the header and footer text
    pub fn set_header_footer(&mut self, odd_header: &str, odd_footer: &str) -> &mut Self {
        let mut hf = self.sheet.header_footer.clone().unwrap_or_default();
        hf.odd_header = Some(odd_header.to_string());
        hf.odd_footer = Some(odd_footer.to_string());
        self.sheet.header_footer = Some(hf);
        self
    }

    pub fn freeze_panes(&mut self, row_split: u32, col_split: u32) -> &mut Self {
        let top_left = crate::utils::coordinate::index_to_coordinate(col_split + 1, row_split + 1);
        self.sheet.freeze_panes = Some((row_split, col_split, top_left));
        self
    }

    /// Adds a hyperlink to the cell
    pub fn add_hyperlink(&mut self, coord: &str, url: &str) -> &mut Self {
        self.sheet
            .hyperlinks
            .insert(coord.to_string(), url.to_string());
        self
    }

    /// Inserts an image into the worksheet at the specified coordinate.
    /// You must first add the image to the `Workbook` using `add_media` to get its `media_index`.
    pub fn insert_image(
        &mut self,
        coord: &str,
        media_index: u32,
        width_px: u32,
        height_px: u32,
    ) -> Result<&mut Self> {
        let (col, row) = crate::utils::coordinate::coordinate_to_index(coord)?;
        // Roughly convert pixels to EMU (English Metric Units).
        // 1 pixel ≈ 9525 EMU (assuming 96 DPI)
        let width_emu = width_px * 9525;
        let height_emu = height_px * 9525;

        self.sheet.images.push(ImagePlacement {
            col,
            row,
            media_index,
            width_emu,
            height_emu,
        });

        Ok(self)
    }

    /// Adds a table to the worksheet over the specified range.
    pub fn add_table(
        &mut self,
        ref_range: &str,
        name: &str,
        display_name: &str,
        columns: Vec<&str>,
    ) -> &mut Self {
        self.sheet.tables.push(Table {
            name: name.to_string(),
            display_name: display_name.to_string(),
            ref_range: ref_range.to_string(),
            columns: columns.into_iter().map(|s| s.to_string()).collect(),
            style_name: "TableStyleMedium9".to_string(), // Default style
        });
        self
    }

    /// Adds a data validation rule (e.g., a dropdown list) to the specified range.
    pub fn add_data_validation(&mut self, ref_range: &str, items: Vec<&str>) -> &mut Self {
        let formula = format!("\"{}\"", items.join(","));
        self.sheet.data_validations.push(DataValidationXml {
            type_str: Some("list".to_string()),
            allow_blank: Some(1),
            show_input_message: Some(1),
            show_error_message: Some(1),
            sqref: ref_range.to_string(),
            formula1: Some(formula),
            formula2: None,
        });
        self
    }

    /// Adds a conditional formatting rule to the specified range.
    pub fn add_conditional_formatting(
        &mut self,
        ref_range: &str,
        dxf_id: u32,
        operator: &str,
        value: &str,
    ) -> &mut Self {
        let priority = self
            .sheet
            .conditional_formatting
            .iter()
            .map(|cf| cf.cf_rules.len())
            .sum::<usize>() as u32
            + 1;

        self.sheet
            .conditional_formatting
            .push(ConditionalFormattingXml {
                sqref: ref_range.to_string(),
                cf_rules: vec![CfRuleXml {
                    type_str: "cellIs".to_string(),
                    dxf_id: Some(dxf_id),
                    priority,
                    operator: Some(operator.to_string()),
                    stop_if_true: Some(1),
                    text: None,
                    formula: vec![value.to_string()],
                }],
            });
        self
    }
}

impl<'a> SheetEditor<'a> {
    /// Inserts a chart into the worksheet at the specified coordinate.
    pub fn insert_chart(&mut self, coord: &str, chart: Chart) -> Result<&mut Self> {
        let (col, row) = crate::utils::coordinate::coordinate_to_index(coord)?;
        // Default chart size ~ 15cm x 10cm = 5400000 x 3600000 EMUs
        let width_emu = 5400000;
        let height_emu = 3600000;

        self.sheet.charts.push(ChartPlacement {
            col,
            row,
            width_emu,
            height_emu,
            chart,
        });

        Ok(self)
    }
}
