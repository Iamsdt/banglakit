//! `PyO3` bindings: thin wrappers only; logic lives in the core crates.

use pyo3::prelude::*;

mod batch;
mod normalize;
mod numwords;
mod pii;
mod tokenize;
mod translit;

/// Native extension module `banglakit._banglakit`.
#[pymodule(name = "_banglakit")]
fn init_module(py: Python<'_>, m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    let modules = py.import("sys")?.getattr("modules")?;
    let normalize = PyModule::new(py, "normalize")?;
    normalize::register(&normalize)?;
    m.add_submodule(&normalize)?;
    // Submodules made in Rust are not importable by dotted path unless registered.
    modules.set_item("banglakit._banglakit.normalize", &normalize)?;
    let pii = PyModule::new(py, "pii")?;
    pii::register(&pii)?;
    m.add_submodule(&pii)?;
    modules.set_item("banglakit._banglakit.pii", &pii)?;
    let numwords = PyModule::new(py, "numwords")?;
    numwords::register(&numwords)?;
    m.add_submodule(&numwords)?;
    modules.set_item("banglakit._banglakit.numwords", &numwords)?;
    let translit = PyModule::new(py, "translit")?;
    translit::register(&translit)?;
    m.add_submodule(&translit)?;
    modules.set_item("banglakit._banglakit.translit", &translit)?;
    let tokenize = PyModule::new(py, "tokenize")?;
    tokenize::register(&tokenize)?;
    m.add_submodule(&tokenize)?;
    modules.set_item("banglakit._banglakit.tokenize", &tokenize)?;
    Ok(())
}
