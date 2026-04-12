content = open("src/api/worksheet.rs").read()
target = """            drawing,
            legacy_drawing: None,
            table_parts,
            pivot_tables: None,"""
replacement = """            drawing,
            legacy_drawing: None,
            pivot_tables: None,
            table_parts,"""
content = content.replace(target, replacement)
open("src/api/worksheet.rs", "w").write(content)
