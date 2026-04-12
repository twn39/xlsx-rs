content = open("src/archive/zip_archive.rs").read()

target = """        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);"""
            
replacement = """        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .compression_level(Some(1));"""

content = content.replace(target, replacement)
open("src/archive/zip_archive.rs", "w").write(content)
