use std::fs::File;
use xlsx_rs::Workbook;
use xlsx_rs::xml::styles::{ColorXml, EmptyXml, FontXml, XfXml};

#[test]
fn test_create_styles_and_read() {
    let mut workbook = Workbook::new();

    // Create a new font (e.g., Bold Red Text)
    let font = FontXml {
        bold: Some(EmptyXml {}),
        color: Some(ColorXml {
            rgb: Some("FFFF0000".to_string()),
        }),
        ..Default::default()
    };

    // Add font to manager and get its ID
    let font_id = workbook.styles.add_font(font);

    // Create a new cell formatting (XF) using this font
    let xf = XfXml {
        font_id: Some(font_id),
        apply_font: Some(1),
        ..Default::default()
    };

    // Add XF to manager and get the style_id for the cell
    let style_id = workbook.styles.add_style(xf);

    // Write data with style
    {
        let shared_strings = &mut workbook.shared_strings;
        if let Some(sheet) = workbook.worksheets.get_mut("Sheet1") {
            // Unstyled text
            sheet.write_string(1, 1, "Normal Text", shared_strings);

            // Styled text
            let str_idx = shared_strings.add_string("Bold Red Text".to_string());
            let cell =
                xlsx_rs::api::cell::Cell::new(xlsx_rs::api::cell::CellValue::SharedString(str_idx))
                    .with_style(style_id);
            sheet.set_cell(2, 1, cell);

            // Number
            sheet.write_number(3, 1, 100.5);
        }
    }

    // Verify Reader API before saving
    assert_eq!(
        workbook.get_cell_value("Sheet1", "A1"),
        Some("Normal Text".to_string())
    );
    assert_eq!(
        workbook.get_cell_value("Sheet1", "A2"),
        Some("Bold Red Text".to_string())
    );
    assert_eq!(
        workbook.get_cell_value("Sheet1", "A3"),
        Some("100.5".to_string())
    );
    assert_eq!(workbook.get_cell_value("Sheet1", "B1"), None); // Empty

    let path = "test_styles_output.xlsx";
    let file = File::create(path).expect("Failed to create file");
    workbook.save(file).expect("Failed to save workbook");

    assert!(std::path::Path::new(path).exists());

    // Now let's test Reading it back
    let read_file = File::open(path).expect("Failed to open written file");
    let read_workbook = Workbook::from_reader(read_file).expect("Failed to parse workbook");

    // Check if the read values match
    assert_eq!(
        read_workbook.get_cell_value("Sheet1", "A1"),
        Some("Normal Text".to_string())
    );
    assert_eq!(
        read_workbook.get_cell_value("Sheet1", "A2"),
        Some("Bold Red Text".to_string())
    );
    assert_eq!(
        read_workbook.get_cell_value("Sheet1", "A3"),
        Some("100.5".to_string())
    );

    // Check if the style ID persisted
    let sheet1 = read_workbook.worksheets.get("Sheet1").unwrap();
    let cell_a2 = sheet1.get_cell(2, 1).unwrap();
    assert_eq!(cell_a2.style_id, Some(style_id));
}
