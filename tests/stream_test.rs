use std::fs::File;
use xlsx_rs::api::cell::{Cell, CellValue};
use xlsx_rs::api::stream_reader::WorkbookStreamReader;
use xlsx_rs::api::stream_writer::WorkbookStreamWriter;

#[test]
fn test_stream_completeness() {
    let path = "test_stream_completeness.xlsx";
    let file = File::create(path).unwrap();
    let mut writer = WorkbookStreamWriter::new(file);

    let mut sheet = writer.add_sheet("Sheet1").unwrap();
    sheet.set_col_width(1, 20.0);
    sheet.freeze_panes(1, 0);
    sheet.add_merge_cell("A1:B1");
    sheet.add_hyperlink("A2", "https://google.com");

    let cells_r1 = vec![
        sheet.write_string_cell("Merged Header", None),
        Cell::new(CellValue::Empty),
    ];
    sheet.write_row(1, &cells_r1).unwrap();

    let mut rich_text = xlsx_rs::api::rich_text::RichText::new();
    rich_text = rich_text.add_custom_text(
        "Rich",
        Some("Arial"),
        Some(12.0),
        Some("FF0000"),
        true,
        false,
    );
    rich_text = rich_text.add_text("Text");
    let cells_r2 = vec![sheet.write_rich_string_cell(rich_text, None)];
    sheet.write_row(2, &cells_r2).unwrap();

    sheet.finish().unwrap();
    writer.finish().unwrap();

    // Read back and verify
    let file = File::open(path).unwrap();
    let mut reader = WorkbookStreamReader::new(file).unwrap();
    let mut sheet_iter = reader.read_sheet("Sheet1").unwrap();

    let row1 = sheet_iter.next().unwrap().unwrap();
    assert_eq!(row1.row, 1);

    let row2 = sheet_iter.next().unwrap().unwrap();
    assert_eq!(row2.row, 2);

    if let CellValue::SharedString(idx) = row2.cells.get(&1).unwrap().value {
        assert_eq!(
            sheet_iter.get_shared_string(idx),
            Some("RichText".to_string())
        );
    } else {
        panic!("Expected SharedString");
    }
}
