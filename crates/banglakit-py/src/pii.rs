//! Bindings for `banglakit_pii`: argument conversion, error mapping and GIL
//! release only. Kind, confidence and style strings are parsed by the Rust crate.

use std::borrow::Cow;

use banglakit_pii as bp;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyString;

use crate::batch::{map_items, parse_threads, pool_for};

fn value_error(e: &bp::Error) -> PyErr {
    PyValueError::new_err(e.to_string())
}

/// Builds a Rust scanner from the Python arguments.
fn build(locale: &str, kinds: Option<Vec<String>>, min_confidence: &str) -> PyResult<bp::Scanner> {
    let locale: bp::Locale = locale.parse().map_err(|e| value_error(&e))?;
    let mut config = bp::Config::default();
    config.min_confidence = min_confidence.parse().map_err(|e| value_error(&e))?;
    if let Some(kinds) = kinds {
        let parsed = kinds
            .iter()
            .map(|k| k.parse::<bp::PiiKind>())
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| value_error(&e))?;
        config.kinds = Some(parsed);
    }
    Ok(bp::Scanner::new(locale, config))
}

fn parse_style(style: &str) -> PyResult<bp::Redaction> {
    style.parse().map_err(|e| value_error(&e))
}

/// One identifier found in a text. `start`/`end` index the Python string
/// (code points); `byte_start`/`byte_end` index its UTF-8 encoding.
#[pyclass(
    name = "Detection",
    module = "banglakit.pii",
    frozen,
    eq,
    hash,
    get_all
)]
#[derive(PartialEq, Eq, Hash)]
struct PyDetection {
    kind: String,
    confidence: &'static str,
    start: usize,
    end: usize,
    byte_start: usize,
    byte_end: usize,
    text: String,
}

impl From<bp::Detection> for PyDetection {
    fn from(d: bp::Detection) -> Self {
        Self {
            kind: d.kind.to_string(),
            confidence: d.confidence.as_str(),
            start: d.char_start,
            end: d.char_end,
            byte_start: d.start,
            byte_end: d.end,
            text: d.text,
        }
    }
}

#[pymethods]
impl PyDetection {
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        let text = PyString::new(py, &self.text).repr()?;
        Ok(format!(
            "Detection(kind='{}', confidence='{}', start={}, end={}, byte_start={}, byte_end={}, text={})",
            self.kind,
            self.confidence,
            self.start,
            self.end,
            self.byte_start,
            self.byte_end,
            text.to_cow()?
        ))
    }
}

fn scan_one(py: Python<'_>, s: &bp::Scanner, text: &str) -> Vec<PyDetection> {
    py.detach(|| s.scan(text))
        .into_iter()
        .map(PyDetection::from)
        .collect()
}

fn scan_many(
    py: Python<'_>,
    s: &bp::Scanner,
    texts: &[String],
    threads: Option<&Bound<'_, PyAny>>,
) -> PyResult<Vec<Vec<PyDetection>>> {
    let threads = parse_threads(threads)?;
    let pool = pool_for(threads, texts.len())?;
    let found = py.detach(|| map_items(texts, threads, pool.as_deref(), |t| s.scan(t)));
    Ok(found
        .into_iter()
        .map(|v| v.into_iter().map(PyDetection::from).collect())
        .collect())
}

/// Redacts one text; returns the input object itself when nothing changed.
fn redact_one<'py>(
    py: Python<'py>,
    s: &bp::Scanner,
    text: &Bound<'py, PyString>,
    style: &str,
) -> PyResult<Bound<'py, PyString>> {
    let style = parse_style(style)?;
    let cow = text.to_cow()?;
    let out = py.detach(|| match s.redact(&cow, &style) {
        Cow::Borrowed(_) => None,
        Cow::Owned(changed) => Some(changed),
    });
    match out {
        None if text.is_exact_instance_of::<PyString>() => Ok(text.clone()),
        None => Ok(PyString::new(py, &cow)),
        Some(changed) => Ok(PyString::new(py, &changed)),
    }
}

fn redact_many(
    py: Python<'_>,
    s: &bp::Scanner,
    texts: &[String],
    style: &str,
    threads: Option<&Bound<'_, PyAny>>,
) -> PyResult<Vec<String>> {
    let style = parse_style(style)?;
    let threads = parse_threads(threads)?;
    let pool = pool_for(threads, texts.len())?;
    Ok(py.detach(|| {
        map_items(texts, threads, pool.as_deref(), |t| {
            s.redact(t, &style).into_owned()
        })
    }))
}

/// Finds personal identifiers (bn-BD and bn-IN) in text. Thread-safe.
#[pyclass(name = "Scanner", module = "banglakit.pii", frozen)]
struct PyScanner {
    inner: bp::Scanner,
}

#[pymethods]
impl PyScanner {
    #[new]
    #[pyo3(signature = (*, locale = "bn-BD", kinds = None, min_confidence = "low"))]
    fn new(locale: &str, kinds: Option<Vec<String>>, min_confidence: &str) -> PyResult<Self> {
        Ok(Self {
            inner: build(locale, kinds, min_confidence)?,
        })
    }

    /// Finds identifiers in `text`, sorted by position.
    fn scan(&self, py: Python<'_>, text: &str) -> Vec<PyDetection> {
        scan_one(py, &self.inner, text)
    }

    /// Scans every text (in parallel for large batches); order is preserved.
    #[pyo3(signature = (texts, threads = None))]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "PyO3 extracts arguments as owned values"
    )]
    fn scan_batch(
        &self,
        py: Python<'_>,
        texts: Vec<String>,
        threads: Option<Bound<'_, PyAny>>,
    ) -> PyResult<Vec<Vec<PyDetection>>> {
        scan_many(py, &self.inner, &texts, threads.as_ref())
    }

    /// Replaces every identifier this scanner finds.
    #[pyo3(signature = (text, *, style = "label"))]
    fn redact<'py>(
        &self,
        py: Python<'py>,
        text: &Bound<'py, PyString>,
        style: &str,
    ) -> PyResult<Bound<'py, PyString>> {
        redact_one(py, &self.inner, text, style)
    }

    /// Redacts every text (in parallel for large batches); order is preserved.
    #[pyo3(signature = (texts, *, style = "label", threads = None))]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "PyO3 extracts arguments as owned values"
    )]
    fn redact_batch(
        &self,
        py: Python<'_>,
        texts: Vec<String>,
        style: &str,
        threads: Option<Bound<'_, PyAny>>,
    ) -> PyResult<Vec<String>> {
        redact_many(py, &self.inner, &texts, style, threads.as_ref())
    }

    /// The detectors this scanner runs, as `(kind, description)`.
    fn detectors(&self) -> Vec<(String, &'static str)> {
        self.inner
            .detectors()
            .into_iter()
            .map(|(k, d)| (k.to_string(), d))
            .collect()
    }

    /// Canonical locale tag (`"bn-BD"` or `"bn-IN"`).
    #[getter]
    fn locale(&self) -> &'static str {
        self.inner.locale().as_str()
    }

    /// Detections below this confidence are dropped.
    #[getter]
    fn min_confidence(&self) -> &'static str {
        self.inner.min_confidence().as_str()
    }

    fn __repr__(&self) -> String {
        let kinds: Vec<String> = self
            .inner
            .detectors()
            .into_iter()
            .map(|(k, _)| format!("'{k}'"))
            .collect();
        format!(
            "Scanner(locale='{}', kinds=[{}], min_confidence='{}')",
            self.inner.locale(),
            kinds.join(", "),
            self.inner.min_confidence()
        )
    }
}

/// Finds identifiers in `text`.
#[pyfunction]
#[pyo3(signature = (text, *, locale = "bn-BD", kinds = None, min_confidence = "low"))]
fn scan(
    py: Python<'_>,
    text: &str,
    locale: &str,
    kinds: Option<Vec<String>>,
    min_confidence: &str,
) -> PyResult<Vec<PyDetection>> {
    let s = build(locale, kinds, min_confidence)?;
    Ok(scan_one(py, &s, text))
}

/// Scans every text; order is preserved.
#[pyfunction]
#[pyo3(signature = (texts, *, locale = "bn-BD", kinds = None, min_confidence = "low", threads = None))]
#[expect(
    clippy::needless_pass_by_value,
    reason = "PyO3 extracts arguments as owned values"
)]
fn scan_batch(
    py: Python<'_>,
    texts: Vec<String>,
    locale: &str,
    kinds: Option<Vec<String>>,
    min_confidence: &str,
    threads: Option<Bound<'_, PyAny>>,
) -> PyResult<Vec<Vec<PyDetection>>> {
    let s = build(locale, kinds, min_confidence)?;
    scan_many(py, &s, &texts, threads.as_ref())
}

/// Replaces identifiers in `text`.
#[pyfunction]
#[pyo3(signature = (text, *, locale = "bn-BD", kinds = None, min_confidence = "medium", style = "label"))]
fn redact<'py>(
    py: Python<'py>,
    text: &Bound<'py, PyString>,
    locale: &str,
    kinds: Option<Vec<String>>,
    min_confidence: &str,
    style: &str,
) -> PyResult<Bound<'py, PyString>> {
    let s = build(locale, kinds, min_confidence)?;
    redact_one(py, &s, text, style)
}

/// Redacts every text; order is preserved.
#[pyfunction]
#[pyo3(signature = (texts, *, locale = "bn-BD", kinds = None, min_confidence = "medium", style = "label", threads = None))]
#[expect(
    clippy::needless_pass_by_value,
    reason = "PyO3 extracts arguments as owned values"
)]
fn redact_batch(
    py: Python<'_>,
    texts: Vec<String>,
    locale: &str,
    kinds: Option<Vec<String>>,
    min_confidence: &str,
    style: &str,
    threads: Option<Bound<'_, PyAny>>,
) -> PyResult<Vec<String>> {
    let s = build(locale, kinds, min_confidence)?;
    redact_many(py, &s, &texts, style, threads.as_ref())
}

/// Adds the `pii` submodule's functions and classes.
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyScanner>()?;
    m.add_class::<PyDetection>()?;
    for f in [
        wrap_pyfunction!(scan, m)?,
        wrap_pyfunction!(scan_batch, m)?,
        wrap_pyfunction!(redact, m)?,
        wrap_pyfunction!(redact_batch, m)?,
    ] {
        f.setattr("__module__", "banglakit.pii")?;
        m.add_function(f)?;
    }
    Ok(())
}
