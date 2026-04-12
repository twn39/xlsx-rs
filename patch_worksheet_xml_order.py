content = open("src/xml/worksheet.rs").read()
target = """    #[serde(rename = "tableParts", skip_serializing_if = "Option::is_none")]
    pub table_parts: Option<TablePartsXml>,

    #[serde(rename = "pivotTables", skip_serializing_if = "Option::is_none")]
    pub pivot_tables: Option<PivotTablesXml>,
}"""

replacement = """    #[serde(rename = "pivotTables", skip_serializing_if = "Option::is_none")]
    pub pivot_tables: Option<PivotTablesXml>,

    #[serde(rename = "tableParts", skip_serializing_if = "Option::is_none")]
    pub table_parts: Option<TablePartsXml>,
}"""

content = content.replace(target, replacement)
open("src/xml/worksheet.rs", "w").write(content)
