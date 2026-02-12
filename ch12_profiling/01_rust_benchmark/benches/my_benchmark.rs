use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};

// 假設這是我們想要測試的函數
fn fibonacci(n: u64) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        n => fibonacci(n - 1) + fibonacci(n - 2),
    }
}

// 這是一個 criterion 的 benchmark 函數
fn criterion_benchmark(c: &mut Criterion) {
    // 我們可以建立一個 benchmark 群組
    let mut group = c.benchmark_group("Fibonacci");

    // 針對不同的輸入值進行測試
    group.bench_function("Fibonacci 20", |b| {
        // b.iter 會多次執行內部的閉包
        // black_box() 是一個技巧，用來防止編譯器
        // 對我們的測試程式碼進行過度的優化 (例如把結果快取起來)
        b.iter(|| fibonacci(black_box(20)))
    });

    group.bench_function("Fibonacci 10", |b| b.iter(|| fibonacci(black_box(10))));

    group.finish();
}

// 透過這兩個巨集，將 benchmark 函數註冊到 criterion 的
// 測試啟動器中
criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
