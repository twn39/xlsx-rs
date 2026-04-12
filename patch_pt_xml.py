content = open("src/api/pivot_table.rs").read()

target_cache = """        xml.push_str(&format!(r#"<cacheFields count="{}">"#, headers.len()));
        for header in headers {
            xml.push_str(&format!(r#"<cacheField name="{}" numFmtId="0"><sharedItems count="0"/></cacheField>"#, header));
        }
        xml.push_str(r#"</cacheFields></pivotCacheDefinition>"#);"""

replacement_cache = """        xml.push_str(&format!(r#"<cacheFields count="{}">"#, headers.len()));
        for header in headers {
            xml.push_str(&format!(r#"<cacheField name="{}" numFmtId="0"><sharedItems containsBlank="1" count="0"><m/></sharedItems></cacheField>"#, header));
        }
        xml.push_str(r#"</cacheFields></pivotCacheDefinition>"#);"""

content = content.replace(target_cache, replacement_cache)

target_pt = """            if show_all {
                xml.push_str(&format!(r#"<pivotField showAll="0"/>"#));
            } else {
                xml.push_str(&format!(r#"<pivotField{} showAll="0"><items count="1"><item t="default"/></items></pivotField>"#, axis));
            }
        }
        xml.push_str(r#"</pivotFields>"#);
        
        // Row Fields
        if !self.rows.is_empty() {
            xml.push_str(&format!(r#"<rowFields count="{}">"#, self.rows.len()));
            for row in &self.rows {
                if let Some(idx) = headers.iter().position(|h| h == row) {
                    xml.push_str(&format!(r#"<field x="{}"/>"#, idx));
                }
            }
            xml.push_str(r#"</rowFields>"#);
            
            xml.push_str(&format!(r#"<rowItems count="1"><i/></rowItems>"#));
        }

        // Col Fields
        if !self.columns.is_empty() {
            xml.push_str(&format!(r#"<colFields count="{}">"#, self.columns.len()));
            for col in &self.columns {
                if let Some(idx) = headers.iter().position(|h| h == col) {
                    xml.push_str(&format!(r#"<field x="{}"/>"#, idx));
                }
            }
            xml.push_str(r#"</colFields>"#);
        }
        
        // Page Fields (Filters)"""

replacement_pt = """            if show_all {
                xml.push_str(r#"<pivotField showAll="0"/>"#);
            } else {
                xml.push_str(&format!(r#"<pivotField{} compact="0" outline="0" showAll="0" defaultSubtotal="1"><items count="1"><item t="default"/></items></pivotField>"#, axis));
            }
        }
        xml.push_str(r#"</pivotFields>"#);
        
        // Row Fields
        if !self.rows.is_empty() {
            xml.push_str(&format!(r#"<rowFields count="{}">"#, self.rows.len()));
            for row in &self.rows {
                if let Some(idx) = headers.iter().position(|h| h == row) {
                    xml.push_str(&format!(r#"<field x="{}"/>"#, idx));
                }
            }
            xml.push_str(r#"</rowFields>"#);
            
            xml.push_str(r#"<rowItems count="1"><i><x/></i></rowItems>"#);
        }

        // Col Fields
        if !self.columns.is_empty() {
            xml.push_str(&format!(r#"<colFields count="{}">"#, self.columns.len()));
            for col in &self.columns {
                if let Some(idx) = headers.iter().position(|h| h == col) {
                    xml.push_str(&format!(r#"<field x="{}"/>"#, idx));
                }
            }
            xml.push_str(r#"</colFields>"#);
            
            xml.push_str(r#"<colItems count="1"><i/></colItems>"#);
        }
        
        // Page Fields (Filters)"""

content = content.replace(target_pt, replacement_pt)
open("src/api/pivot_table.rs", "w").write(content)
