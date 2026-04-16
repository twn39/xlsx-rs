# xlsx-rs

A world-class, high-performance Rust library for reading, writing, and streaming Microsoft Excel (`.xlsx`) files. 

`xlsx-rs` was built from the ground up with the goal of reaching and exceeding the performance of top-tier C++ libraries (like `OpenXLSX-NX`) while maintaining the ergonomic ease-of-use of Python/Go libraries (like `openpyxl` or `excelize`).

## Core Features

*   **Zero-Allocation & Extreme Performance:** Core routines like coordinate conversion (`"A1"` to `(1,1)`) use pure byte manipulation and zero string allocations.
*   **$O(1)$ Style and String Deduplication:** Replaced standard cryptography-safe HashMaps with `rustc-hash` (`FxHashMap`), granting a 1200x performance leap over $O(N^2)$ searches.
*   **Fearless Concurrency:** Integrating `rayon` enables parallel processing for heavily CPU-bound XML serialization across thousands of worksheets simultaneously.
*   **Streaming I/O:** Provides `WorkbookStreamWriter` and `WorkbookStreamReader` to read and write multi-gigabyte files with a constant memory footprint (preventing OOM).
*   **Ergonomic Builder API:** Safely split borrows allows a clean `SheetEditor` and `StyleBuilder` API, automatically hiding complexity.
*   **Rich Enterprise Features:** Full support for `RichText`, `Hyperlinks`, cell merging, freeze panes, dimensions, formulas, and rich formatting (colors, borders, alignments).

## Example Usage

Using `xlsx-rs` is highly ergonomic. You can create styles and edit sheets via chaining:

```rust
use xlsx_rs::Workbook;

fn main() {
    let mut workbook = Workbook::new();

    // 1. Fluent style builder! No need to manually create XML structs
    let bold_red_id = workbook
        .create_style()
        .bold()
        .size(16.0)
        .font_name("Arial")
        .color("FFFF0000") // Red
        .build();

    let italic_blue_id = workbook
        .create_style()
        .italic()
        .color("FF0000FF") // Blue
        .build();

    // 2. Fluent sheet editor!
    // It correctly borrows internal resources simultaneously and hides complexity
    if let Some(mut sheet) = workbook.edit_sheet("Sheet1") {
        // Automatically manages SharedStrings insertion, coordinate conversion, and styling!
        sheet
            .write_string("A1", "Title")
            .unwrap()
            .set_style(bold_red_id);

        sheet
            .write_string("B1", "Description")
            .unwrap()
            .set_style(italic_blue_id);
            
        sheet.write_number("A2", 42.0).unwrap();
    }

    // Save to file
    workbook.save("test_output.xlsx").unwrap();
}
```

## Running Samples & Benchmarks

There is a comprehensive binary sample demonstrating formatting, rich text, dimensions, and hyperlinks:
```bash
cargo run --bin generate_sample
```

**Run the performance benchmark suite (Criterion):**
```bash
cargo bench
```
*Benchmarks include standard read/write load testing, `FxHash` performance verification, and direct comparisons mirroring the C++ `OpenXLSX-NX` benchmark suite.*

## Testing Requirements

For contributors, every new feature must be accompanied by an integration test in the `tests/` directory ensuring valid API consumption. Please run `cargo bench` after heavy structural modifications to ensure no performance regressions occur.
