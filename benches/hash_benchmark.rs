use criterion::{Criterion, black_box, criterion_group, criterion_main};
use rustc_hash::FxHashMap;
use std::collections::HashMap;

fn bench_hashmaps(c: &mut Criterion) {
    let mut group = c.benchmark_group("hashmaps");

    // Generate 100,000 unique strings
    let strings: Vec<String> = (0..100_000)
        .map(|i| format!("Data_R{}_C{}", i % 1000, i / 1000))
        .collect();

    group.bench_function("std_hashmap_insert", |b| {
        b.iter(|| {
            let mut map = HashMap::new();
            for (idx, s) in strings.iter().enumerate() {
                map.insert(black_box(s.clone()), black_box(idx));
            }
            black_box(map);
        })
    });

    group.bench_function("fxhashmap_insert", |b| {
        b.iter(|| {
            let mut map = FxHashMap::default();
            for (idx, s) in strings.iter().enumerate() {
                map.insert(black_box(s.clone()), black_box(idx));
            }
            black_box(map);
        })
    });

    group.finish();
}

criterion_group!(benches, bench_hashmaps);
criterion_main!(benches);
