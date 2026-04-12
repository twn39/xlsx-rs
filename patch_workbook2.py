content = open("src/api/workbook.rs").read()

# Fix the string literal escape
content = content.replace("let pic_tag = \"<xdr:pic><xdr:nvPicPr><xdr:cNvPr id=\\\"0\\\" name=\\\"\\\"/>", "let pic_tag = r#\"<xdr:pic><xdr:nvPicPr><xdr:cNvPr id=\"0\" name=\"\"/>")
content = content.replace("<xdr:cNvPicPr/></xdr:nvPicPr><xdr:blipFill><a:blip xmlns:r=\\\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\\\" r:embed=\\\"\\\"/><a:stretch><a:fillRect/></a:stretch></xdr:blipFill><xdr:spPr><a:prstGeom prst=\\\"\\\"><a:avLst/></a:prstGeom></xdr:spPr></xdr:pic>\";", "<xdr:cNvPicPr/></xdr:nvPicPr><xdr:blipFill><a:blip xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" r:embed=\"\"/><a:stretch><a:fillRect/></a:stretch></xdr:blipFill><xdr:spPr><a:prstGeom prst=\"\"><a:avLst/></a:prstGeom></xdr:spPr></xdr:pic>\"#;")

# Fix the explicit type of sheet_results
target_type = "let sheet_results: Vec<(String, u32, String, Vec<u8>, Option<String>, Option<(String, String, String)>, Option<Vec<(String, String)>>)> = "
replacement_type = "let sheet_results: Vec<(String, u32, String, Vec<u8>, Option<String>, Option<(String, String, String, Vec<(Vec<u8>, String, usize)>)>, Option<Vec<(String, String)>>)> = "
content = content.replace(target_type, replacement_type)

open("src/api/workbook.rs", "w").write(content)
