//! Bindings for `banglakit_translit`: argument conversion, error mapping and
//! GIL release only.

use std::borrow::Cow;

use banglakit_translit as tr;
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyDict, PyString};

use crate::batch::{map_items, parse_threads, pool_for, type_name};

/// Option names accepted as keyword arguments (the `**options` of `avro`).
const OPTION_NAMES: [&str; 4] = ["keep_urls", "keep_emails", "keep_digits", "verbatim"];

fn parse_locale(locale: &str) -> PyResult<tr::Locale> {
    locale
        .parse()
        .map_err(|e: tr::Error| PyValueError::new_err(e.to_string()))
}

/// Sets option `name` on `config`.
fn set(config: &mut tr::Config, name: &str, value: bool) {
    match name {
        "keep_urls" => config.keep_urls = value,
        "keep_emails" => config.keep_emails = value,
        "keep_digits" => config.keep_digits = value,
        "verbatim" => config.verbatim = value,
        _ => {}
    }
}

/// Reads `**options`. Unknown names and non-bool values raise `TypeError`;
/// `None` keeps the default.
fn config_from_kwargs(kwargs: Option<&Bound<'_, PyDict>>) -> PyResult<tr::Config> {
    let mut config = tr::Config::default();
    let Some(kwargs) = kwargs else {
        return Ok(config);
    };
    for (key, value) in kwargs.iter() {
        let key: String = key.extract()?;
        let Some(name) = OPTION_NAMES.iter().find(|n| **n == key) else {
            return Err(PyTypeError::new_err(format!(
                "unexpected keyword argument {key:?} (expected one of: {})",
                OPTION_NAMES.join(", ")
            )));
        };
        if value.is_none() {
            continue;
        }
        if !value.is_instance_of::<PyBool>() {
            return Err(PyTypeError::new_err(format!(
                "option '{name}': expected bool, got {}",
                type_name(&value)
            )));
        }
        set(&mut config, name, value.extract()?);
    }
    Ok(config)
}

/// Transliterates one text; returns the input object itself when nothing changed.
fn transliterate_one<'py>(
    py: Python<'py>,
    t: &tr::Transliterator,
    text: &Bound<'py, PyString>,
) -> PyResult<Bound<'py, PyString>> {
    let s = text.to_cow()?;
    let out = py.detach(|| match t.transliterate(&s) {
        Cow::Borrowed(_) => None,
        Cow::Owned(changed) => Some(changed),
    });
    match out {
        None if text.is_exact_instance_of::<PyString>() => Ok(text.clone()),
        None => Ok(PyString::new(py, &s)),
        Some(changed) => Ok(PyString::new(py, &changed)),
    }
}

/// Transliterates a batch with the GIL released. Unchanged items come back as
/// the input objects.
fn transliterate_many<'py>(
    py: Python<'py>,
    t: &tr::Transliterator,
    texts: &[Bound<'py, PyString>],
    threads: Option<&Bound<'py, PyAny>>,
) -> PyResult<Vec<Bound<'py, PyString>>> {
    let threads = parse_threads(threads)?;
    let cows = texts
        .iter()
        .map(Bound::to_cow)
        .collect::<PyResult<Vec<_>>>()?;
    let one = |s: &Cow<'_, str>| match t.transliterate(s) {
        Cow::Borrowed(_) => None,
        Cow::Owned(changed) => Some(changed),
    };
    let pool = pool_for(threads, cows.len())?;
    let done: Vec<Option<String>> = py.detach(|| map_items(&cows, threads, pool.as_deref(), one));
    Ok(texts
        .iter()
        .zip(&cows)
        .zip(done)
        .map(|((text, original), changed)| match changed {
            Some(c) => PyString::new(py, &c),
            None if text.is_exact_instance_of::<PyString>() => text.clone(),
            None => PyString::new(py, original),
        })
        .collect())
}

/// One span of the input as `Transliterator.explain` reports it. `start`/`end`
/// index the Python string (code points); `byte_start`/`byte_end` index its
/// UTF-8 encoding.
#[pyclass(
    name = "Segment",
    module = "banglakit.translit",
    frozen,
    eq,
    hash,
    get_all
)]
#[derive(PartialEq, Eq, Hash)]
struct PySegment {
    kind: &'static str,
    start: usize,
    end: usize,
    byte_start: usize,
    byte_end: usize,
    text: String,
    output: String,
}

impl From<tr::Segment> for PySegment {
    fn from(s: tr::Segment) -> Self {
        Self {
            kind: s.kind.as_str(),
            start: s.char_start,
            end: s.char_end,
            byte_start: s.start,
            byte_end: s.end,
            text: s.text,
            output: s.output,
        }
    }
}

#[pymethods]
impl PySegment {
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        let r = |s: &str| -> PyResult<String> {
            Ok(PyString::new(py, s).repr()?.to_cow()?.into_owned())
        };
        Ok(format!(
            "Segment(kind='{}', start={}, end={}, byte_start={}, byte_end={}, text={}, output={})",
            self.kind,
            self.start,
            self.end,
            self.byte_start,
            self.byte_end,
            r(&self.text)?,
            r(&self.output)?
        ))
    }
}

/// Converts Avro phonetic (romanized Bengali) to Bengali script. Thread-safe.
#[pyclass(name = "Transliterator", module = "banglakit.translit", frozen)]
struct PyTransliterator {
    inner: tr::Transliterator,
}

#[pymethods]
impl PyTransliterator {
    #[new]
    #[pyo3(signature = (
        *,
        locale = "bn-BD",
        keep_urls = true,
        keep_emails = true,
        keep_digits = false,
        verbatim = false,
    ))]
    #[expect(
        clippy::fn_params_excessive_bools,
        reason = "mirrors the Python keyword arguments one to one"
    )]
    fn new(
        locale: &str,
        keep_urls: bool,
        keep_emails: bool,
        keep_digits: bool,
        verbatim: bool,
    ) -> PyResult<Self> {
        let mut config = tr::Config::default();
        config.keep_urls = keep_urls;
        config.keep_emails = keep_emails;
        config.keep_digits = keep_digits;
        config.verbatim = verbatim;
        Ok(Self {
            inner: tr::Transliterator::new(parse_locale(locale)?, config),
        })
    }

    /// `text` in Bengali script.
    fn transliterate<'py>(
        &self,
        py: Python<'py>,
        text: &Bound<'py, PyString>,
    ) -> PyResult<Bound<'py, PyString>> {
        transliterate_one(py, &self.inner, text)
    }

    /// Transliterates every text (in parallel for large batches); order is preserved.
    #[pyo3(signature = (texts, threads = None))]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "PyO3 extracts arguments as owned values"
    )]
    fn transliterate_batch<'py>(
        &self,
        py: Python<'py>,
        texts: Vec<Bound<'py, PyString>>,
        threads: Option<Bound<'py, PyAny>>,
    ) -> PyResult<Vec<Bound<'py, PyString>>> {
        transliterate_many(py, &self.inner, &texts, threads.as_ref())
    }

    /// The segments of `text`: what was converted, what was kept, and why.
    fn explain(&self, py: Python<'_>, text: &str) -> Vec<PySegment> {
        py.detach(|| self.inner.explain(text))
            .into_iter()
            .map(PySegment::from)
            .collect()
    }

    /// Canonical locale tag (`"bn-BD"` or `"bn-IN"`).
    #[getter]
    fn locale(&self) -> &'static str {
        self.inner.locale().as_str()
    }

    fn __repr__(&self) -> String {
        let c = self.inner.config();
        let b = |v: bool| if v { "True" } else { "False" };
        format!(
            "Transliterator(locale='{}', keep_urls={}, keep_emails={}, keep_digits={}, verbatim={})",
            self.inner.locale(),
            b(c.keep_urls),
            b(c.keep_emails),
            b(c.keep_digits),
            b(c.verbatim)
        )
    }
}

/// Avro phonetic `text` in Bengali script.
#[pyfunction]
#[pyo3(signature = (text, *, locale = "bn-BD", **options))]
fn avro<'py>(
    py: Python<'py>,
    text: &Bound<'py, PyString>,
    locale: &str,
    options: Option<&Bound<'py, PyDict>>,
) -> PyResult<Bound<'py, PyString>> {
    let t = tr::Transliterator::new(parse_locale(locale)?, config_from_kwargs(options)?);
    transliterate_one(py, &t, text)
}

/// Transliterates every text; order is preserved.
#[pyfunction]
#[expect(
    clippy::needless_pass_by_value,
    reason = "PyO3 extracts arguments as owned values"
)]
#[pyo3(signature = (texts, *, locale = "bn-BD", threads = None, **options))]
fn avro_batch<'py>(
    py: Python<'py>,
    texts: Vec<Bound<'py, PyString>>,
    locale: &str,
    threads: Option<Bound<'py, PyAny>>,
    options: Option<&Bound<'py, PyDict>>,
) -> PyResult<Vec<Bound<'py, PyString>>> {
    let t = tr::Transliterator::new(parse_locale(locale)?, config_from_kwargs(options)?);
    transliterate_many(py, &t, &texts, threads.as_ref())
}

/// Adds the `translit` submodule's functions and classes.
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyTransliterator>()?;
    m.add_class::<PySegment>()?;
    for f in [wrap_pyfunction!(avro, m)?, wrap_pyfunction!(avro_batch, m)?] {
        f.setattr("__module__", "banglakit.translit")?;
        m.add_function(f)?;
    }
    Ok(())
}
