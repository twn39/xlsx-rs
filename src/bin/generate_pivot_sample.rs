use xlsx_rs::Workbook;
use xlsx_rs::api::pivot_table::{PivotTableOptions, PivotSubtotal};
use std::fs::File;

fn main() {
    let path = "pivot_sample.xlsx";
    let mut workbook = Workbook::new();
    
    workbook.worksheets.insert("DataSheet".to_string(), xlsx_rs::api::worksheet::Worksheet::new());
    if let Some(mut sheet) = workbook.edit_sheet("DataSheet") {
        sheet.write_string("A1", "Date").unwrap();
        sheet.write_string("B1", "Region").unwrap();
        sheet.write_string("C1", "SalesRep").unwrap();
        sheet.write_string("D1", "Product").unwrap();
        sheet.write_string("E1", "Revenue").unwrap();
        
        // Add some dummy data
        let regions = ["North", "South", "East", "West"];
        let reps = ["Alice", "Bob", "Charlie", "David"];
        let products = ["Widget A", "Widget B", "Gizmo"];
        
        for r in 2..=13 {
            let row = r as u32;
            sheet.write_string(&format!("A{}", row), "2026-Q1").unwrap();
            sheet.write_string(&format!("B{}", row), regions[(r % 4) as usize]).unwrap();
            sheet.write_string(&format!("C{}", row), reps[(r % 4) as usize]).unwrap();
            sheet.write_string(&format!("D{}", row), products[(r % 3) as usize]).unwrap();
            sheet.write_number(&format!("E{}", row), (r * 1500) as f64).unwrap();
        }
    }

    workbook.worksheets.insert("Summary".to_string(), xlsx_rs::api::worksheet::Worksheet::new());

    let mut opts = PivotTableOptions::new("PivotSummary", "DataSheet!A1:E13", "Summary", "B3");
    opts.add_row_field("Region")
        .add_column_field("Date")
        .add_filter_field("SalesRep")
        .add_data_field("Revenue", "Total Revenue", PivotSubtotal::Sum, 0);

    workbook.add_pivot_table(opts);

    let file = File::create(path).unwrap();
    workbook.save(file).unwrap();
    println!("Saved {}", path);
}
