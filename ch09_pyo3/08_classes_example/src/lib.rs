use pyo3::prelude::*;

#[pymodule]
mod classes_example {
    use super::*;

    // 不需要任何手動註冊程式碼，
    // PyO3 會自動找到並註冊這個 RedEnvelope 類別。
    #[pyclass]
    struct RedEnvelope {
        amount: u32,
    }
}
