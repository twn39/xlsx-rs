content = open("src/api/workbook.rs").read()

target = "let mut data = String::from_utf8(worksheet.to_xml_bytes().unwrap_or_default())"
replacement = """                let pt_xml_struct = if let Some(pts) = sheet_pivot_tables.get(*name) {
                    let mut pt_refs = Vec::new();
                    for (pt_id, pc_id) in pts {
                        pt_refs.push(crate::xml::worksheet::PivotTableRefXml {
                            cache_id: *pc_id,
                            name: format!("PivotTable{}", pt_id),
                            r_id: format!("rId_pt_{}", pt_id),
                        });
                    }
                    Some(crate::xml::worksheet::PivotTablesXml {
                        pivot_tables: pt_refs,
                    })
                } else {
                    None
                };

                let mut data = String::from_utf8(worksheet.to_xml_bytes(pt_xml_struct).unwrap_or_default())"""

content = content.replace(target, replacement)

# Remove the manual string injection
target2 = """                    let mut pt_xml = String::new();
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
                    
                    println!("Injecting pivot tables into sheet {}: {}", name, pt_xml);
                    data = data.replace("</worksheet>", &format!("{}</worksheet>", pt_xml));"""

replacement2 = """                    for (pt_id, _) in pts {
                        sheet_rels.push_str(&format!(
                            r#"<Relationship Id="rId_pt_{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/pivotTable" Target="../pivotTables/pivotTable{}.xml"/>"#,
                            pt_id, pt_id
                        ));
                        has_rels = true;
                    }"""

content = content.replace(target2, replacement2)

open("src/api/workbook.rs", "w").write(content)
