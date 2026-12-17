//! Bindings for `banglakit_numwords`: argument conversion, error mapping and
//! GIL release only. Option strings are parsed by the Rust crate.

use std::borrow::Cow;

use banglakit_numwords as nw;
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyDict, PyFloat, PyInt, PyString};

use crate::batch::{map_items, parse_threads, pool_for, type_name};

/// Option names accepted as keyword arguments (the `**options` of `verbalize`).
const OPTION_NAMES: [&str; 6] = ["lakh", "twenty", "negative", "time", "rupee", "disable"];

fn value_error(e: &nw::Error) -> PyErr {
    PyValueError::new_err(e.to_string())
}

fn parse_locale(locale: &str) -> PyResult<nw::Locale> {
    locale.parse().map_err(|e| value_error(&e))
}

/// Number options from the keyword arguments; `None` keeps the locale default.
fn number_options(
    lakh: Option<&str>,
    twenty: Option<&str>,
    negative: Option<&str>,
) -> PyResult<nw::Options> {
    let mut o = nw::Options::default();
    for (name, value) in [("lakh", lakh), ("twenty", twenty), ("negative", negative)] {
        if let Some(v) = value {
            o.set_option(name, v).map_err(|e| value_error(&e))?;
        }
    }
    Ok(o)
}

/// Per-call verbalizer options; `None` keeps the default.
#[derive(Default)]
struct Options {
    strings: Vec<(&'static str, String)>,
    disable: Vec<String>,
}

impl Options {
    /// Reads `**options`. Unknown names and wrong value types raise `TypeError`.
    fn from_kwargs(kwargs: Option<&Bound<'_, PyDict>>) -> PyResult<Self> {
        let mut o = Self::default();
        let Some(kwargs) = kwargs else {
            return Ok(o);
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
            let wrong = |expected: &str| {
                PyTypeError::new_err(format!(
                    "option '{name}': expected {expected}, got {}",
                    type_name(&value)
                ))
            };
            if *name == "disable" {
                o.disable = value.extract().map_err(|_| wrong("sequence of str"))?;
            } else {
                o.strings
                    .push((name, value.extract().map_err(|_| wrong("str"))?));
            }
        }
        Ok(o)
    }

    fn build(&self, locale: &str) -> PyResult<nw::Verbalizer> {
        let locale = parse_locale(locale)?;
        let mut config = nw::Config::default();
        for (name, value) in &self.strings {
            config
                .set_option(name, value)
                .map_err(|e| value_error(&e))?;
        }
        for id in &self.disable {
            config.disable(id).map_err(|e| value_error(&e))?;
        }
        Ok(nw::Verbalizer::new(locale, config))
    }
}

/// Verbalizes one text; returns the input object itself when nothing changed.
fn verbalize_one<'py>(
    py: Python<'py>,
    v: &nw::Verbalizer,
    text: &Bound<'py, PyString>,
) -> PyResult<Bound<'py, PyString>> {
    let s = text.to_cow()?;
    let out = py.detach(|| match v.verbalize(&s) {
        Cow::Borrowed(_) => None,
        Cow::Owned(changed) => Some(changed),
    });
    match out {
        None if text.is_exact_instance_of::<PyString>() => Ok(text.clone()),
        None => Ok(PyString::new(py, &s)),
        Some(changed) => Ok(PyString::new(py, &changed)),
    }
}

/// Verbalizes a batch with the GIL released. Unchanged items come back as the
/// input objects.
fn verbalize_many<'py>(
    py: Python<'py>,
    v: &nw::Verbalizer,
    texts: &[Bound<'py, PyString>],
    threads: Option<&Bound<'py, PyAny>>,
) -> PyResult<Vec<Bound<'py, PyString>>> {
    let threads = parse_threads(threads)?;
    let cows = texts
        .iter()
        .map(Bound::to_cow)
        .collect::<PyResult<Vec<_>>>()?;
    let one = |t: &Cow<'_, str>| match v.verbalize(t) {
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

/// One span `Verbalizer.explain` replaced. `start`/`end` index the Python
/// string (code points); `byte_start`/`byte_end` index its UTF-8 encoding.
#[pyclass(
    name = "Replacement",
    module = "banglakit.numwords",
    frozen,
    eq,
    hash,
    get_all
)]
#[derive(PartialEq, Eq, Hash)]
struct PyReplacement {
    verbalizer: &'static str,
    start: usize,
    end: usize,
    byte_start: usize,
    byte_end: usize,
    text: String,
    spoken: String,
}

impl From<nw::Replacement> for PyReplacement {
    fn from(r: nw::Replacement) -> Self {
        Self {
            verbalizer: r.verbalizer.as_str(),
            start: r.char_start,
            end: r.char_end,
            byte_start: r.start,
            byte_end: r.end,
            text: r.text,
            spoken: r.spoken,
        }
    }
}

#[pymethods]
impl PyReplacement {
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        let r = |s: &str| -> PyResult<String> {
            Ok(PyString::new(py, s).repr()?.to_cow()?.into_owned())
        };
        Ok(format!(
            "Replacement(verbalizer='{}', start={}, end={}, byte_start={}, byte_end={}, text={}, spoken={})",
            self.verbalizer,
            self.start,
            self.end,
            self.byte_start,
            self.byte_end,
            r(&self.text)?,
            r(&self.spoken)?
        ))
    }
}

/// Replaces numbers in Bengali text with Bengali words (for TTS). Thread-safe.
#[pyclass(name = "Verbalizer", module = "banglakit.numwords", frozen)]
struct PyVerbalizer {
    inner: nw::Verbalizer,
}

#[pymethods]
impl PyVerbalizer {
    #[new]
    #[pyo3(signature = (
        *,
        locale = "bn-BD",
        lakh = None,
        twenty = None,
        negative = None,
        time = None,
        rupee = None,
        disable = None,
    ))]
    fn new(
        locale: &str,
        lakh: Option<String>,
        twenty: Option<String>,
        negative: Option<String>,
        time: Option<String>,
        rupee: Option<String>,
        disable: Option<Vec<String>>,
    ) -> PyResult<Self> {
        let strings = [
            ("lakh", lakh),
            ("twenty", twenty),
            ("negative", negative),
            ("time", time),
            ("rupee", rupee),
        ]
        .into_iter()
        .filter_map(|(n, v)| Some((n, v?)))
        .collect();
        let options = Options {
            strings,
            disable: disable.unwrap_or_default(),
        };
        Ok(Self {
            inner: options.build(locale)?,
        })
    }

    /// `text` with numbers read out as words.
    fn verbalize<'py>(
        &self,
        py: Python<'py>,
        text: &Bound<'py, PyString>,
    ) -> PyResult<Bound<'py, PyString>> {
        verbalize_one(py, &self.inner, text)
    }

    /// Verbalizes every text (in parallel for large batches); order is preserved.
    #[pyo3(signature = (texts, threads = None))]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "PyO3 extracts arguments as owned values"
    )]
    fn verbalize_batch<'py>(
        &self,
        py: Python<'py>,
        texts: Vec<Bound<'py, PyString>>,
        threads: Option<Bound<'py, PyAny>>,
    ) -> PyResult<Vec<Bound<'py, PyString>>> {
        verbalize_many(py, &self.inner, &texts, threads.as_ref())
    }

    /// Every span `verbalize` replaces, in order.
    fn explain(&self, py: Python<'_>, text: &str) -> Vec<PyReplacement> {
        py.detach(|| self.inner.explain(text))
            .into_iter()
            .map(PyReplacement::from)
            .collect()
    }

    /// The verbalizers this one runs, in the order they are tried, as `(id, description)`.
    fn verbalizers(&self) -> Vec<(&'static str, &'static str)> {
        self.inner
            .verbalizers()
            .into_iter()
            .map(|(id, d)| (id.as_str(), d))
            .collect()
    }

    /// Canonical locale tag (`"bn-BD"` or `"bn-IN"`).
    #[getter]
    fn locale(&self) -> &'static str {
        self.inner.locale().as_str()
    }

    fn __repr__(&self) -> String {
        let ids: Vec<String> = self
            .inner
            .verbalizers()
            .into_iter()
            .map(|(id, _)| format!("'{id}'"))
            .collect();
        format!(
            "Verbalizer(locale='{}', verbalizers=[{}])",
            self.inner.locale(),
            ids.join(", ")
        )
    }
}

/// A number in Bengali words. `n` is an int, a float or a numeric string
/// (`"1,00,000.50"`, Bengali digits allowed).
#[pyfunction]
#[pyo3(signature = (n, *, locale = "bn-BD", lakh = None, twenty = None, negative = None))]
fn to_words(
    n: &Bound<'_, PyAny>,
    locale: &str,
    lakh: Option<&str>,
    twenty: Option<&str>,
    negative: Option<&str>,
) -> PyResult<String> {
    let locale = parse_locale(locale)?;
    let o = number_options(lakh, twenty, negative)?;
    if n.is_instance_of::<PyBool>() {
        return Err(PyTypeError::new_err(
            "n: expected int, float or str, got bool",
        ));
    }
    if n.is_instance_of::<PyInt>() {
        let v: i128 = n.extract()?;
        return Ok(nw::to_words(v, locale, &o));
    }
    let text = if n.is_instance_of::<PyFloat>() {
        // Rust's shortest round-trip formatting, never in exponent form.
        let f: f64 = n.extract()?;
        f.to_string()
    } else if let Ok(s) = n.cast::<PyString>() {
        s.to_cow()?.into_owned()
    } else {
        return Err(PyTypeError::new_err(format!(
            "n: expected int, float or str, got {}",
            type_name(n)
        )));
    };
    nw::number_words(&text, locale, &o).map_err(|e| value_error(&e))
}

/// The ordinal of `n` (>= 0): প্রথম, দ্বিতীয় ... দশম, then <cardinal>তম.
#[pyfunction]
#[pyo3(signature = (n, *, locale = "bn-BD", lakh = None, twenty = None, negative = None))]
fn ordinal(
    n: i128,
    locale: &str,
    lakh: Option<&str>,
    twenty: Option<&str>,
    negative: Option<&str>,
) -> PyResult<String> {
    let locale = parse_locale(locale)?;
    let o = number_options(lakh, twenty, negative)?;
    let n =
        u128::try_from(n).map_err(|_| PyValueError::new_err(format!("n must be >= 0, got {n}")))?;
    Ok(nw::ordinal(n, locale, &o))
}

/// A year as spoken: 1100-1999 in hundreds (উনিশশো একাত্তর), others as a cardinal.
#[pyfunction]
#[pyo3(signature = (year, *, locale = "bn-BD", lakh = None, twenty = None, negative = None))]
fn year_words(
    year: i64,
    locale: &str,
    lakh: Option<&str>,
    twenty: Option<&str>,
    negative: Option<&str>,
) -> PyResult<String> {
    let locale = parse_locale(locale)?;
    let o = number_options(lakh, twenty, negative)?;
    let y = u32::try_from(year).map_err(|_| {
        PyValueError::new_err(format!(
            "year must be between 0 and {}, got {year}",
            u32::MAX
        ))
    })?;
    Ok(nw::year_words(y, locale, &o))
}

/// Every digit read on its own (phone numbers, IDs).
#[pyfunction]
#[pyo3(signature = (text, *, locale = "bn-BD"))]
fn digits_words(text: &str, locale: &str) -> PyResult<String> {
    Ok(nw::digits_words(text, parse_locale(locale)?))
}

/// `text` with numbers, dates, times, amounts and IDs read out as Bengali words.
#[pyfunction]
#[pyo3(signature = (text, *, locale = "bn-BD", **options))]
fn verbalize<'py>(
    py: Python<'py>,
    text: &Bound<'py, PyString>,
    locale: &str,
    options: Option<&Bound<'py, PyDict>>,
) -> PyResult<Bound<'py, PyString>> {
    let v = Options::from_kwargs(options)?.build(locale)?;
    verbalize_one(py, &v, text)
}

/// Verbalizes every text; order is preserved.
#[pyfunction]
#[expect(
    clippy::needless_pass_by_value,
    reason = "PyO3 extracts arguments as owned values"
)]
#[pyo3(signature = (texts, *, locale = "bn-BD", threads = None, **options))]
fn verbalize_batch<'py>(
    py: Python<'py>,
    texts: Vec<Bound<'py, PyString>>,
    locale: &str,
    threads: Option<Bound<'py, PyAny>>,
    options: Option<&Bound<'py, PyDict>>,
) -> PyResult<Vec<Bound<'py, PyString>>> {
    let v = Options::from_kwargs(options)?.build(locale)?;
    verbalize_many(py, &v, &texts, threads.as_ref())
}

/// Adds the `numwords` submodule's functions and classes.
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyVerbalizer>()?;
    m.add_class::<PyReplacement>()?;
    for f in [
        wrap_pyfunction!(to_words, m)?,
        wrap_pyfunction!(ordinal, m)?,
        wrap_pyfunction!(year_words, m)?,
        wrap_pyfunction!(digits_words, m)?,
        wrap_pyfunction!(verbalize, m)?,
        wrap_pyfunction!(verbalize_batch, m)?,
    ] {
        f.setattr("__module__", "banglakit.numwords")?;
        m.add_function(f)?;
    }
    Ok(())
}
