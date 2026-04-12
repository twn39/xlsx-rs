content = open("src/api/stream_writer.rs").read()

target1 = "SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);"
replacement1 = "SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated).compression_level(Some(1));"

content = content.replace(target1, replacement1)

target2 = ".compression_method(zip::CompressionMethod::Deflated);"
replacement2 = ".compression_method(zip::CompressionMethod::Deflated)\n                .compression_level(Some(1));"
content = content.replace(target2, replacement2)

open("src/api/stream_writer.rs", "w").write(content)
