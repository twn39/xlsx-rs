use std::fs::File;
use xlsx_rs::Workbook;
use xlsx_rs::api::stream_writer::WorkbookStreamWriter;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // ---- 1. DOM 模式生成的页面布局 Excel ----
    let dom_path = "manual_test_dom_layout.xlsx";
    let mut workbook = Workbook::new();

    // 我们手动插入一个表并编辑它
    workbook.worksheets.insert(
        "Finance_Report".to_string(),
        xlsx_rs::api::worksheet::Worksheet::new(),
    );
    if let Some(mut sheet) = workbook.edit_sheet("Finance_Report") {
        // 核心布局设置：
        // 1. 纸张缩放与方向：横向 (landscape), 纸张大小 A4 (9), 缩放比例 120%
        sheet.set_page_setup("landscape", Some(9), Some(120));

        // 2. 页面边距：上下左右各 1.0 英寸，页眉页脚 0.5 英寸
        sheet.set_page_margins(1.0, 1.0, 1.0, 1.0, 0.5, 0.5);

        // 3. 打印选项：打印网格线 (true)，打印行列号 (true)，水平居中 (true)，垂直居中 (false)
        sheet.set_print_options(true, true, true, false);

        // 4. 页眉页脚：
        // &L: 左对齐, &C: 居中, &R: 右对齐
        // &D: 日期, &T: 时间, &P: 当前页码, &N: 总页数
        // &"Font,Style": 字体设置
        let header = "&L&D &T&C&\"Arial,Bold\"企业级财务数据报表 (DOM模式)&R绝密";
        let footer = "&C第 &P 页，共 &N 页";
        sheet.set_header_footer(header, footer);

        // 写入一些跨越多页的测试数据
        for r in 1..=100 {
            for c in 1..=10 {
                let coord = xlsx_rs::utils::coordinate::index_to_coordinate(c, r);
                sheet
                    .write_string(coord.as_str(), &format!("Data_R{}_C{}", r, c))
                    .unwrap();
            }
        }
    }

    let file = File::create(dom_path)?;
    workbook.save(file)?;
    println!("✅ 成功生成 DOM 模式测试文件: {}", dom_path);

    // ---- 2. Stream 流式模式生成的页面布局 Excel ----
    let stream_path = "manual_test_stream_layout.xlsx";
    let file = File::create(stream_path)?;
    let mut writer = WorkbookStreamWriter::new(file);

    let mut sheet = writer.add_sheet("Stream_Report")?;

    // 核心布局设置（与 DOM 模式非常类似，但完全适应流式引擎的低内存管道）：
    // 1. 纵向 (portrait), 信纸 (1)
    sheet.set_page_setup("portrait", Some(1), None);

    // 2. 窄边距
    sheet.set_page_margins(0.25, 0.25, 0.75, 0.75, 0.3, 0.3);

    // 3. 不打印网格线，但水平和垂直都居中
    sheet.set_print_options(false, false, true, true);

    let header = "&L&\"Consolas,Italic\"Stream Generated&R&P/&N";
    let footer = "&C- 内部资料 -";
    sheet.set_header_footer(header, footer);

    // 写入 50 行流式数据
    for r in 1..=50 {
        let mut cells = Vec::new();
        for c in 1..=5 {
            cells.push(sheet.write_string_cell(&format!("Stream_R{}_C{}", r, c), None));
        }
        sheet.write_row(r, &cells)?;
    }

    sheet.finish()?;
    writer.finish()?;
    println!("✅ 成功生成 Stream 流式模式测试文件: {}", stream_path);
    println!("👉 请打开上述两个 Excel 文件，进入【页面布局】和【打印预览 (Ctrl+P)】查看效果！");

    Ok(())
}
