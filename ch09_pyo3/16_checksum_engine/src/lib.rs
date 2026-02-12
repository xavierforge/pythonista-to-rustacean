use pyo3::prelude::*;
use pyo3::types::PyList;

#[pymodule]
mod checksum_engine {
    use super::*;

    /// 策略一：隔離計算區塊，一次性更新
    #[pyfunction]
    fn generate_checksums(py: Python<'_>, logs: &Bound<'_, PyList>) -> PyResult<Py<PyList>> {
        // 階段一：持有 GIL，將 Python list 高效轉換為 Rust Vec
        let rust_logs: Vec<String> = logs.extract()?;
        // 階段二：釋放 GIL，執行 CPU 密集型運算
        // py.detach() 會釋放 GIL，讓閉包內的程式碼在無鎖狀態下執行。
        let checksums: Vec<u64> = py.detach(|| {
            rust_logs
                .iter()
                .map(|log| calculate_checksum(log))
                .collect()
        });
        // 階段三：運算結束後，GIL 會自動重新取得。
        // 我們再次持有 GIL，將 Rust Vec 轉換回新的 Python list。
        Ok(PyList::new(py, &checksums)?.into())
    }

    fn calculate_checksum(s: &str) -> u64 {
        // 模擬一個純粹的、耗時的計算任務
        s.bytes().fold(0, |acc, byte| acc.wrapping_add(byte as u64))
    }

    /// 策略二：在無鎖區塊中，按需取得 GIL
    /// 這個函式會就地修改傳入的 destination_checksums list
    #[pyfunction]
    fn generate_checksums_in_place<'py>(
        py: Python<'py>,
        source_logs: &Bound<'py, PyList>, // 注意這裡傳入的是共享參考
        destination_checksums: &Bound<'py, PyList>,
    ) -> PyResult<()> {
        let len = source_logs.len();
        if len != destination_checksums.len() {
            // 在真實情境中，應回傳一個 Python 異常，例如 ValueError
            return Ok(());
        }
        // 將活躍的 `Bound` 物件轉換為可儲存的 `Py` 物件，以便帶入無鎖區塊
        let logs_ref = source_logs.clone().unbind();
        let checksums_ref = destination_checksums.clone().unbind();
        // 釋放 GIL，進入無鎖運算區域
        py.detach(move || -> PyResult<()> {
            for i in 0..len {
                // 運算前，透過 `attach` 重新取得 GIL，
                // 並將 `Py` 物件 `bind` 回一個暫時的 `Bound` 物件來讀取資料
                let log_entry: String =
                    Python::attach(|py| logs_ref.bind(py).get_item(i)?.extract())?;
                // 在無 GIL 狀態下，進行繁重的運算
                let checksum = calculate_checksum(&log_entry);
                // 運算後，再次取得 GIL，將結果寫回目標 list
                Python::attach(|py| checksums_ref.bind(py).set_item(i, checksum))?;
            }
            Ok(())
        })
    }
}
