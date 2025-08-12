use bplustree::BPlusTreeMap;
use criterion::{BenchmarkId, Criterion, black_box, criterion_group, criterion_main, BatchSize};
use rand::prelude::*;
use std::collections::BTreeMap;

const TREE_SIZES: &[usize] = &[100, 10000, 1000000];
const LARGE_TREE_SIZES: &[usize] = &[1000000, 10000000];
const CAPACITIES: &[usize] = &[4, 8, 16, 32, 64, 128, 256];
const DEFAULT_CAPACITY: usize = 256;
const SEED: u64 = 42;

// Simple test to verify everything compiles and runs
fn bench_simple_test(c: &mut Criterion) {
    c.bench_function("simple_test", |b| {
        b.iter(|| {
            let mut btree = BTreeMap::new();
            let mut bplus = BPlusTreeMap::new(DEFAULT_CAPACITY).unwrap();

            for i in 0..100 {
                btree.insert(i, i * 2);
                bplus.insert(i, i * 2);
            }
            
            for i in 0..100 {
                black_box(btree.get(&i));
                black_box(bplus.get(&i));
            }
        });
    });
}

// Test range queries with different capacities
fn bench_range_capacity_test(c: &mut Criterion) {
    let mut group = c.benchmark_group("range_capacity_test");
    let size = 10000;
    
    for &capacity in &[16, 64, 256] {
        // Pre-populate tree
        let mut bplus = BPlusTreeMap::new(capacity).unwrap();
        for i in 0..size {
            bplus.insert(i, i * 2);
        }
        
        group.bench_with_input(
            BenchmarkId::new("BPlusTreeMap", capacity),
            &capacity,
            |b, _| {
                b.iter(|| {
                    let mut count = 0;
                    for (key, value) in bplus.items_range(Some(&black_box(1000)), Some(&black_box(1100))) {
                        black_box((key, value));
                        count += 1;
                    }
                    count
                });
            },
        );
    }
    
    // Compare with BTreeMap
    let mut btree = BTreeMap::new();
    for i in 0..size {
        btree.insert(i, i * 2);
    }
    
    group.bench_function("BTreeMap", |b| {
        b.iter(|| {
            let mut count = 0;
            for (key, value) in btree.range(black_box(1000)..black_box(1100)) {
                black_box((key, value));
                count += 1;
            }
            count
        });
    });
    
    group.finish();
}

fn bench_insert_performance(c: &mut Criterion) {
    let mut group = c.benchmark_group("insert_performance");
    
    for &size in TREE_SIZES {
        // Sequential insertion
        group.bench_with_input(
            BenchmarkId::new("BTreeMap_sequential", size),
            &size,
            |b, &size| {
                b.iter(|| {
                    let mut map = BTreeMap::new();
                    for i in 0..size {
                        map.insert(black_box(i), black_box(i * 2));
                    }
                    map
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("BPlusTreeMap_sequential", size),
            &size,
            |b, &size| {
                b.iter(|| {
                    let mut map = BPlusTreeMap::new(DEFAULT_CAPACITY).unwrap();
                    for i in 0..size {
                        map.insert(black_box(i), black_box(i * 2));
                    }
                    map
                });
            },
        );

        // Random insertion
        let mut rng = StdRng::seed_from_u64(SEED);
        let random_data: Vec<(i32, i32)> = (0..size)
            .map(|_| (rng.gen_range(0..(size * 10) as i32), rng.gen_range(0..1000)))
            .collect();

        group.bench_with_input(
            BenchmarkId::new("BTreeMap_random", size),
            &random_data,
            |b, data| {
                b.iter(|| {
                    let mut map = BTreeMap::new();
                    for &(key, value) in data {
                        map.insert(black_box(key), black_box(value));
                    }
                    map
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("BPlusTreeMap_random", size),
            &random_data,
            |b, data| {
                b.iter(|| {
                    let mut map = BPlusTreeMap::new(DEFAULT_CAPACITY).unwrap();
                    for &(key, value) in data {
                        map.insert(black_box(key), black_box(value));
                    }
                    map
                });
            },
        );
    }
    
    group.finish();
}

fn bench_lookup_performance(c: &mut Criterion) {
    let mut group = c.benchmark_group("lookup_performance");
    
    for &size in TREE_SIZES {
        // Pre-populate both data structures
        let mut btree = BTreeMap::new();
        let mut bplus = BPlusTreeMap::new(DEFAULT_CAPACITY).unwrap();

        for i in 0..size {
            btree.insert(i, i * 2);
            bplus.insert(i, i * 2);
        }
        
        // Generate lookup keys (mix of existing and non-existing)
        let mut rng = StdRng::seed_from_u64(SEED);
        let lookup_keys: Vec<i32> = (0..1000)
            .map(|_| rng.gen_range(0..(size * 2) as i32)) // Some keys won't exist
            .collect();

        group.bench_with_input(
            BenchmarkId::new("BTreeMap", size),
            &lookup_keys,
            |b, keys| {
                b.iter(|| {
                    for &key in keys {
                        black_box(btree.get(&black_box(key as usize)));
                    }
                });
            },
        );
        
        group.bench_with_input(
            BenchmarkId::new("BPlusTreeMap", size),
            &lookup_keys,
            |b, keys| {
                b.iter(|| {
                    for &key in keys {
                        black_box(bplus.get(&black_box(key as usize)));
                    }
                });
            },
        );
    }
    
    group.finish();
}

fn bench_delete_performance(c: &mut Criterion) {
    let mut group = c.benchmark_group("delete_performance");
    
    for &size in TREE_SIZES {
        // Sequential deletion
        group.bench_with_input(
            BenchmarkId::new("BTreeMap_sequential", size),
            &size,
            |b, &size| {
                b.iter_batched(
                    || {
                        let mut map = BTreeMap::new();
                        for i in 0..size {
                            map.insert(i, i * 2);
                        }
                        map
                    },
                    |mut map| {
                        for i in 0..size {
                            black_box(map.remove(&black_box(i)));
                        }
                    },
                    BatchSize::SmallInput,
                );
            },
        );
        
        group.bench_with_input(
            BenchmarkId::new("BPlusTreeMap_sequential", size),
            &size,
            |b, &size| {
                b.iter_batched(
                    || {
                        let mut map = BPlusTreeMap::new(DEFAULT_CAPACITY).unwrap();
                        for i in 0..size {
                            map.insert(i, i * 2);
                        }
                        map
                    },
                    |mut map| {
                        for i in 0..size {
                            black_box(map.remove(&black_box(i)));
                        }
                    },
                    BatchSize::SmallInput,
                );
            },
        );
        
        // Random deletion
        let mut rng = StdRng::seed_from_u64(SEED);
        let mut delete_keys: Vec<i32> = (0..size).map(|i| i as i32).collect();
        delete_keys.shuffle(&mut rng);
        
        group.bench_with_input(
            BenchmarkId::new("BTreeMap_random", size),
            &delete_keys,
            |b, keys| {
                b.iter_batched(
                    || {
                        let mut map = BTreeMap::new();
                        for i in 0..size {
                            map.insert(i, i * 2);
                        }
                        map
                    },
                    |mut map| {
                        for &key in keys {
                            black_box(map.remove(&black_box(key as usize)));
                        }
                    },
                    BatchSize::SmallInput,
                );
            },
        );
        
        group.bench_with_input(
            BenchmarkId::new("BPlusTreeMap_random", size),
            &delete_keys,
            |b, keys| {
                b.iter_batched(
                    || {
                        let mut map = BPlusTreeMap::new(DEFAULT_CAPACITY).unwrap();
                        for i in 0..size {
                            map.insert(i, i * 2);
                        }
                        map
                    },
                    |mut map| {
                        for &key in keys {
                            black_box(map.remove(&black_box(key as usize)));
                        }
                    },
                    BatchSize::SmallInput,
                );
            },
        );
    }
    
    group.finish();
}

fn bench_range_query_performance(c: &mut Criterion) {
    let mut group = c.benchmark_group("range_query_performance");
    
    let size = 1000000; // Large dataset for range queries

    // Pre-populate both data structures
    let mut btree = BTreeMap::new();
    let mut bplus = BPlusTreeMap::new(DEFAULT_CAPACITY).unwrap();

    for i in 0..size {
        btree.insert(i, i * 2);
        bplus.insert(i, i * 2);
    }
    
    // Test various range sizes
    for &range_size in &[10, 100, 1000, 10000] {
        let start = size / 2 - range_size / 2;
        let end = start + range_size;
        
        group.bench_with_input(
            BenchmarkId::new("BTreeMap", range_size),
            &range_size,
            |b, _| {
                b.iter(|| {
                    let mut count = 0;
                    for (key, value) in btree.range(black_box(start)..black_box(end)) {
                        black_box((key, value));
                        count += 1;
                    }
                    count
                });
            },
        );
        
        group.bench_with_input(
            BenchmarkId::new("BPlusTreeMap", range_size),
            &range_size,
            |b, _| {
                b.iter(|| {
                    let mut count = 0;
                    for (key, value) in bplus.items_range(Some(&black_box(start)), Some(&black_box(end))) {
                        black_box((key, value));
                        count += 1;
                    }
                    count
                });
            },
        );
    }
    
    // Test unbounded ranges
    group.bench_function("BTreeMap_full_iteration", |b| {
        b.iter(|| {
            let mut count = 0;
            for (key, value) in btree.iter() {
                black_box((key, value));
                count += 1;
            }
            count
        });
    });
    
    group.bench_function("BPlusTreeMap_full_iteration", |b| {
        b.iter(|| {
            let mut count = 0;
            for (key, value) in bplus.items() {
                black_box((key, value));
                count += 1;
            }
            count
        });
    });
    
    group.finish();
}

fn bench_mixed_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("mixed_operations");
    
    for &size in &[1000, 100000] {
        // Generate realistic mixed workload
        let mut rng = StdRng::seed_from_u64(SEED);
        let operations: Vec<(u8, i32, i32)> = (0..size)
            .map(|_| {
                let op = match rng.gen_range(0..20) {
                    0..=8 => 0,   // 45% insert
                    9..=14 => 1,  // 30% lookup
                    15..=17 => 2, // 15% delete
                    18 => 3,      // 5% range query
                    19 => 4,      // 5% additional delete
                    _ => unreachable!(),
                };
                let key = rng.gen_range(0..size * 2);
                let value = rng.gen_range(0..1000);
                (op, key, value)
            })
            .collect();

        group.bench_with_input(
            BenchmarkId::new("BTreeMap", size),
            &operations,
            |b, ops| {
                b.iter_batched(
                    || BTreeMap::new(),
                    |mut map| {
                        for &(op, key, value) in ops {
                            match op {
                                0 => { map.insert(black_box(key), black_box(value)); }
                                1 => { black_box(map.get(&black_box(key))); }
                                2 => { black_box(map.remove(&black_box(key))); }
                                3 => {
                                    // Small range query
                                    let start = key;
                                    let end = key + 10;
                                    for (k, v) in map.range(start..end) {
                                        black_box((k, v));
                                    }
                                }
                                4 => { black_box(map.remove(&black_box(key))); }
                                _ => unreachable!(),
                            }
                        }
                    },
                    BatchSize::SmallInput,
                );
            },
        );
        
        group.bench_with_input(
            BenchmarkId::new("BPlusTreeMap", size),
            &operations,
            |b, ops| {
                b.iter_batched(
                    || BPlusTreeMap::new(DEFAULT_CAPACITY).unwrap(),
                    |mut map| {
                        for &(op, key, value) in ops {
                            match op {
                                0 => { map.insert(black_box(key), black_box(value)); }
                                1 => { black_box(map.get(&black_box(key))); }
                                2 => { black_box(map.remove(&black_box(key))); }
                                3 => {
                                    // Small range query
                                    let start = key;
                                    let end = key + 10;
                                    for (k, v) in map.items_range(Some(&start), Some(&end)) {
                                        black_box((k, v));
                                    }
                                }
                                4 => { black_box(map.remove(&black_box(key))); }
                                _ => unreachable!(),
                            }
                        }
                    },
                    BatchSize::SmallInput,
                );
            },
        );
    }
    
    group.finish();
}

fn bench_capacity_optimization(c: &mut Criterion) {
    let mut group = c.benchmark_group("capacity_optimization");
    
    let size = 10000;
    
    // Test different capacities for BPlusTreeMap
    for &capacity in CAPACITIES {
        group.bench_with_input(
            BenchmarkId::new("insert", capacity),
            &capacity,
            |b, &capacity| {
                b.iter(|| {
                    let mut map = BPlusTreeMap::new(capacity).unwrap();
                    for i in 0..size {
                        map.insert(black_box(i), black_box(i * 2));
                    }
                    map
                });
            },
        );
    }
    
    // Pre-populate trees with different capacities for lookup tests
    let trees: Vec<_> = CAPACITIES
        .iter()
        .map(|&capacity| {
            let mut map = BPlusTreeMap::new(capacity).unwrap();
            for i in 0..size {
                map.insert(i, i * 2);
            }
            (capacity, map)
        })
        .collect();
    
    let mut rng = StdRng::seed_from_u64(SEED);
    let lookup_keys: Vec<i32> = (0..1000).map(|_| rng.gen_range(0..size as i32)).collect();
    
    for (capacity, tree) in &trees {
        group.bench_with_input(
            BenchmarkId::new("lookup", capacity),
            &capacity,
            |b, _| {
                b.iter(|| {
                    for &key in &lookup_keys {
                        black_box(tree.get(&black_box(key as usize)));
                    }
                });
            },
        );
    }
    
    group.finish();
}

// Benchmark very large trees
fn bench_large_tree_performance(c: &mut Criterion) {
    let mut group = c.benchmark_group("large_tree_performance");
    group.sample_size(10); // Reduce sample size for large benchmarks
    
    for &size in LARGE_TREE_SIZES {
        if size > 5000000 { continue; } // Skip extremely large sizes for now
        
        // Insert performance
        group.bench_with_input(
            BenchmarkId::new("BTreeMap_insert", size),
            &size,
            |b, &size| {
                b.iter(|| {
                    let mut map = BTreeMap::new();
                    for i in 0..size {
                        map.insert(black_box(i), black_box(i * 2));
                    }
                    map
                });
            },
        );
        
        group.bench_with_input(
            BenchmarkId::new("BPlusTreeMap_insert", size),
            &size,
            |b, &size| {
                b.iter(|| {
                    let mut map = BPlusTreeMap::new(DEFAULT_CAPACITY).unwrap();
                    for i in 0..size {
                        map.insert(black_box(i), black_box(i * 2));
                    }
                    map
                });
            },
        );
        
        // Pre-populate for lookup tests
        let mut btree = BTreeMap::new();
        let mut bplus = BPlusTreeMap::new(DEFAULT_CAPACITY).unwrap();
        
        for i in 0..size {
            btree.insert(i, i * 2);
            bplus.insert(i, i * 2);
        }
        
        // Generate lookup keys
        let mut rng = StdRng::seed_from_u64(SEED);
        let lookup_keys: Vec<usize> = (0..1000).map(|_| rng.gen_range(0..size)).collect();
        
        // Lookup performance
        group.bench_with_input(
            BenchmarkId::new("BTreeMap_lookup", size),
            &lookup_keys,
            |b, keys| {
                b.iter(|| {
                    for &key in keys {
                        black_box(btree.get(&black_box(key)));
                    }
                });
            },
        );
        
        group.bench_with_input(
            BenchmarkId::new("BPlusTreeMap_lookup", size),
            &lookup_keys,
            |b, keys| {
                b.iter(|| {
                    for &key in keys {
                        black_box(bplus.get(&black_box(key)));
                    }
                });
            },
        );
        
        // Range query performance
        let start = size / 2;
        let end = start + 1000;
        
        group.bench_with_input(
            BenchmarkId::new("BTreeMap_range", size),
            &size,
            |b, _| {
                b.iter(|| {
                    let mut count = 0;
                    for (key, value) in btree.range(black_box(start)..black_box(end)) {
                        black_box((key, value));
                        count += 1;
                    }
                    count
                });
            },
        );
        
        group.bench_with_input(
            BenchmarkId::new("BPlusTreeMap_range", size),
            &size,
            |b, _| {
                b.iter(|| {
                    let mut count = 0;
                    for (key, value) in bplus.items_range(Some(&black_box(start)), Some(&black_box(end))) {
                        black_box((key, value));
                        count += 1;
                    }
                    count
                });
            },
        );
        
        // Delete performance for large trees
        if size >= 1000000 {
            // Test deletion of 10% of elements
            let delete_count = size / 10;
            let delete_keys: Vec<usize> = (0..delete_count).map(|i| i * 10).collect();
            
            group.bench_with_input(
                BenchmarkId::new("BTreeMap_delete", size),
                &delete_keys,
                |b, keys| {
                    b.iter_batched(
                        || {
                            let mut map = BTreeMap::new();
                            for i in 0..size {
                                map.insert(i, i * 2);
                            }
                            map
                        },
                        |mut map| {
                            for &key in keys {
                                black_box(map.remove(&black_box(key)));
                            }
                        },
                        BatchSize::SmallInput,
                    );
                },
            );
            
            group.bench_with_input(
                BenchmarkId::new("BPlusTreeMap_delete", size),
                &delete_keys,
                |b, keys| {
                    b.iter_batched(
                        || {
                            let mut map = BPlusTreeMap::new(DEFAULT_CAPACITY).unwrap();
                            for i in 0..size {
                                map.insert(i, i * 2);
                            }
                            map
                        },
                        |mut map| {
                            for &key in keys {
                                black_box(map.remove(&black_box(key)));
                            }
                        },
                        BatchSize::SmallInput,
                    );
                },
            );
        }
    }
    
    group.finish();
}

criterion_group!(
    benches,
    bench_simple_test,
    bench_range_capacity_test,
    bench_insert_performance,
    bench_lookup_performance,
    bench_delete_performance,
    bench_range_query_performance,
    bench_mixed_operations,
    bench_capacity_optimization,
    bench_large_tree_performance
);
criterion_main!(benches);
