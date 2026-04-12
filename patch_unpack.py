content = open("src/api/workbook.rs").read()

target1 = "if let Some((_, _, ref d_r_id)) = drawing_data {"
replacement1 = "if let Some((_, _, ref d_r_id, _)) = drawing_data {"
content = content.replace(target1, replacement1)

target2 = "if let Some((draw_xml, draw_rels, _)) = drawing_data {"
replacement2 = "if let Some((draw_xml, draw_rels, _, charts)) = drawing_data {"
content = content.replace(target2, replacement2)

target3 = """                overrides_xml.push_str(&format!(
                    r#"<Override PartName="/xl/drawings/drawing{}.xml" ContentType="application/vnd.openxmlformats-officedocument.drawing+xml"/>"#,
                    sheet_id
                ));
            }"""

replacement3 = """                overrides_xml.push_str(&format!(
                    r#"<Override PartName="/xl/drawings/drawing{}.xml" ContentType="application/vnd.openxmlformats-officedocument.drawing+xml"/>"#,
                    sheet_id
                ));
                
                for (chart_xml, chart_name, _) in charts {
                    self.archive.write_file(
                        &format!("xl/charts/{}", chart_name),
                        chart_xml,
                    );
                    overrides_xml.push_str(&format!(
                        r#"<Override PartName="/xl/charts/{}" ContentType="application/vnd.openxmlformats-officedocument.drawingml.chart+xml"/>"#,
                        chart_name
                    ));
                }
            }"""
content = content.replace(target3, replacement3)

open("src/api/workbook.rs", "w").write(content)
