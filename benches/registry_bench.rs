//! Benchmarks for `WebViewRegistry`.
//!
//! Run with `vx cargo bench --locked --bench registry_bench`.

use std::hint::black_box;

use auroraview_mcp::{WebViewConfig, WebViewId, WebViewRegistry};
use criterion::{criterion_group, criterion_main, BatchSize, BenchmarkId, Criterion, Throughput};

fn registry_with_view(size: usize) -> (WebViewRegistry, WebViewId) {
    let registry = WebViewRegistry::new();
    let config = WebViewConfig::default();
    let id = registry.register(&config);
    for _ in 1..size {
        let _ = registry.register(&config);
    }
    (registry, id)
}

fn bench_register(c: &mut Criterion) {
    let mut group = c.benchmark_group("registry_register");
    let config = WebViewConfig::default();

    for (name, size) in [("single", 1), ("batch_10", 10), ("batch_100", 100)] {
        group.throughput(Throughput::Elements(size));
        group.bench_function(name, |b| {
            b.iter(|| {
                let registry = WebViewRegistry::new();
                for _ in 0..size {
                    black_box(registry.register(&config));
                }
            })
        });
    }

    group.finish();
}

fn bench_get(c: &mut Criterion) {
    let mut group = c.benchmark_group("registry_get");
    group.throughput(Throughput::Elements(1));

    for size in [1, 10, 100, 1000] {
        let (registry, id) = registry_with_view(size);
        group.bench_with_input(BenchmarkId::new("size", size), &id, |b, id| {
            b.iter(|| black_box(registry.get(id)))
        });
    }

    group.finish();
}

fn bench_update_url(c: &mut Criterion) {
    let mut group = c.benchmark_group("registry_update_url");
    group.throughput(Throughput::Elements(1));

    for size in [1, 10, 100] {
        let (registry, id) = registry_with_view(size);
        group.bench_with_input(BenchmarkId::new("size", size), &id, |b, id| {
            b.iter(|| black_box(registry.update_url(id, "https://example.com")))
        });
    }

    group.finish();
}

fn bench_remove(c: &mut Criterion) {
    let mut group = c.benchmark_group("registry_remove");
    group.throughput(Throughput::Elements(1));

    for size in [1, 10, 100] {
        group.bench_with_input(BenchmarkId::new("prepare_size", size), &size, |b, &size| {
            b.iter_batched_ref(
                || registry_with_view(size),
                |(registry, id)| black_box(registry.remove(id)),
                BatchSize::LargeInput,
            )
        });
    }

    group.finish();
}

fn bench_list(c: &mut Criterion) {
    let mut group = c.benchmark_group("registry_list");
    let empty = WebViewRegistry::new();
    group.bench_with_input(BenchmarkId::new("size", 0), &empty, |b, registry| {
        b.iter(|| black_box(registry.list()))
    });

    for size in [1, 10, 100, 1000] {
        let (registry, _) = registry_with_view(size);
        group.throughput(Throughput::Elements(size as u64));
        group.bench_with_input(BenchmarkId::new("size", size), &registry, |b, registry| {
            b.iter(|| black_box(registry.list()))
        });
    }

    group.finish();
}

criterion_group!(
    benches,
    bench_register,
    bench_get,
    bench_update_url,
    bench_remove,
    bench_list,
);
criterion_main!(benches);
