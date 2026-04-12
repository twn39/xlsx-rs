content = open("src/api/worksheet.rs").read()
target = "pub fn to_xml_bytes(&self) -> Result<Vec<u8>> {"
replacement = "pub fn to_xml_bytes(&self, pivot_tables: Option<crate::xml::worksheet::PivotTablesXml>) -> Result<Vec<u8>> {"
content = content.replace(target, replacement)
content = content.replace("pivot_tables: None,", "pivot_tables,")
open("src/api/worksheet.rs", "w").write(content)
