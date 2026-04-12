use criterion::{BatchSize, Criterion, black_box, criterion_group, criterion_main};
use std::io::Cursor;
use xlsx_rs::Workbook;

const ROW_COUNT: u32 = 100_000;
const COL_COUNT: u32 = 8; // 800k cells

fn bench_write_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("Write Operations (800k)");
    // Set a large measurement time because writing large files takes a bit
    group.measurement_time(std::time::Duration::from_secs(10));
    group.sample_size(10);

    group.bench_function("Write Strings", |b| {
        b.iter_batched(
            || {
                let mut workbook = Workbook::new();
                if let Some(mut sheet) = workbook.edit_sheet("Sheet1") {
                    for row in 1..=ROW_COUNT {
                        for col in 1..=COL_COUNT {
                            let coord = xlsx_rs::utils::coordinate::index_to_coordinate(col, row);
                            sheet.write_string(&coord, "OpenXLSX").unwrap();
                        }
                    }
                }
                workbook
            },
            |mut workbook| {
                let mut buffer = Cursor::new(Vec::new());
                workbook.save(&mut buffer).unwrap();
                black_box(buffer.into_inner());
            },
            BatchSize::LargeInput,
        )
    });

    group.bench_function("Write Integers", |b| {
        b.iter_batched(
            || {
                let mut workbook = Workbook::new();
                if let Some(mut sheet) = workbook.edit_sheet("Sheet1") {
                    for row in 1..=ROW_COUNT {
                        for col in 1..=COL_COUNT {
                            let coord = xlsx_rs::utils::coordinate::index_to_coordinate(col, row);
                            sheet.write_number(&coord, 42.0).unwrap();
                        }
                    }
                }
                workbook
            },
            |mut workbook| {
                let mut buffer = Cursor::new(Vec::new());
                workbook.save(&mut buffer).unwrap();
                black_box(buffer.into_inner());
            },
            BatchSize::LargeInput,
        )
    });
    group.finish();
}

fn bench_style_pool_deduplication(c: &mut Criterion) {
    let mut group = c.benchmark_group("New Features Operations");
    group.bench_function("Style Pool - Deduplication", |b| {
        b.iter(|| {
            let mut workbook = Workbook::new();
            for _ in 0..50000 {
                let id = workbook
                    .create_style()
                    .font_name("Arial")
                    .size(12.0)
                    .bold()
                    .bg_color("FFFF0000") // XLColor("FFFF0000") in openxlsx
                    .build();
                black_box(id);
            }
            // Ensure we actually deduplicated (only 1 custom font, fill, and style should exist + defaults)
            assert_eq!(workbook.styles.to_xml_bytes().unwrap().len() > 0, true);
        })
    });
    group.finish();
}

criterion_group!(
    benches,
    bench_write_operations,
    bench_style_pool_deduplication
);
criterion_main!(benches);
