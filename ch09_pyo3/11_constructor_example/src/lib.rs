use pyo3::prelude::*;

#[pymodule]
mod constructor_example {
    use super::*;
    use pyo3::exceptions::PyValueError;
    use pyo3::sync::PyOnceLock;

    // `Clone` trait 是必要的，因為實例在首次被存入 PyOnceLock 時需要被複製。
    #[derive(Clone)]
    #[pyclass(get_all, set_all)]
    struct RedEnvelope {
        amount: u32,
    }

    // 使用 PyOnceLock 建立一個全域、需要時才初始化資料的容器，
    // 用於安全地存放我們想要共用的「幸運紅包」單一實例。
    static LUCKY_ENVELOPE: PyOnceLock<Py<RedEnvelope>> = PyOnceLock::new();

    #[pymethods]
    impl RedEnvelope {
        #[new]
        fn new(py: Python<'_>, amount: u32) -> PyResult<Py<Self>> {
            // 模式一：參數驗證。如果金額為 0，就回傳一個 Python 的 ValueError。
            if amount == 0 {
                return Err(PyValueError::new_err("紅包金額不得為零"));
            }

            // 模式二：單例模式。如果金額為 888，則回傳共用的實例。
            if amount == 888 {
                // 嘗試取得 PyOnceLock 中的實例，如果不存在（第一次呼叫），則執行閉包來建立並存入。
                let singleton = LUCKY_ENVELOPE
                    .get_or_try_init(py, || Py::new(py, RedEnvelope { amount: 888 }))?;
                // 回傳指標的複本 (clone_ref)，使其指向同一個 Python 物件。
                return Ok(singleton.clone_ref(py));
            }

            // 預設行為：為所有其他金額建立一個全新的實例。
            Py::new(py, RedEnvelope { amount })
        }
    }
}
