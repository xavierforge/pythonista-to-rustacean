use pyo3::prelude::*;

// 這是一個在模組外部定義的輔助函式
#[pyfunction]
fn normalize_vector(v: Vec<f64>) -> Vec<f64> {
    let sum: f64 = v.iter().sum();
    if sum == 0.0 {
        return v;
    }
    v.into_iter().map(|x| x / sum).collect()
}

#[pymodule]
mod data_utils {
    use super::*;

    // 透過 #[pymodule_export] 將外部函式匯入，成為模組的一部分
    #[pymodule_export]
    use super::normalize_vector;

    // 直接在模組內定義的 #[pyfunction] 會自動被加入
    #[pyfunction]
    fn calculate_mean(data: Vec<f64>) -> f64 {
        let sum: f64 = data.iter().sum();
        sum / data.len() as f64
    }

    // 在模組內定義的 #[pyclass] 也會自動被加入
    #[pyclass]
    struct DataPoint {
        #[pyo3(get)]
        id: String,
        #[pyo3(get)]
        value: f64,
    }

    // 巢狀的子模組也同樣適用
    #[pymodule]
    mod stats {
        use super::*;
        #[pyfunction]
        fn calculate_variance(data: Vec<f64>) -> f64 {
            let mean = calculate_mean(data.clone()); // 借用父模組的函式
            let n = data.len() as f64;
            data.iter().map(|val| (val - mean).powi(2)).sum::<f64>() / n
        }
    }
}
