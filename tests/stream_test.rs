use std::fs::File;
use xlsx_rs::{WorkbookStreamReader, WorkbookStreamWriter};

#[test]
fn test_stream_write_and_read() {
    let path = "test_stream_output.xlsx";

    // 1. Streaming Write
    {
        let file = File::create(path).unwrap();
        let mut writer = WorkbookStreamWriter::new(file);

        let header_style = writer
            .create_style()
            .bold()
            .color("FF0000FF") // Blue text
            .build();

        let mut sheet_writer = writer.add_sheet("StreamSheet1").unwrap();

        for row_idx in 1..=100 {
            let mut cells = Vec::new();

            // Add a string cell (automatically managed in sharedStrings)
            cells.push(sheet_writer.write_string_cell(
                &format!("Data_{}", row_idx),
                if row_idx == 1 {
                    Some(header_style)
                } else {
                    None
                },
            ));

            // Add a number cell
            cells.push(sheet_writer.write_number_cell((row_idx * 10) as f64, None));

            // Add a boolean cell
            cells.push(sheet_writer.write_bool_cell(row_idx % 2 == 0, None));

            // Add a formula cell
            cells.push(sheet_writer.write_formula_cell(&format!("B{}*2", row_idx), None));

            sheet_writer.write_row(row_idx, &cells).unwrap();
        }

        sheet_writer.finish().unwrap();
        writer.finish().unwrap();
    }

    // 2. Streaming Read
    {
        let file = File::open(path).unwrap();
        let mut reader = WorkbookStreamReader::new(file).unwrap();

        let mut sheet_iter = reader.read_sheet("StreamSheet1").unwrap();
        let mut count = 0;

        while let Some(row_result) = sheet_iter.next() {
            let row = row_result.unwrap();
            count += 1;

            assert_eq!(row.row, count);

            // Verify column 1 (String)
            let cell1 = row.cells.get(&1).unwrap();
            if let xlsx_rs::api::cell::CellValue::SharedString(idx) = cell1.value {
                assert_eq!(
                    sheet_iter.get_shared_string(idx).unwrap(),
                    format!("Data_{}", count)
                );
            } else {
                panic!("Expected shared string");
            }
            // Verify column 2 (Number)
            let cell2 = row.cells.get(&2).unwrap();
            if let xlsx_rs::api::cell::CellValue::Number(num) = cell2.value {
                assert_eq!(num, (count * 10) as f64);
            } else {
                panic!("Expected number");
            }

            // Verify column 4 (Formula)
            let cell4 = row.cells.get(&4).unwrap();
            assert_eq!(
                cell4.formula.as_deref(),
                Some(format!("B{}*2", count).as_str())
            );
        }

        assert_eq!(count, 100);
    }
}
