use std::fs::File;
use xlsx_rs::RichText;
use xlsx_rs::Workbook;

fn main() {
    let mut workbook = Workbook::new();

    // ==================
    // 1. 创建各类样式
    // ==================
    let title_style = workbook
        .create_style()
        .bold()
        .size(20.0)
        .align("center", "center", false)
        .build();

    let header_style = workbook
        .create_style()
        .bold()
        .size(16.0)
        .font_name("Arial")
        .color("FFFFFFFF") // 白色文字
        .bg_color("FF4F81BD") // 蓝底
        .align("center", "center", false) // 居中对齐
        .border_bottom("thick", "FF000000") // 底部粗黑边框
        .build();

    let currency_style = workbook
        .create_style()
        .number_format("\"¥\"#,##0.00") // 自定义数字货币格式
        .align("right", "center", false)
        .border_bottom("thin", "FFCCCCCC") // 浅色细底边
        .build();

    let alert_style = workbook
        .create_style()
        .bold()
        .italic()
        .color("FFFF0000") // 红色文字
        .bg_color("FFFFFF00") // 黄色背景警告
        .border_bottom("thin", "FFCCCCCC")
        .build();

    let total_style = workbook
        .create_style()
        .bold()
        .number_format("\"¥\"#,##0.00")
        .border_top("double", "FF000000")
        .build();

    let alert_dxf = workbook
        .create_dxf()
        .bold()
        .color("FF9C0006")
        .bg_color("FFFFC7CE")
        .build();

    let link_style = workbook.create_style().color("FF0000FF").build(); // Underline isn't explicitly in API yet, but color is blue

    // 预先注册一些全局多媒体（如图片），返回可供 Sheet 调用的唯一 index
    let test_png_bytes = std::fs::read("test.png")
        .expect("Failed to read test.png. Make sure it exists in the root directory.");
    let media_id = workbook.add_media("image1.png", test_png_bytes);

    // ==================
    // 2. 写入数据与应用样式
    // ==================
    if let Some(mut sheet) = workbook.edit_sheet("Sheet1") {
        // 第一阶段特性：调整列宽和行高
        sheet.set_col_width(1, 25.0); // Col A
        sheet.set_col_width(2, 15.0); // Col B
        sheet.set_col_width(3, 15.0); // Col C
        sheet.set_row_height(1, 40.0); // Row 1 留给大标题

        // 第一阶段特性：冻结窗格 (冻结前两行)
        sheet.freeze_panes(2, 0);

        // 第一阶段特性：合并单元格
        sheet.merge_cells("A1:C1");
        sheet
            .write_string("A1", "2026 Hardware Inventory")
            .unwrap()
            .set_style(title_style);

        // 表头 (Row 2)
        sheet
            .write_string("A2", "Item")
            .unwrap()
            .set_style(header_style);
        sheet
            .write_string("B2", "Cost")
            .unwrap()
            .set_style(header_style);
        sheet
            .write_string("C2", "In Stock")
            .unwrap()
            .set_style(header_style);

        // 数据
        sheet.write_string("A3", "Mechanical Keyboard").unwrap();
        sheet
            .write_number("B3", 1500.0)
            .unwrap()
            .set_style(currency_style);
        sheet.write_bool("C3", true).unwrap();

        // 数据 (警告样式)
        sheet
            .write_string("A4", "Gaming Mouse")
            .unwrap()
            .set_style(alert_style);
        sheet
            .write_number("B4", 800.50)
            .unwrap()
            .set_style(alert_style);
        sheet
            .write_bool("C4", false)
            .unwrap()
            .set_style(alert_style);

        // 第二阶段特性：创建表格 (Table) 自动带筛选与条纹
        sheet.add_table(
            "A2:C4",
            "HardwareTable",
            "HardwareTable",
            vec!["Item", "Cost", "In Stock"],
        );

        // 第二阶段特性：富文本 (Rich Text)
        let rich_text = RichText::new()
            .add_custom_text("Warning: ", None, None, Some("FFFF0000"), true, false)
            .add_text("Low Stock for ")
            .add_custom_text(
                "Gaming Mouse",
                Some("Arial"),
                Some(12.0),
                Some("FF0000FF"),
                true,
                true,
            );
        sheet.write_rich_string("A5", rich_text).unwrap();

        // 第三阶段特性：数据有效性 (Data Validation) 和条件格式 (Conditional Formatting)
        let drop_down_items = vec!["Mechanical Keyboard", "Gaming Mouse", "Monitor Stand"];
        sheet.add_data_validation("A3:A4", drop_down_items);

        // 当金额 > 1000 时，高亮显示红色背景与文字
        sheet.add_conditional_formatting("B3:B4", alert_dxf, "greaterThan", "1000");

        // 第二阶段特性：超链接 (Hyperlinks)
        sheet
            .write_string("A6", "Visit Google")
            .unwrap()
            .set_style(link_style);
        sheet.add_hyperlink("A6", "https://google.com");

        // 第一阶段特性：写入 Excel 公式
        sheet
            .write_string("A7", "Total Cost")
            .unwrap()
            .set_style(total_style);
        sheet
            .write_formula("B7", "SUM(B3:B4)")
            .unwrap()
            .set_style(total_style);

        // 新增的史诗级功能：插入图片！
        // 我们通过 workbook 提前写入了一个红色的 100x100 的 PNG 并获取了 media_id
        sheet.insert_image("C8", media_id, 100, 100).unwrap();
    }

    // ==================
    // 3. 生成并保存文件
    // ==================
    let path = "manual_test.xlsx";
    let file = File::create(path).expect("Failed to create file");
    workbook.save(file).expect("Failed to save workbook");

    println!("成功生成 Excel 文件： {}", path);
}
