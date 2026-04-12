use std::fs::File;
use xlsx_rs::Workbook;

#[test]
fn test_create_and_write_workbook() {
    let mut workbook = Workbook::new();

    // To avoid mutable borrow conflict between `shared_strings` and `worksheets`,
    // extract both references from the `workbook`.
    let shared_strings = &mut workbook.shared_strings;
    if let Some(sheet) = workbook.worksheets.get_mut("Sheet1") {
        sheet.write_string(1, 1, "Hello", shared_strings);
        sheet.write_string(1, 2, "World", shared_strings);
        sheet.write_number(2, 1, 42.0);
        sheet.write_number(2, 2, 3.1415);
    }

    let path = "test_output.xlsx";
    let file = File::create(path).expect("Failed to create file");
    workbook.save(file).expect("Failed to save workbook");

    // Verify file exists
    assert!(std::path::Path::new(path).exists());
}
