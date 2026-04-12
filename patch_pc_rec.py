content = open("src/api/workbook.rs").read()
target = """            self.archive.write_file(&format!("xl/pivotCache/pivotCacheDefinition{}.xml", pc_id), pc_xml);
            self.archive.write_file(&format!("xl/pivotTables/pivotTable{}.xml", pt_id), pt_xml);"""

replacement = """            self.archive.write_file(&format!("xl/pivotCache/pivotCacheDefinition{}.xml", pc_id), pc_xml);
            self.archive.write_file(&format!("xl/pivotCache/pivotCacheRecords{}.xml", pc_id), br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<pivotCacheRecords xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" count="0"/>"#.to_vec());
            self.archive.write_file(&format!("xl/pivotTables/pivotTable{}.xml", pt_id), pt_xml);
            
            let mut pc_rels = String::new();
            pc_rels.push_str(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n"#);
            pc_rels.push_str(r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#);
            pc_rels.push_str(&format!(r#"<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/pivotCacheRecords" Target="pivotCacheRecords{}.xml"/>"#, pc_id));
            pc_rels.push_str("</Relationships>");
            self.archive.write_file(&format!("xl/pivotCache/_rels/pivotCacheDefinition{}.xml.rels", pc_id), pc_rels.into_bytes());"""
content = content.replace(target, replacement)

target2 = """            pt_overrides.push_str(&format!(
                r#"<Override PartName="/xl/pivotCache/pivotCacheDefinition{}.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.pivotCacheDefinition+xml"/>"#,
                pc_id
            ));
        }"""
replacement2 = """            pt_overrides.push_str(&format!(
                r#"<Override PartName="/xl/pivotCache/pivotCacheDefinition{}.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.pivotCacheDefinition+xml"/>"#,
                pc_id
            ));
            pt_overrides.push_str(&format!(
                r#"<Override PartName="/xl/pivotCache/pivotCacheRecords{}.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.pivotCacheRecords+xml"/>"#,
                pc_id
            ));
        }"""
content = content.replace(target2, replacement2)

open("src/api/workbook.rs", "w").write(content)
