content = open("src/api/workbook.rs").read()

content = content.replace("            Option<(String, String, String)>,", "            Option<(String, String, String, Vec<(Vec<u8>, String, usize)>)>,")

target_pic_tag = 'let pic_tag = "<xdr:pic><xdr:nvPicPr><xdr:cNvPr id="0" name=""/><xdr:cNvPicPr/></xdr:nvPicPr><xdr:blipFill><a:blip xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" r:embed=""/><a:stretch><a:fillRect/></a:stretch></xdr:blipFill><xdr:spPr><a:prstGeom prst=""><a:avLst/></a:prstGeom></xdr:spPr></xdr:pic>";'
replacement_pic_tag = 'let pic_tag = r#"<xdr:pic><xdr:nvPicPr><xdr:cNvPr id="0" name=""/><xdr:cNvPicPr/></xdr:nvPicPr><xdr:blipFill><a:blip xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" r:embed=""/><a:stretch><a:fillRect/></a:stretch></xdr:blipFill><xdr:spPr><a:prstGeom prst=""><a:avLst/></a:prstGeom></xdr:spPr></xdr:pic>"#;'
content = content.replace(target_pic_tag, replacement_pic_tag)

open("src/api/workbook.rs", "w").write(content)
