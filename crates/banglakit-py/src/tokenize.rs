//! Bindings for `banglakit_tokenize`: argument conversion, error mapping and
//! GIL release only. Option strings and rule ids are parsed by the Rust crate.

use banglakit_tokenize as tk;
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyDict, PyString};

use crate::batch::{map_items, parse_threads, pool_for, type_name};

/// Option names accepted as keyword arguments (the `**options` of `sentences` etc.).
const OPTION_NAMES: [&str; 5] = ["newlines", "punct", "abbreviations", "enable", "disable"];

fn value_error(e: &tk::Error) -> PyErr {
    PyValueError::new_err(e.to_string())
}

fn parse_locale(locale: &str) -> PyResult<tk::Locale> {
    locale.parse().map_err(|e| value_error(&e))
}

/// Per-call tokenizer options; `None` / empty keeps the default.
#[derive(Default)]
struct Options {
    newlines: Option<String>,
    punct: Option<bool>,
    abbreviations: Vec<String>,
    enable: Vec<String>,
    disable: Vec<String>,
}

/// Reads a sequence-of-`str` option; a bare `str` is rejected.
fn extract_strings(name: &str, value: &Bound<'_, PyAny>) -> PyResult<Vec<String>> {
    let wrong = || {
        PyTypeError::new_err(format!(
            "option '{name}': expected sequence of str, got {}",
            type_name(value)
        ))
    };
    if value.is_instance_of::<PyString>() {
        return Err(wrong());
    }
    value.extract().map_err(|_| wrong())
}

impl Options {
    /// Reads `**options`. Unknown names and wrong value types raise `TypeError`.
    fn from_kwargs(kwargs: Option<&Bound<'_, PyDict>>) -> PyResult<Self> {
        let mut o = Self::default();
        if let Some(kwargs) = kwargs {
            for (key, value) in kwargs.iter() {
                let key: String = key.extract()?;
                o.set(&key, &value)?;
            }
        }
        Ok(o)
    }

    fn set(&mut self, name: &str, value: &Bound<'_, PyAny>) -> PyResult<()> {
        if !OPTION_NAMES.contains(&name) {
            return Err(PyTypeError::new_err(format!(
                "unexpected keyword argument {name:?} (expected one of: {})",
                OPTION_NAMES.join(", ")
            )));
        }
        if value.is_none() {
            return Ok(());
        }
        let wrong = |expected: &str| {
            PyTypeError::new_err(format!(
                "option '{name}': expected {expected}, got {}",
                type_name(value)
            ))
        };
        match name {
            "newlines" => self.newlines = Some(value.extract().map_err(|_| wrong("str"))?),
            "punct" => {
                if !value.is_instance_of::<PyBool>() {
                    return Err(wrong("bool"));
                }
                self.punct = Some(value.extract()?);
            }
            "abbreviations" => self.abbreviations = extract_strings(name, value)?,
            "enable" => self.enable = extract_strings(name, value)?,
            _ => self.disable = extract_strings(name, value)?,
        }
        Ok(())
    }

    fn build(self, locale: &str) -> PyResult<tk::Tokenizer> {
        let locale = parse_locale(locale)?;
        let mut config = tk::Config::default();
        if let Some(n) = &self.newlines {
            config
                .set_option("newlines", n)
                .map_err(|e| value_error(&e))?;
        }
        if let Some(p) = self.punct {
            config.punct = p;
        }
        config.abbreviations = self.abbreviations;
        for id in &self.enable {
            config.enable(id).map_err(|e| value_error(&e))?;
        }
        for id in &self.disable {
            config.disable(id).map_err(|e| value_error(&e))?;
        }
        Ok(tk::Tokenizer::new(locale, config))
    }
}

/// Token data computed without the GIL.
struct Raw {
    kind: &'static str,
    start: usize,
    end: usize,
    char_start: usize,
    char_end: usize,
}

fn sentence_ranges(t: &tk::Tokenizer, text: &str) -> Vec<(usize, usize)> {
    t.sentences(text).iter().map(|s| (s.start, s.end)).collect()
}

fn word_ranges(t: &tk::Tokenizer, text: &str) -> Vec<(usize, usize)> {
    t.words(text).iter().map(|w| (w.start, w.end)).collect()
}

fn raw_tokens(t: &tk::Tokenizer, text: &str) -> Vec<Raw> {
    t.words(text)
        .iter()
        .map(|w| Raw {
            kind: w.kind.as_str(),
            start: w.start,
            end: w.end,
            char_start: w.char_start,
            char_end: w.char_end,
        })
        .collect()
}

fn slices<'py>(
    py: Python<'py>,
    text: &str,
    ranges: &[(usize, usize)],
) -> Vec<Bound<'py, PyString>> {
    ranges
        .iter()
        .map(|(s, e)| PyString::new(py, text.get(*s..*e).unwrap_or("")))
        .collect()
}

fn to_tokens(text: &str, raw: Vec<Raw>) -> Vec<PyToken> {
    raw.into_iter()
        .map(|r| PyToken {
            text: text.get(r.start..r.end).unwrap_or("").to_owned(),
            kind: r.kind,
            start: r.char_start,
            end: r.char_end,
            byte_start: r.start,
            byte_end: r.end,
        })
        .collect()
}

/// Runs `f` on every text with the GIL released (in parallel for large batches).
fn batch<T: Send>(
    py: Python<'_>,
    texts: &[String],
    threads: Option<&Bound<'_, PyAny>>,
    f: impl Fn(&String) -> T + Sync + Send,
) -> PyResult<Vec<T>> {
    let threads = parse_threads(threads)?;
    let pool = pool_for(threads, texts.len())?;
    Ok(py.detach(|| map_items(texts, threads, pool.as_deref(), f)))
}

fn sentences_many<'py>(
    py: Python<'py>,
    t: &tk::Tokenizer,
    texts: &[String],
    threads: Option<&Bound<'py, PyAny>>,
) -> PyResult<Vec<Vec<Bound<'py, PyString>>>> {
    let ranges = batch(py, texts, threads, |x| sentence_ranges(t, x))?;
    Ok(texts
        .iter()
        .zip(ranges)
        .map(|(x, r)| slices(py, x, &r))
        .collect())
}

fn words_many<'py>(
    py: Python<'py>,
    t: &tk::Tokenizer,
    texts: &[String],
    threads: Option<&Bound<'py, PyAny>>,
) -> PyResult<Vec<Vec<Bound<'py, PyString>>>> {
    let ranges = batch(py, texts, threads, |x| word_ranges(t, x))?;
    Ok(texts
        .iter()
        .zip(ranges)
        .map(|(x, r)| slices(py, x, &r))
        .collect())
}

fn tokens_many(
    py: Python<'_>,
    t: &tk::Tokenizer,
    texts: &[String],
    threads: Option<&Bound<'_, PyAny>>,
) -> PyResult<Vec<Vec<PyToken>>> {
    let raw = batch(py, texts, threads, |x| raw_tokens(t, x))?;
    Ok(texts
        .iter()
        .zip(raw)
        .map(|(x, r)| to_tokens(x, r))
        .collect())
}

/// One word-level token. `start`/`end` index the Python string (code points);
/// `byte_start`/`byte_end` index its UTF-8 encoding.
#[pyclass(
    name = "Token",
    module = "banglakit.tokenize",
    frozen,
    eq,
    hash,
    get_all
)]
#[derive(PartialEq, Eq, Hash)]
struct PyToken {
    text: String,
    kind: &'static str,
    start: usize,
    end: usize,
    byte_start: usize,
    byte_end: usize,
}

#[pymethods]
impl PyToken {
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        let text = PyString::new(py, &self.text).repr()?;
        Ok(format!(
            "Token(text={}, kind='{}', start={}, end={}, byte_start={}, byte_end={})",
            text.to_cow()?,
            self.kind,
            self.start,
            self.end,
            self.byte_start,
            self.byte_end
        ))
    }
}

/// Splits Bengali text into sentences and word tokens. Thread-safe.
#[pyclass(name = "Tokenizer", module = "banglakit.tokenize", frozen)]
struct PyTokenizer {
    inner: tk::Tokenizer,
}

#[pymethods]
impl PyTokenizer {
    #[new]
    #[pyo3(signature = (
        *,
        locale = "bn-BD",
        newlines = None,
        punct = None,
        abbreviations = None,
        enable = None,
        disable = None,
    ))]
    fn new(
        locale: &str,
        newlines: Option<&Bound<'_, PyAny>>,
        punct: Option<&Bound<'_, PyAny>>,
        abbreviations: Option<&Bound<'_, PyAny>>,
        enable: Option<&Bound<'_, PyAny>>,
        disable: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Self> {
        let mut o = Options::default();
        for (name, value) in [
            ("newlines", newlines),
            ("punct", punct),
            ("abbreviations", abbreviations),
            ("enable", enable),
            ("disable", disable),
        ] {
            if let Some(v) = value {
                o.set(name, v)?;
            }
        }
        Ok(Self {
            inner: o.build(locale)?,
        })
    }

    /// The sentences of `text`.
    fn sentences<'py>(&self, py: Python<'py>, text: &str) -> Vec<Bound<'py, PyString>> {
        let r = py.detach(|| sentence_ranges(&self.inner, text));
        slices(py, text, &r)
    }

    /// The word tokens of `text`, as strings.
    fn words<'py>(&self, py: Python<'py>, text: &str) -> Vec<Bound<'py, PyString>> {
        let r = py.detach(|| word_ranges(&self.inner, text));
        slices(py, text, &r)
    }

    /// The word tokens of `text`, with kinds and offsets.
    fn tokens(&self, py: Python<'_>, text: &str) -> Vec<PyToken> {
        let r = py.detach(|| raw_tokens(&self.inner, text));
        to_tokens(text, r)
    }

    /// `sentences` for every text (in parallel for large batches); order is preserved.
    #[pyo3(signature = (texts, threads = None))]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "PyO3 extracts arguments as owned values"
    )]
    fn sentences_batch<'py>(
        &self,
        py: Python<'py>,
        texts: Vec<String>,
        threads: Option<Bound<'py, PyAny>>,
    ) -> PyResult<Vec<Vec<Bound<'py, PyString>>>> {
        sentences_many(py, &self.inner, &texts, threads.as_ref())
    }

    /// `words` for every text (in parallel for large batches); order is preserved.
    #[pyo3(signature = (texts, threads = None))]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "PyO3 extracts arguments as owned values"
    )]
    fn words_batch<'py>(
        &self,
        py: Python<'py>,
        texts: Vec<String>,
        threads: Option<Bound<'py, PyAny>>,
    ) -> PyResult<Vec<Vec<Bound<'py, PyString>>>> {
        words_many(py, &self.inner, &texts, threads.as_ref())
    }

    /// `tokens` for every text (in parallel for large batches); order is preserved.
    #[pyo3(signature = (texts, threads = None))]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "PyO3 extracts arguments as owned values"
    )]
    fn tokens_batch<'py>(
        &self,
        py: Python<'py>,
        texts: Vec<String>,
        threads: Option<Bound<'py, PyAny>>,
    ) -> PyResult<Vec<Vec<PyToken>>> {
        tokens_many(py, &self.inner, &texts, threads.as_ref())
    }

    /// The enabled rules, in documentation order, as `(id, description)`.
    fn rules(&self) -> Vec<(&'static str, &'static str)> {
        self.inner
            .rules()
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
            .rules()
            .into_iter()
            .map(|(id, _)| format!("'{id}'"))
            .collect();
        let config = self.inner.config();
        format!(
            "Tokenizer(locale='{}', newlines='{}', punct={}, rules=[{}])",
            self.inner.locale(),
            config.newlines,
            if config.punct { "True" } else { "False" },
            ids.join(", ")
        )
    }
}

/// The sentences of `text`.
#[pyfunction]
#[pyo3(signature = (text, *, locale = "bn-BD", **options))]
fn sentences<'py>(
    py: Python<'py>,
    text: &str,
    locale: &str,
    options: Option<&Bound<'py, PyDict>>,
) -> PyResult<Vec<Bound<'py, PyString>>> {
    let t = Options::from_kwargs(options)?.build(locale)?;
    let r = py.detach(|| sentence_ranges(&t, text));
    Ok(slices(py, text, &r))
}

/// The word tokens of `text`, as strings.
#[pyfunction]
#[pyo3(signature = (text, *, locale = "bn-BD", **options))]
fn words<'py>(
    py: Python<'py>,
    text: &str,
    locale: &str,
    options: Option<&Bound<'py, PyDict>>,
) -> PyResult<Vec<Bound<'py, PyString>>> {
    let t = Options::from_kwargs(options)?.build(locale)?;
    let r = py.detach(|| word_ranges(&t, text));
    Ok(slices(py, text, &r))
}

/// The word tokens of `text`, with kinds and offsets.
#[pyfunction]
#[pyo3(signature = (text, *, locale = "bn-BD", **options))]
fn tokens(
    py: Python<'_>,
    text: &str,
    locale: &str,
    options: Option<&Bound<'_, PyDict>>,
) -> PyResult<Vec<PyToken>> {
    let t = Options::from_kwargs(options)?.build(locale)?;
    let r = py.detach(|| raw_tokens(&t, text));
    Ok(to_tokens(text, r))
}

/// `sentences` for every text; order is preserved.
#[pyfunction]
#[expect(
    clippy::needless_pass_by_value,
    reason = "PyO3 extracts arguments as owned values"
)]
#[pyo3(signature = (texts, *, locale = "bn-BD", threads = None, **options))]
fn sentences_batch<'py>(
    py: Python<'py>,
    texts: Vec<String>,
    locale: &str,
    threads: Option<Bound<'py, PyAny>>,
    options: Option<&Bound<'py, PyDict>>,
) -> PyResult<Vec<Vec<Bound<'py, PyString>>>> {
    let t = Options::from_kwargs(options)?.build(locale)?;
    sentences_many(py, &t, &texts, threads.as_ref())
}

/// `words` for every text; order is preserved.
#[pyfunction]
#[expect(
    clippy::needless_pass_by_value,
    reason = "PyO3 extracts arguments as owned values"
)]
#[pyo3(signature = (texts, *, locale = "bn-BD", threads = None, **options))]
fn words_batch<'py>(
    py: Python<'py>,
    texts: Vec<String>,
    locale: &str,
    threads: Option<Bound<'py, PyAny>>,
    options: Option<&Bound<'py, PyDict>>,
) -> PyResult<Vec<Vec<Bound<'py, PyString>>>> {
    let t = Options::from_kwargs(options)?.build(locale)?;
    words_many(py, &t, &texts, threads.as_ref())
}

/// `tokens` for every text; order is preserved.
#[pyfunction]
#[expect(
    clippy::needless_pass_by_value,
    reason = "PyO3 extracts arguments as owned values"
)]
#[pyo3(signature = (texts, *, locale = "bn-BD", threads = None, **options))]
fn tokens_batch<'py>(
    py: Python<'py>,
    texts: Vec<String>,
    locale: &str,
    threads: Option<Bound<'py, PyAny>>,
    options: Option<&Bound<'py, PyDict>>,
) -> PyResult<Vec<Vec<PyToken>>> {
    let t = Options::from_kwargs(options)?.build(locale)?;
    tokens_many(py, &t, &texts, threads.as_ref())
}

/// The built-in abbreviations (without the final dot) for `locale`.
#[pyfunction]
#[pyo3(signature = (*, locale = "bn-BD"))]
fn abbreviations(locale: &str) -> PyResult<Vec<&'static str>> {
    Ok(tk::abbreviations(parse_locale(locale)?).to_vec())
}

/// Adds the `tokenize` submodule's functions and classes.
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyTokenizer>()?;
    m.add_class::<PyToken>()?;
    for f in [
        wrap_pyfunction!(sentences, m)?,
        wrap_pyfunction!(words, m)?,
        wrap_pyfunction!(tokens, m)?,
        wrap_pyfunction!(sentences_batch, m)?,
        wrap_pyfunction!(words_batch, m)?,
        wrap_pyfunction!(tokens_batch, m)?,
        wrap_pyfunction!(abbreviations, m)?,
    ] {
        f.setattr("__module__", "banglakit.tokenize")?;
        m.add_function(f)?;
    }
    Ok(())
}
