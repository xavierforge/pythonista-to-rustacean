// 宣告 `data_prep` 模組，編譯器會尋找 `src/data_prep.rs`
mod data_prep;

use crate::data_prep::NormalizationParams; // `NormalizationParams` 本身是公開的，可以 `use`
// 我們可以 `use` Enum 本身...
use crate::data_prep::ImputationStrategy;

// 假設這是 Crate 的主要進入點，用來執行分析
pub fn run_analysis_pipeline(raw_data: &Vec<f64>) -> Vec<f64> {
    println!("Pipeline starting...");
    data_prep::log_processing_step("lib", "Pipeline starting...");
    // 1. 呼叫公開的 `impute_missing_values` 函式
    // 編譯成功！
    // `impute_missing_values` 被標記為 `pub`，
    // 因此 `lib.rs` ( 其父模組) 可以存取它。
    let cleaned_data = data_prep::impute_missing_values(raw_data);
    // 2. 嘗試直接呼叫內部的 `calculate_mean` 函式
    // 編譯失敗！
    // `calculate_mean` 是 `data_prep` 模組的私有項目
    // let mean = data_prep::calculate_mean(raw_data);
    data_prep::log_processing_step("lib", "Pipeline finished.");
    println!("Pipeline finished.");
    cleaned_data
}

fn try_create_params() {
    let sample_data = vec![1.0, 2.0];
    // 1. 透過公開的建構子 `new`
    // 編譯成功！
    let params = NormalizationParams::new("age".to_string(), &sample_data);
    // 2. 存取公開欄位
    // 編譯成功！ `feature_name` 欄位是 `pub`
    println!("Feature: {}", params.feature_name);
    // 3. 嘗試存取私有欄位
    // 編譯失敗！ `mean` 欄位是私有的
    // println!("Mean: {}", params.mean);
    // 4. 嘗試直接存取欄位 (Struct Literal 語法)
    // 編譯失敗！
    // 因為 `mean` 和 `std_dev` 欄位是私有的
    // let manual_params = NormalizationParams {
    // feature_name: "age".to_string(),
    // mean: 10.0,
    // std_dev: 3.0,
    // };
}

fn select_strategy() {
    // ... 也可以直接存取它所有的變體
    // 這在 struct 上是行不通的，但在 enum 上完全合法
    let strategy = ImputationStrategy::Median;
    // 我們可以輕鬆地在 match 中使用它們
    match strategy {
        ImputationStrategy::Mean => println!("Using Mean"),
        ImputationStrategy::Median => println!("Using Median"),
        ImputationStrategy::Mode => println!("Using Mode"),
    }
}
