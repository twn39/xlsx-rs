use crate::api::cell::Cell;
use crate::api::shared_strings::SharedStrings;
use crate::error::Result;
use crate::utils::coordinate::coordinate_to_index;
use quick_xml::events::Event;
use std::collections::BTreeMap;
use std::io::{BufReader, Read, Seek};
use zip::ZipArchive;

pub struct WorkbookStreamReader<R: Read + Seek> {
    zip: ZipArchive<R>,
    pub shared_strings: SharedStrings,
    sheet_paths: std::collections::HashMap<String, String>,
}

impl<R: Read + Seek> WorkbookStreamReader<R> {
    pub fn new(reader: R) -> Result<Self> {
        let mut zip = ZipArchive::new(reader)?;

        let mut sheet_paths = std::collections::HashMap::new();

        // Find workbook.xml and map sheets
        for i in 0..zip.len() {
            let file = zip.by_index(i)?;
            if file.name() == "xl/workbook.xml" {
                let buf_reader = BufReader::new(file);
                let workbook_xml: crate::xml::workbook::WorkbookXml =
                    quick_xml::de::from_reader(buf_reader)?;
                for sheet in workbook_xml.sheets.sheets {
                    sheet_paths.insert(
                        sheet.name,
                        format!("xl/worksheets/sheet{}.xml", sheet.sheet_id),
                    );
                }
                break;
            }
        }

        // Read shared strings into memory
        let shared_strings = if let Ok(file) = zip.by_name("xl/sharedStrings.xml") {
            SharedStrings::from_xml_bytes(&std::io::read_to_string(file)?.into_bytes())?
        } else {
            SharedStrings::new()
        };

        Ok(Self {
            zip,
            shared_strings,
            sheet_paths,
        })
    }

    pub fn read_sheet<'a>(&'a mut self, name: &str) -> Result<SheetRowIter<'a, R>> {
        let path = self
            .sheet_paths
            .get(name)
            .ok_or_else(|| crate::error::XlsxError::NotFound(name.to_string()))?
            .clone();
        let file = self.zip.by_name(&path)?;
        let buf_reader = std::io::BufReader::new(file);
        let reader = quick_xml::Reader::from_reader(buf_reader);
        Ok(SheetRowIter {
            reader,
            shared_strings: &self.shared_strings,
            buf: Vec::new(),
        })
    }
}

#[derive(Debug)]
pub struct StreamRow {
    pub row: u32,
    pub cells: BTreeMap<u32, Cell>,
}

pub struct SheetRowIter<'a, R: Read + Seek> {
    reader: quick_xml::Reader<std::io::BufReader<zip::read::ZipFile<'a, R>>>,
    shared_strings: &'a SharedStrings,
    buf: Vec<u8>,
}

impl<'a, R: Read + Seek> SheetRowIter<'a, R> {
    pub fn get_shared_string(&self, index: usize) -> Option<String> {
        self.shared_strings.get_string(index)
    }
}

impl<'a, R: Read + Seek> Iterator for SheetRowIter<'a, R> {
    type Item = Result<StreamRow>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut current_row: Option<StreamRow> = None;
        let mut in_c = false;
        let mut current_cell: Option<crate::xml::worksheet::CellXml> = None;
        let mut cell_col = 0;

        loop {
            self.buf.clear();
            match self.reader.read_event_into(&mut self.buf) {
                Ok(Event::Start(ref e)) => {
                    let name = e.name();
                    if name.as_ref() == b"row" {
                        let mut r_idx = 0;
                        for attr in e.attributes() {
                            if let Ok(a) = attr {
                                if a.key.as_ref() == b"r" {
                                    let r_str = String::from_utf8_lossy(&a.value);
                                    r_idx = r_str.parse().unwrap_or(0);
                                }
                            }
                        }
                        current_row = Some(StreamRow {
                            row: r_idx,
                            cells: BTreeMap::new(),
                        });
                    } else if name.as_ref() == b"c" {
                        in_c = true;
                        let mut r_coord = String::new();
                        let mut t_type = None;
                        let mut s_id = None;
                        for attr in e.attributes() {
                            if let Ok(a) = attr {
                                match a.key.as_ref() {
                                    b"r" => {
                                        r_coord = String::from_utf8_lossy(&a.value).into_owned()
                                    }
                                    b"t" => {
                                        t_type =
                                            Some(String::from_utf8_lossy(&a.value).into_owned())
                                    }
                                    b"s" => s_id = String::from_utf8_lossy(&a.value).parse().ok(),
                                    _ => {}
                                }
                            }
                        }
                        if let Ok((col, _)) = coordinate_to_index(&r_coord) {
                            cell_col = col;
                        }
                        current_cell = Some(crate::xml::worksheet::CellXml {
                            r: r_coord,
                            t: t_type,
                            s: s_id,
                            f: None,
                            v: None,
                        });
                    } else if name.as_ref() == b"f" && in_c {
                        if let Ok(Event::Text(f_e)) = self.reader.read_event_into(&mut self.buf) {
                            if let Some(c) = &mut current_cell {
                                c.f = Some(String::from_utf8_lossy(f_e.as_ref()).into_owned());
                            }
                        }
                    }
                }
                Ok(Event::Empty(ref e)) => {
                    let name = e.name();
                    if name.as_ref() == b"row" {
                        let mut r_idx = 0;
                        for attr in e.attributes() {
                            if let Ok(a) = attr {
                                if a.key.as_ref() == b"r" {
                                    let r_str = String::from_utf8_lossy(&a.value);
                                    r_idx = r_str.parse().unwrap_or(0);
                                }
                            }
                        }
                        return Some(Ok(StreamRow {
                            row: r_idx,
                            cells: BTreeMap::new(),
                        }));
                    } else if name.as_ref() == b"c" {
                        // `<c/>` without value
                        let mut r_coord = String::new();
                        let mut t_type = None;
                        let mut s_id = None;
                        for attr in e.attributes() {
                            if let Ok(a) = attr {
                                match a.key.as_ref() {
                                    b"r" => {
                                        r_coord = String::from_utf8_lossy(&a.value).into_owned()
                                    }
                                    b"t" => {
                                        t_type =
                                            Some(String::from_utf8_lossy(&a.value).into_owned())
                                    }
                                    b"s" => s_id = String::from_utf8_lossy(&a.value).parse().ok(),
                                    _ => {}
                                }
                            }
                        }
                        if let Ok((col, _)) = coordinate_to_index(&r_coord) {
                            if let Some(row) = current_row.as_mut() {
                                let c_xml = crate::xml::worksheet::CellXml {
                                    r: r_coord,
                                    t: t_type,
                                    s: s_id,
                                    f: None,
                                    v: None,
                                };
                                row.cells.insert(col, Cell::from_xml(&c_xml));
                            }
                        }
                    }
                }
                Ok(Event::Text(e)) => {
                    if in_c {
                        if let Some(c) = &mut current_cell {
                            c.v = Some(String::from_utf8_lossy(e.as_ref()).into_owned());
                        }
                    }
                }
                Ok(Event::End(ref e)) => {
                    let name = e.name();
                    if name.as_ref() == b"c" {
                        in_c = false;
                        if let (Some(c_xml), Some(row)) =
                            (current_cell.take(), current_row.as_mut())
                        {
                            row.cells.insert(cell_col, Cell::from_xml(&c_xml));
                        }
                    } else if name.as_ref() == b"row" {
                        return current_row.map(Ok);
                    }
                }
                Ok(Event::Eof) => return None,
                Err(e) => return Some(Err(e.into())),
                _ => (),
            }
        }
    }
}
