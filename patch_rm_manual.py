content = open("src/api/workbook.rs").read()

bad_chunk = """                if let Some(pts) = sheet_pivot_tables.get(name) {
                    let mut pt_xml = String::new();
                    pt_xml.push_str("<pivotTables>");
                    for (pt_id, pc_id) in pts {
                        sheet_rels.push_str(&format!(
                            r#"<Relationship Id="rId_pt_{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/pivotTable" Target="../pivotTables/pivotTable{}.xml"/>"#,
                            pt_id, pt_id
                        ));
                        has_rels = true;
                        
                        pt_xml.push_str(&format!(
                            r#"<pivotTable cacheId="{}" name="PivotTable{}" r:id="rId_pt_{}"/>"#,
                            pc_id, pt_id, pt_id
                        ));
                    }
                    pt_xml.push_str("</pivotTables>");
                    
                    data = data.replace("</worksheet>", &format!("{}</worksheet>", pt_xml));
                }"""

good_chunk = """                if let Some(pts) = sheet_pivot_tables.get(name) {
                    for (pt_id, _) in pts {
                        sheet_rels.push_str(&format!(
                            r#"<Relationship Id="rId_pt_{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/pivotTable" Target="../pivotTables/pivotTable{}.xml"/>"#,
                            pt_id, pt_id
                        ));
                        has_rels = true;
                    }
                }"""

content = content.replace(bad_chunk, good_chunk)
open("src/api/workbook.rs", "w").write(content)
