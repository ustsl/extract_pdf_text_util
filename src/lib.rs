#![allow(unsafe_op_in_unsafe_fn)]

use pyo3::{prelude::*, types::PyBytes};

pub fn extract_text(pdf_bytes: &[u8]) -> String {
    if pdf_bytes.is_empty() {
        return String::new();
    }

    match pdf_extract::extract_text_from_mem(pdf_bytes) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("Не удалось извлечь текст из PDF: {err}");
            String::new()
        }
    }
}

#[allow(unsafe_op_in_unsafe_fn)]
#[pyfunction(name = "extract_text")]
fn py_extract_text(pdf_bytes: &Bound<'_, PyBytes>) -> PyResult<String> {
    Ok(extract_text(pdf_bytes.as_bytes()))
}

#[pymodule]
fn pdf_text(_py: Python<'_>, module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(py_extract_text, module)?)?;
    Ok(())
}
