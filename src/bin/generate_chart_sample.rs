use std::fs::File;
use xlsx_rs::Workbook;
use xlsx_rs::api::chart::{Chart, ChartType};

fn main() {
    let path = "chart_sample.xlsx";
    let mut workbook = Workbook::new();

    workbook.worksheets.insert(
        "DataSheet".to_string(),
        xlsx_rs::api::worksheet::Worksheet::new(),
    );
    if let Some(mut sheet) = workbook.edit_sheet("DataSheet") {
        sheet.write_string("A1", "Year").unwrap();
        sheet.write_string("B1", "Revenue").unwrap();
        sheet.write_string("C1", "Profit").unwrap();

        for r in 2..=5 {
            let row = r as u32;
            sheet
                .write_string(&format!("A{}", row), &format!("202{}", r - 1))
                .unwrap(); // A
            sheet
                .write_number(&format!("B{}", row), (r * 100) as f64)
                .unwrap(); // B
            sheet
                .write_number(&format!("C{}", row), (r * 30) as f64)
                .unwrap(); // C
        }

        // Add a Bar Chart
        let mut chart = Chart::new(ChartType::Bar);
        chart.set_title("Financial Performance");
        chart.add_series(
            "DataSheet!$A$2:$A$5",
            "DataSheet!$B$2:$B$5",
            Some("Revenue"),
        );
        chart.add_series("DataSheet!$A$2:$A$5", "DataSheet!$C$2:$C$5", Some("Profit"));

        sheet.insert_chart("E2", chart).unwrap();

        // Add a Line Chart
        let mut line_chart = Chart::new(ChartType::Line);
        line_chart.set_title("Trend");
        line_chart.add_series(
            "DataSheet!$A$2:$A$5",
            "DataSheet!$C$2:$C$5",
            Some("Profit Trend"),
        );
        sheet.insert_chart("E18", line_chart).unwrap();

        // Add a Pie Chart
        let mut pie_chart = Chart::new(ChartType::Pie);
        pie_chart.set_title("Profit Share");
        pie_chart.add_series("DataSheet!$A$2:$A$5", "DataSheet!$C$2:$C$5", Some("Profit"));
        sheet.insert_chart("M2", pie_chart).unwrap();
    }

    let file = File::create(path).unwrap();
    workbook.save(file).unwrap();
    println!("Successfully generated {}", path);
}
