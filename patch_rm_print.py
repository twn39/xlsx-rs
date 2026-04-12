content = open("src/api/workbook.rs").read()
target = """                let pt_xml_struct = if let Some(pts) = sheet_pivot_tables.get(name) {
                    println!("Constructed pt_xml_struct for {}: {:?}", name, pt_refs);"""
replacement = """                let pt_xml_struct = if let Some(pts) = sheet_pivot_tables.get(name) {"""
content = content.replace(target, replacement)
open("src/api/workbook.rs", "w").write(content)
