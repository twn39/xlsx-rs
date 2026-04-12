content = open("src/api/chart.rs").read()

content = content.replace("pub enum ChartType {\n    Bar,\n    Line,\n}", "pub enum ChartType {\n    Bar,\n    Line,\n    Pie,\n    Scatter,\n}")

target1 = """        let chart_type_tag = match self.chart_type {
            ChartType::Bar => "c:barChart",
            ChartType::Line => "c:lineChart",
        };"""
replacement1 = """        let chart_type_tag = match self.chart_type {
            ChartType::Bar => "c:barChart",
            ChartType::Line => "c:lineChart",
            ChartType::Pie => "c:pieChart",
            ChartType::Scatter => "c:scatterChart",
        };"""
content = content.replace(target1, replacement1)

target2 = """        // Axes IDs for plot area
        xml.push_str(r#"<c:axId val="10000000"/><c:axId val="10000001"/>"#);
        xml.push_str(&format!("</{}>", chart_type_tag));

        // Category Axis
        xml.push_str(r#"<c:catAx><c:axId val="10000000"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="b"/><c:crossAx val="10000001"/><c:tickLblPos val="nextTo"/></c:catAx>"#);
        // Value Axis
        xml.push_str(r#"<c:valAx><c:axId val="10000001"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="l"/><c:crossAx val="10000000"/><c:tickLblPos val="nextTo"/></c:valAx>"#);"""

replacement2 = """        // Axes IDs for plot area (Pie charts do not have axes)
        if self.chart_type != ChartType::Pie {
            xml.push_str(r#"<c:axId val="10000000"/><c:axId val="10000001"/>"#);
        }
        xml.push_str(&format!("</{}>", chart_type_tag));

        if self.chart_type != ChartType::Pie {
            // Category Axis
            xml.push_str(r#"<c:catAx><c:axId val="10000000"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="b"/><c:crossAx val="10000001"/><c:tickLblPos val="nextTo"/></c:catAx>"#);
            // Value Axis
            xml.push_str(r#"<c:valAx><c:axId val="10000001"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="l"/><c:crossAx val="10000000"/><c:tickLblPos val="nextTo"/></c:valAx>"#);
        }"""
content = content.replace(target2, replacement2)

target3 = """        if self.chart_type == ChartType::Bar {
            xml.push_str(r#"<c:barDir val="col"/><c:grouping val="clustered"/>"#);
        } else {
            xml.push_str(r#"<c:grouping val="standard"/>"#);
        }"""
replacement3 = """        match self.chart_type {
            ChartType::Bar => {
                xml.push_str(r#"<c:barDir val="col"/><c:grouping val="clustered"/>"#);
            }
            ChartType::Line => {
                xml.push_str(r#"<c:grouping val="standard"/>"#);
            }
            ChartType::Pie => {
                // Pie chart doesn't need grouping
            }
            ChartType::Scatter => {
                xml.push_str(r#"<c:scatterStyle val="lineMarker"/>"#);
            }
        }"""
content = content.replace(target3, replacement3)

target4 = """            if self.chart_type == ChartType::Line {
                xml.push_str(r#"<c:marker><c:symbol val="none"/></c:marker>"#);
            }"""
replacement4 = """            if self.chart_type == ChartType::Line || self.chart_type == ChartType::Scatter {
                xml.push_str(r#"<c:marker><c:symbol val="none"/></c:marker>"#);
            }"""
content = content.replace(target4, replacement4)

open("src/api/chart.rs", "w").write(content)
