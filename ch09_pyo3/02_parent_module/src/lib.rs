use pyo3::prelude::*;

#[pyfunction]
fn child_func() -> String {
    "Hello from the child module!".to_string()
}

#[pymodule]
fn parent_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    // 1. 直接在父模組中，建立一個新的 PyModule 物件作為子模組
    let child = PyModule::new(m.py(), "child_module")?;
    // 2. 在子模組中註冊它自己的函式
    child.add_function(wrap_pyfunction!(child_func, &child)?)?;
    // 3. 將建立好的子模組，加入到父模組中
    m.add_submodule(&child)?;
    Ok(())
}
