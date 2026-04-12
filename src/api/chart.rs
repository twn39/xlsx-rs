#[derive(Debug, Clone, PartialEq)]
pub enum ChartType {
    Bar,
    Line,
    Pie,
    Scatter,
}

#[derive(Debug, Clone)]
pub struct Series {
    pub cat: String,
    pub val: String,
    pub title: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Chart {
    pub chart_type: ChartType,
    pub title: Option<String>,
    pub series: Vec<Series>,
}

impl Chart {
    pub fn new(chart_type: ChartType) -> Self {
        Self {
            chart_type,
            title: None,
            series: Vec::new(),
        }
    }

    pub fn set_title(&mut self, title: &str) -> &mut Self {
        self.title = Some(title.to_string());
        self
    }

    pub fn add_series(&mut self, cat: &str, val: &str, title: Option<&str>) -> &mut Self {
        self.series.push(Series {
            cat: cat.to_string(),
            val: val.to_string(),
            title: title.map(|s| s.to_string()),
        });
        self
    }

    pub fn to_xml_bytes(&self) -> Vec<u8> {
        let mut xml = String::new();
        xml.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#);
        xml.push('\n');
        xml.push_str(r#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">"#);
        xml.push_str(r#"<c:chart>"#);

        if let Some(title) = &self.title {
            xml.push_str(r#"<c:title><c:tx><c:rich><a:bodyPr/><a:lstStyle/><a:p><a:pPr><a:defRPr/></a:pPr><a:r><a:rPr lang="en-US"/><a:t>"#);
            xml.push_str(title);
            xml.push_str(
                r#"</a:t></a:r></a:p></c:rich></c:tx><c:layout/><c:overlay val="0"/></c:title>"#,
            );
        } else {
            xml.push_str(r#"<c:autoTitleDeleted val="1"/>"#);
        }

        xml.push_str(r#"<c:plotArea><c:layout/>"#);

        let chart_type_tag = match self.chart_type {
            ChartType::Bar => "c:barChart",
            ChartType::Line => "c:lineChart",
            ChartType::Pie => "c:pieChart",
            ChartType::Scatter => "c:scatterChart",
        };

        xml.push_str(&format!("<{}>", chart_type_tag));
        match self.chart_type {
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
        }

        for (idx, series) in self.series.iter().enumerate() {
            xml.push_str(r#"<c:ser>"#);
            xml.push_str(&format!(
                r#"<c:idx val="{}"/><c:order val="{}"/>"#,
                idx, idx
            ));

            if let Some(title) = &series.title {
                xml.push_str(r#"<c:tx>"#);
                if title.contains("!") {
                    // It's a formula / ref
                    xml.push_str(&format!(r#"<c:strRef><c:f>{}</c:f></c:strRef>"#, title));
                } else {
                    // Literal string title
                    xml.push_str(r#"<c:v>"#);
                    xml.push_str(title);
                    xml.push_str(r#"</c:v>"#);
                }
                xml.push_str(r#"</c:tx>"#);
            }

            if self.chart_type == ChartType::Line || self.chart_type == ChartType::Scatter {
                xml.push_str(r#"<c:marker><c:symbol val="none"/></c:marker>"#);
            }
            xml.push_str(&format!(
                r#"<c:cat><c:numRef><c:f>{}</c:f></c:numRef></c:cat>"#,
                series.cat
            ));
            xml.push_str(&format!(
                r#"<c:val><c:numRef><c:f>{}</c:f></c:numRef></c:val>"#,
                series.val
            ));
            xml.push_str(r#"</c:ser>"#);
        }

        // Axes IDs for plot area (Pie charts do not have axes)
        if self.chart_type != ChartType::Pie {
            xml.push_str(r#"<c:axId val="10000000"/><c:axId val="10000001"/>"#);
        }
        xml.push_str(&format!("</{}>", chart_type_tag));

        if self.chart_type != ChartType::Pie {
            // Category Axis
            xml.push_str(r#"<c:catAx><c:axId val="10000000"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="b"/><c:crossAx val="10000001"/><c:tickLblPos val="nextTo"/></c:catAx>"#);
            // Value Axis
            xml.push_str(r#"<c:valAx><c:axId val="10000001"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="0"/><c:axPos val="l"/><c:crossAx val="10000000"/><c:tickLblPos val="nextTo"/></c:valAx>"#);
        }

        xml.push_str(r#"</c:plotArea>"#);
        xml.push_str(r#"<c:legend><c:legendPos val="r"/><c:layout/></c:legend>"#);
        xml.push_str(
            r#"<c:plotVisOnly val="1"/><c:dispBlanksAs val="gap"/></c:chart></c:chartSpace>"#,
        );

        xml.into_bytes()
    }
}
