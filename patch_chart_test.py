content = open("tests/chart_test.rs").read()

content = content.replace('sheet.insert_chart("E18", line_chart).unwrap();', """sheet.insert_chart("E18", line_chart).unwrap();
        
        // Add a Pie Chart
        let mut pie_chart = Chart::new(ChartType::Pie);
        pie_chart.set_title("Profit Share");
        pie_chart.add_series("DataSheet!$A$2:$A$5", "DataSheet!$C$2:$C$5", Some("Profit"));
        sheet.insert_chart("M2", pie_chart).unwrap();""")

open("tests/chart_test.rs", "w").write(content)
