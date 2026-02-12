use pyo3::prelude::*;
use rayon::prelude::*;

#[pymodule(gil_used = false)]
mod free_threaded_example {
    use super::*;

    #[pyclass]
    struct RedEnvelope {
        amount: u32,
    }

    #[pymethods]
    impl RedEnvelope {
        #[new]
        fn new(amount: u32) -> Self {
            Self { amount }
        }

        /// 模擬紅包驗證的 CPU 密集計算
        /// 例如：驗證紅包的有效性、計算幸運值等
        fn validate_and_process(&self) -> bool {
            let mut result = 0u64;
            let iterations = 1_000_000;

            // 模擬複雜的紅包驗證邏輯
            for i in 0..iterations {
                result = result.wrapping_add(i);
                result = result.wrapping_mul(42);
                result = result.wrapping_add(self.amount as u64);
                result = result ^ (result >> 16);
                // 模擬額外的驗證步驟（如檢查幸運數字）
                if i % 1000 == 0 {
                    result = result.rotate_left(7);
                }
            }
            result % 2 == 0 && self.amount > 0
        }
    }

    #[pyfunction]
    fn process_red_envelopes_parallel() -> PyResult<Vec<bool>> {
        let valid_envelopes: Vec<bool> = Python::attach(|outer_py| {
            // 創建 100 個不同金額的紅包
            let envelopes: Vec<Py<RedEnvelope>> = (0..100)
                .map(|x| {
                    let amount = (x * 88) % 1000 + 1; // 金額 1~1000
                    Py::new(outer_py, RedEnvelope::new(amount)).unwrap()
                })
                .collect();

            outer_py.detach(|| {
                envelopes
                    .par_iter()
                    .map(|envelope| {
                        Python::attach(|inner_py: Python<'_>| {
                            envelope.borrow(inner_py).validate_and_process()
                        })
                    })
                    .collect()
            })
        });
        Ok(valid_envelopes)
    }

    #[pyfunction]
    fn get_thread_count() -> PyResult<usize> {
        Ok(rayon::current_num_threads())
    }
}
