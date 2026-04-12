use std::fs::File;
use xlsx_rs::Workbook;

#[test]
fn test_fluent_builder_api() {
    let mut workbook = Workbook::new();

    // 1. Use the fluent style builder! No need to manually create XML structs
    let bold_red_id = workbook
        .create_style()
        .bold()
        .size(16.0)
        .font_name("Arial")
        .color("FFFF0000") // Red
        .build();

    let italic_blue_id = workbook
        .create_style()
        .italic()
        .color("FF0000FF") // Blue
        .build();

    // 2. Use the fluent sheet editor!
    // It correctly borrows internal resources simultaneously and hides complexity
    if let Some(mut sheet) = workbook.edit_sheet("Sheet1") {
        // Automatically manages SharedStrings insertion and coordinate conversion
        sheet
            .write_string("A1", "Title")
            .unwrap()
            .set_style(bold_red_id);

        sheet
            .write_string("B1", "Subtitle")
            .unwrap()
            .set_style(italic_blue_id);

        sheet.write_number("A2", 123.45).unwrap();
        sheet.write_bool("B2", true).unwrap();
    }

    // 3. Verify the values using the clean Reader API
    assert_eq!(
        workbook.get_cell_value("Sheet1", "A1"),
        Some("Title".to_string())
    );
    assert_eq!(
        workbook.get_cell_value("Sheet1", "B1"),
        Some("Subtitle".to_string())
    );
    assert_eq!(
        workbook.get_cell_value("Sheet1", "A2"),
        Some("123.45".to_string())
    );
    assert_eq!(
        workbook.get_cell_value("Sheet1", "B2"),
        Some("TRUE".to_string())
    );

    // 4. Save and verify
    let path = "test_builder_output.xlsx";
    let file = File::create(path).expect("Failed to create output file");
    workbook.save(file).expect("Failed to save workbook");

    assert!(std::path::Path::new(path).exists());
}

#[test]
#[test]
fn test_strict_coordinate_types() {
    let mut workbook = xlsx_rs::Workbook::new();
    workbook.worksheets.insert(
        "Coordinates".to_string(),
        xlsx_rs::api::worksheet::Worksheet::new(),
    );
    if let mut sheet = workbook.edit_sheet("Coordinates").unwrap() {
        sheet.write_string("A1", "StrCoord").unwrap();
        sheet.write_string((2, 1), "TupleCoord").unwrap(); // B1
    }

    assert_eq!(
        workbook.get_cell_value("Coordinates", "A1"),
        Some("StrCoord".to_string())
    );
    assert_eq!(
        workbook.get_cell_value("Coordinates", (2, 1)),
        Some("TupleCoord".to_string())
    );
}
