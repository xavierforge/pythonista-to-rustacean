use pyo3::prelude::*;

#[pymodule]
mod static_method_example {
    use super::*;
    use pyo3::exceptions::PyValueError;
    use pyo3::types::PyType;

    // 為了讓接下來的「繼承」範例能順利運作，
    // 我們得在定義上做點微調，加上 `subclass` 和 `Clone`。
    // 關於它們的詳細設定未來會深入說明，這裡先有個印象即可。
    #[pyclass(subclass)]
    #[derive(Clone)]
    struct RedEnvelope {
        #[pyo3(get)]
        amount: u32,
    }

    #[pymethods]
    impl RedEnvelope {
        #[new]
        fn new(amount: u32) -> Self {
            Self { amount }
        }

        // 這個 #[staticmethod] 標籤，
        // 會讓 PyO3 在 Python 端把它轉換成 @staticmethod
        #[staticmethod]
        fn super_lucky() -> Self {
            // 這個函式不接收 self，代表它與任何特定的紅包物件無關
            Self { amount: 888 } // 敬祝各位讀者發大財
        }

        #[classmethod]
        fn from_blessing(cls: &Bound<'_, PyType>, blessing: &str) -> PyResult<Self> {
            let amount = match blessing {
                "發發發" => 888,
                "一路發" => 168,
                "我愛你" => 520,
                "六六大順" => 666,
                _ => return Err(PyValueError::new_err("聽不懂你的吉祥話！")),
            };

            // `cls` 參數會動態地代表呼叫此方法的 Python 類別。
            // `cls.call1` 會呼叫 Python 端的建構流程 (等同於 `cls(amount)`)
            // 接著 `.extract()` 會從那個 Python 物件中，提取出我們 Rust 函式簽名裡要求的 `Self`
            cls.call1((amount,))?.extract()
        }
    }
}
