use std::fs::File;
use xlsx_rs::Workbook;

#[test]
fn test_page_layout_options() {
    let path = "test_page_layout.xlsx";
    let mut workbook = Workbook::new();

    // Add via standard DOM builder
    workbook.worksheets.insert(
        "PrintSheet".to_string(),
        xlsx_rs::api::worksheet::Worksheet::new(),
    );
    if let Some(mut sheet) = workbook.edit_sheet("PrintSheet") {
        sheet.write_string("A1", "Testing Page Layout").unwrap();
        sheet.set_page_margins(0.5, 0.5, 1.0, 1.0, 0.3, 0.3);
        sheet.set_page_setup("landscape", Some(9), Some(120)); // A4, 120%
        sheet.set_print_options(true, true, true, false);
        sheet.set_header_footer("Left&C&\"Arial,Bold\"Center Header&RRight", "Page &P of &N");
    }

    let file = File::create(path).unwrap();
    workbook.save(file).unwrap();

    // Re-read and check
    let mut reader =
        xlsx_rs::api::stream_reader::WorkbookStreamReader::new(File::open(path).unwrap()).unwrap();
    let mut sheet_iter = reader.read_sheet("PrintSheet").unwrap();
    let row = sheet_iter.next().unwrap().unwrap();
    assert_eq!(row.row, 1);
}

#[test]
fn test_stream_page_layout_options() {
    use xlsx_rs::api::stream_writer::WorkbookStreamWriter;
    let path = "test_stream_page_layout.xlsx";
    let file = File::create(path).unwrap();
    let mut writer = WorkbookStreamWriter::new(file);

    let mut sheet = writer.add_sheet("StreamPrintSheet").unwrap();
    sheet.set_page_margins(0.5, 0.5, 1.0, 1.0, 0.3, 0.3);
    sheet.set_page_setup("portrait", Some(1), None); // Letter
    sheet.set_print_options(false, false, true, true);
    sheet.set_header_footer("&CStream Header", "&CStream Footer");

    let cells = vec![sheet.write_string_cell("Stream Print Settings", None)];
    sheet.write_row(1, &cells).unwrap();

    sheet.finish().unwrap();
    writer.finish().unwrap();

    let mut reader =
        xlsx_rs::api::stream_reader::WorkbookStreamReader::new(File::open(path).unwrap()).unwrap();
    let mut sheet_iter = reader.read_sheet("StreamPrintSheet").unwrap();
    let row = sheet_iter.next().unwrap().unwrap();
    assert_eq!(row.row, 1);
}

#[test]
fn test_xml_output() {
    let pm = xlsx_rs::xml::worksheet::PageMarginsXml::default();
    let mut pm_buf = String::new();
    quick_xml::se::to_writer(&mut pm_buf, &pm).unwrap();
    println!("pm: {}", pm_buf);

    let hf = xlsx_rs::xml::worksheet::HeaderFooterXml::default();
    let mut hf_buf = String::new();
    quick_xml::se::to_writer(&mut hf_buf, &hf).unwrap();
    println!("hf: {}", hf_buf);
}
