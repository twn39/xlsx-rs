content = open("src/api/pivot_table.rs").read()
target = """xml.push_str(r#"<pivotCacheDefinition xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" invalid="1" refreshOnLoad="1" recordCount="0">"#);"""
replacement = """xml.push_str(r#"<pivotCacheDefinition xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" r:id="rId1" invalid="1" refreshOnLoad="1" recordCount="0">"#);"""
content = content.replace(target, replacement)
open("src/api/pivot_table.rs", "w").write(content)
