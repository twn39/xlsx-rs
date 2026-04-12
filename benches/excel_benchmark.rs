use criterion::{BatchSize, Criterion, black_box, criterion_group, criterion_main};
use std::io::Cursor;
use xlsx_rs::Workbook;

fn create_large_workbook(rows: u32, cols: u32) -> Workbook {
    let mut workbook = Workbook::new();

    // Add standard style to avoid raw text defaults
    let style_id = workbook.create_style().bold().build();

    if let Some(mut sheet) = workbook.edit_sheet("Sheet1") {
        for row in 1..=rows {
            for col in 1..=cols {
                let coord = xlsx_rs::utils::coordinate::index_to_coordinate(col, row);
                // Alternate between writing numbers and styled strings
                if col % 2 == 0 {
                    sheet.write_number(&coord, (row * col) as f64).unwrap();
                } else {
                    let val = format!("Data_R{}_C{}", row, col);
                    sheet
                        .write_string(&coord, &val)
                        .unwrap()
                        .set_style(style_id);
                }
            }
        }
    }

    workbook
}

fn bench_write_large_workbook(c: &mut Criterion) {
    let mut group = c.benchmark_group("excel_write");

    // 10,000 rows x 50 columns = 500,000 cells (Medium-Large Dataset)
    group.bench_function("write_500k_cells", |b| {
        b.iter_batched(
            || create_large_workbook(10000, 50),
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

fn bench_read_large_workbook(c: &mut Criterion) {
    // First, generate the large workbook byte buffer to read from
    let mut workbook = create_large_workbook(10000, 50);
    let mut buffer = Cursor::new(Vec::new());
    workbook.save(&mut buffer).unwrap();
    let data = buffer.into_inner();

    let mut group = c.benchmark_group("excel_read");

    // Test parsing the 500k cells back into memory
    group.bench_function("read_500k_cells", |b| {
        b.iter(|| {
            let cursor = Cursor::new(data.clone()); // Clone bytes to prevent corruption
            let parsed_wb = Workbook::from_reader(cursor).unwrap();
            black_box(parsed_wb);
        })
    });
    group.finish();
}

fn bench_coordinate_conversion(c: &mut Criterion) {
    let mut group = c.benchmark_group("coordinates");

    group.bench_function("index_to_coord", |b| {
        b.iter(|| {
            for row in 1..=1000 {
                for col in 1..=100 {
                    black_box(xlsx_rs::utils::coordinate::index_to_coordinate(col, row));
                }
            }
        })
    });

    group.bench_function("coord_to_index", |b| {
        // Pre-generate 10000 strings to test parse speed rather than string allocation speed
        let coords: Vec<String> = (1..=1000)
            .flat_map(|r| {
                (1..=100).map(move |c| xlsx_rs::utils::coordinate::index_to_coordinate(c, r))
            })
            .collect();

        b.iter(|| {
            for coord in &coords {
                black_box(xlsx_rs::utils::coordinate::coordinate_to_index(coord).unwrap());
            }
        })
    });

    group.finish();
}

criterion_group!(
    name = benches;
    config = Criterion::default().sample_size(10); // Reduce sample size as these take a while
    targets = bench_write_large_workbook, bench_read_large_workbook, bench_coordinate_conversion
);
criterion_main!(benches);
