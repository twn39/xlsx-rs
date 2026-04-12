import sys

content = open("src/api/workbook.rs").read()

target = """                    for (img_idx, img) in worksheet.images.iter().enumerate() {"""
replacement = """                    let mut chart_data_list = Vec::new();
                    let mut c_idx = 1;

                    for (img_idx, img) in worksheet.images.iter().enumerate() {"""

content = content.replace(target, replacement)

target2 = """                        drawing_xml.two_cell_anchors.push(anchor);
                    }
                    drawing_rels.push_str("</Relationships>");"""

replacement2 = """                        drawing_xml.two_cell_anchors.push(anchor);
                    }

                    for chart_placement in worksheet.charts.iter() {
                        let inner_r_id = worksheet.images.len() + c_idx;
                        let chart_name = format!("chart{}.xml", (sheet_id - 1) * 10 + c_idx as u32);
                        
                        drawing_rels.push_str(&format!(
                            r#"<Relationship Id="rId{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/chart" Target="../charts/{}"/>"#,
                            inner_r_id, chart_name
                        ));

                        // Add TwoCellAnchor for Chart
                        let anchor = crate::xml::drawings::TwoCellAnchorXml {
                            from: crate::xml::drawings::MarkerXml {
                                col: chart_placement.col - 1,
                                col_off: 0,
                                row: chart_placement.row - 1,
                                row_off: 0,
                            },
                            to: crate::xml::drawings::MarkerXml {
                                col: chart_placement.col - 1 + 8, // Arbitrary width ~8 cols
                                col_off: chart_placement.width_emu,
                                row: chart_placement.row - 1 + 15, // Arbitrary height ~15 rows
                                row_off: chart_placement.height_emu,
                            },
                            pic: crate::xml::drawings::PicXml::default(), // Not used for chart, but struct requires it currently
                            client_data: crate::xml::drawings::EmptyXml::default(),
                        };
                        drawing_xml.two_cell_anchors.push(anchor);

                        chart_data_list.push((chart_placement.chart.to_xml_bytes(), chart_name, inner_r_id));
                        c_idx += 1;
                    }

                    drawing_rels.push_str("</Relationships>");"""

content = content.replace(target2, replacement2)

target3 = """                    // Inject missing namespaces
                    inner_buf = inner_buf.replace("<xdr:wsDr>", r#"<xdr:wsDr xmlns:xdr="http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">"#);
                    d_buf.push_str(&inner_buf);

                    Some((d_buf, drawing_rels, format!("rId{}", assigned_r_id)))"""

replacement3 = """                    // Inject missing namespaces
                    for (_, _, inner_r_id) in chart_data_list.iter() {
                        let pic_tag = "<xdr:pic><xdr:nvPicPr><xdr:cNvPr id=\"0\" name=\"\"/><xdr:cNvPicPr/></xdr:nvPicPr><xdr:blipFill><a:blip xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" r:embed=\"\"/><a:stretch><a:fillRect/></a:stretch></xdr:blipFill><xdr:spPr><a:prstGeom prst=\"\"><a:avLst/></a:prstGeom></xdr:spPr></xdr:pic>";
                        let graphic_frame = format!(
                            r#"<xdr:graphicFrame><xdr:nvGraphicFramePr><xdr:cNvPr id="{}" name="Chart {}"/><xdr:cNvGraphicFramePr/></xdr:nvGraphicFramePr><xdr:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/></xdr:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" r:id="rId{}"/></a:graphicData></a:graphic></xdr:graphicFrame>"#,
                            inner_r_id, inner_r_id, inner_r_id
                        );
                        inner_buf = inner_buf.replacen(pic_tag, &graphic_frame, 1);
                    }

                    inner_buf = inner_buf.replace("<xdr:wsDr>", r#"<xdr:wsDr xmlns:xdr="http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">"#);
                    d_buf.push_str(&inner_buf);

                    Some((d_buf, drawing_rels, format!("rId{}", assigned_r_id), chart_data_list))"""

content = content.replace(target3, replacement3)

target4 = """                (
                    name.clone(),
                    sheet_id,
                    path,
                    data.into_bytes(),
                    rels_xml,
                    drawing_data,
                    tables_data,
                )"""

replacement4 = """                (
                    name.clone(),
                    sheet_id,
                    path,
                    data.into_bytes(),
                    rels_xml,
                    drawing_data,
                    tables_data,
                )"""

open("src/api/workbook.rs", "w").write(content)
