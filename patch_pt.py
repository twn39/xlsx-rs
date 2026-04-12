content = open("src/api/pivot_table.rs").read()

# 1. Add <m/> to sharedItems
content = content.replace(
    r'<cacheField name="{}" numFmtId="0"><sharedItems count="0"/></cacheField>',
    r'<cacheField name="{}" numFmtId="0"><sharedItems containsBlank="1" count="0"><m/></sharedItems></cacheField>'
)

# 2. Add compact, outline, defaultSubtotal to pivotField
content = content.replace(
    r'xml.push_str(&format!(r#"<pivotField{} showAll="0"><items count="1"><item t="default"/></items></pivotField>"#, axis));',
    r'xml.push_str(&format!(r#"<pivotField{} compact="0" outline="0" showAll="0" defaultSubtotal="1"><items count="1"><item t="default"/></items></pivotField>"#, axis));'
)

# 3. rowItems -> <i><x/></i>
content = content.replace(
    r'xml.push_str(r#"<rowItems count="1"><i/></rowItems>"#);',
    r'xml.push_str(r#"<rowItems count="1"><i><x/></i></rowItems>"#);'
)

# 4. colItems -> <colItems count="1"><i/></colItems>
target_col_items = """        if !self.columns.is_empty() {
            xml.push_str(&format!(r#"<colFields count="{}">"#, self.columns.len()));
            for col in &self.columns {
                if let Some(idx) = headers.iter().position(|h| h == col) {
                    xml.push_str(&format!(r#"<field x="{}"/>"#, idx));
                }
            }
            xml.push_str(r#"</colFields>"#);
        }"""
        
replacement_col_items = """        if !self.columns.is_empty() {
            xml.push_str(&format!(r#"<colFields count="{}">"#, self.columns.len()));
            for col in &self.columns {
                if let Some(idx) = headers.iter().position(|h| h == col) {
                    xml.push_str(&format!(r#"<field x="{}"/>"#, idx));
                }
            }
            xml.push_str(r#"</colFields>"#);
            xml.push_str(r#"<colItems count="1"><i/></colItems>"#);
        }"""
content = content.replace(target_col_items, replacement_col_items)

open("src/api/pivot_table.rs", "w").write(content)
