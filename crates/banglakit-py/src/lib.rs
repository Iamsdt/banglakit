//! `PyO3` bindings: thin wrappers only; logic lives in the core crates.

use pyo3::prelude::*;

mod normalize;

/// Native extension module `banglakit._banglakit`.
#[pymodule(name = "_banglakit")]
fn init_module(py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    let normalize = PyModule::new(py, "normalize")?;
    normalize::register(&normalize)?;
    m.add_submodule(&normalize)?;
    Ok(())
}
