content = open("src/api/workbook.rs").read()
target = """                    Some(crate::xml::worksheet::PivotTablesXml {
                        pivot_tables: pt_refs,
                    })"""
replacement = """                    println!("Constructed pt_xml_struct for {}: {:?}", name, pt_refs);
                    Some(crate::xml::worksheet::PivotTablesXml {
                        pivot_tables: pt_refs,
                    })"""
content = content.replace(target, replacement)
open("src/api/workbook.rs", "w").write(content)
