//! Bindings for `banglakit_normalize`: argument conversion, error mapping and
//! GIL release only. Option strings are parsed by the Rust crate.

use banglakit_normalize as bn;
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyString};
use std::borrow::Cow;

use crate::batch::{map_items, parse_threads, pool_for, type_name};

/// Option names accepted as keyword arguments (the `**options` of `clean`).
const OPTION_NAMES: [&str; 9] = [
    "form",
    "nukta",
    "digits",
    "emails",
    "urls",
    "emoji",
    "punctuation",
    "collapse_whitespace",
    "disable",
];

/// Extracts option `name`, naming it in the `TypeError` on a wrong type.
fn option<'py, T: FromPyObjectOwned<'py>>(
    name: &str,
    value: &Bound<'py, PyAny>,
    expected: &str,
) -> PyResult<Option<T>> {
    if value.is_none() {
        return Ok(None);
    }
    value.extract().map(Some).map_err(|_| {
        PyTypeError::new_err(format!(
            "option '{name}': expected {expected}, got {}",
            type_name(value)
        ))
    })
}

fn value_error(e: &bn::Error) -> PyErr {
    PyValueError::new_err(e.to_string())
}

/// Per-call options; `None` keeps the profile's value.
#[derive(Default)]
struct Options {
    form: Option<String>,
    nukta: Option<String>,
    digits: Option<String>,
    emails: Option<String>,
    urls: Option<String>,
    emoji: Option<String>,
    punctuation: Option<String>,
    collapse_whitespace: Option<bool>,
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
            match key.as_str() {
                "form" => o.form = option(&key, &value, "str")?,
                "nukta" => o.nukta = option(&key, &value, "str")?,
                "digits" => o.digits = option(&key, &value, "str")?,
                "emails" => o.emails = option(&key, &value, "str")?,
                "urls" => o.urls = option(&key, &value, "str")?,
                "emoji" => o.emoji = option(&key, &value, "str")?,
                "punctuation" => o.punctuation = option(&key, &value, "str")?,
                "collapse_whitespace" => {
                    o.collapse_whitespace = option(&key, &value, "bool")?;
                }
                "disable" => {
                    o.disable = option(&key, &value, "sequence of str")?.unwrap_or_default();
                }
                _ => {
                    return Err(PyTypeError::new_err(format!(
                        "unexpected keyword argument {key:?} (expected one of: {})",
                        OPTION_NAMES.join(", ")
                    )));
                }
            }
        }
        Ok(o)
    }

    fn build(self, locale: &str, profile: &str) -> PyResult<bn::Normalizer> {
        let locale: bn::Locale = locale.parse().map_err(|e| value_error(&e))?;
        let profile: bn::Profile = profile.parse().map_err(|e| value_error(&e))?;
        let mut config = bn::Config::from_profile(profile);
        let strings = [
            ("form", self.form),
            ("nukta", self.nukta),
            ("digits", self.digits),
            ("emails", self.emails),
            ("urls", self.urls),
            ("emoji", self.emoji),
            ("punctuation", self.punctuation),
        ];
        for (name, value) in strings {
            if let Some(v) = value {
                config.set_option(name, &v).map_err(|e| value_error(&e))?;
            }
        }
        if let Some(b) = self.collapse_whitespace {
            let v = if b { "true" } else { "false" };
            config
                .set_option("collapse_whitespace", v)
                .map_err(|e| value_error(&e))?;
        }
        for id in &self.disable {
            config.disable(id).map_err(|e| value_error(&e))?;
        }
        Ok(bn::Normalizer::new(locale, config))
    }
}

/// Cleans one text; returns the input object itself when nothing changed.
fn clean_one<'py>(
    py: Python<'py>,
    n: &bn::Normalizer,
    text: &Bound<'py, PyString>,
) -> PyResult<Bound<'py, PyString>> {
    let s = text.to_cow()?;
    let out = py.detach(|| match n.clean(&s) {
        Cow::Borrowed(_) => None,
        Cow::Owned(changed) => Some(changed),
    });
    match out {
        None if text.is_exact_instance_of::<PyString>() => Ok(text.clone()),
        None => Ok(PyString::new(py, &s)),
        Some(changed) => Ok(PyString::new(py, &changed)),
    }
}

/// Cleans a batch with the GIL released. Unchanged items come back as the
/// input objects. `threads` picks a cached dedicated rayon pool size.
fn clean_many<'py>(
    py: Python<'py>,
    n: &bn::Normalizer,
    texts: &[Bound<'py, PyString>],
    threads: Option<&Bound<'py, PyAny>>,
) -> PyResult<Vec<Bound<'py, PyString>>> {
    let threads = parse_threads(threads)?;
    // Only borrowed `&str` data crosses into `detach`; no Python object does.
    let cows = texts
        .iter()
        .map(Bound::to_cow)
        .collect::<PyResult<Vec<_>>>()?;
    let one = |t: &Cow<'_, str>| match n.clean(t) {
        Cow::Borrowed(_) => None,
        Cow::Owned(changed) => Some(changed),
    };
    let pool = pool_for(threads, cows.len())?;
    let cleaned: Vec<Option<String>> =
        py.detach(|| map_items(&cows, threads, pool.as_deref(), one));
    Ok(texts
        .iter()
        .zip(&cows)
        .zip(cleaned)
        .map(|((text, original), changed)| match changed {
            Some(c) => PyString::new(py, &c),
            None if text.is_exact_instance_of::<PyString>() => text.clone(),
            None => PyString::new(py, original),
        })
        .collect())
}

/// One step reported by `Normalizer.explain`: a rule that changed the text.
#[pyclass(
    name = "Change",
    module = "banglakit.normalize",
    frozen,
    eq,
    hash,
    get_all
)]
#[derive(PartialEq, Eq, Hash)]
struct PyChange {
    rule: String,
    before: String,
    after: String,
}

#[pymethods]
impl PyChange {
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        let r = |s: &str| -> PyResult<String> {
            Ok(PyString::new(py, s).repr()?.to_cow()?.into_owned())
        };
        Ok(format!(
            "Change(rule={}, before={}, after={})",
            r(&self.rule)?,
            r(&self.before)?,
            r(&self.after)?
        ))
    }
}

/// Cleans Bengali text with a fixed, ordered list of named rules.
#[pyclass(name = "Normalizer", module = "banglakit.normalize", frozen)]
struct PyNormalizer {
    inner: bn::Normalizer,
}

#[pymethods]
impl PyNormalizer {
    #[new]
    #[pyo3(signature = (
        *,
        locale = "bn-BD",
        profile = "standard",
        form = None,
        nukta = None,
        digits = None,
        emails = None,
        urls = None,
        emoji = None,
        punctuation = None,
        collapse_whitespace = None,
        disable = None,
    ))]
    #[expect(
        clippy::too_many_arguments,
        reason = "mirrors the Python keyword-only constructor"
    )]
    fn new(
        locale: &str,
        profile: &str,
        form: Option<String>,
        nukta: Option<String>,
        digits: Option<String>,
        emails: Option<String>,
        urls: Option<String>,
        emoji: Option<String>,
        punctuation: Option<String>,
        collapse_whitespace: Option<bool>,
        disable: Option<Vec<String>>,
    ) -> PyResult<Self> {
        let options = Options {
            form,
            nukta,
            digits,
            emails,
            urls,
            emoji,
            punctuation,
            collapse_whitespace,
            disable: disable.unwrap_or_default(),
        };
        Ok(Self {
            inner: options.build(locale, profile)?,
        })
    }

    /// Cleans `text`.
    fn clean<'py>(
        &self,
        py: Python<'py>,
        text: &Bound<'py, PyString>,
    ) -> PyResult<Bound<'py, PyString>> {
        clean_one(py, &self.inner, text)
    }

    /// Cleans every text (in parallel for large batches); order is preserved.
    #[pyo3(signature = (texts, threads = None))]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "PyO3 extracts arguments as owned values"
    )]
    fn clean_batch<'py>(
        &self,
        py: Python<'py>,
        texts: Vec<Bound<'py, PyString>>,
        threads: Option<Bound<'py, PyAny>>,
    ) -> PyResult<Vec<Bound<'py, PyString>>> {
        clean_many(py, &self.inner, &texts, threads.as_ref())
    }

    /// Lists each rule that changed `text`, in pipeline order.
    fn explain(&self, py: Python<'_>, text: &str) -> Vec<PyChange> {
        py.detach(|| self.inner.explain(text))
            .into_iter()
            .map(|c| PyChange {
                rule: c.rule.to_string(),
                before: c.before,
                after: c.after,
            })
            .collect()
    }

    /// The rules this normalizer runs, in order, as `(rule_id, description)`.
    fn rules(&self) -> Vec<(String, &'static str)> {
        self.inner
            .rules()
            .into_iter()
            .map(|(id, d)| (id.to_string(), d))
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
        format!(
            "Normalizer(locale='{}', rules=[{}])",
            self.inner.locale(),
            ids.join(", ")
        )
    }
}

/// Cleans `text` with a profile plus option overrides.
#[pyfunction]
#[pyo3(signature = (text, *, locale = "bn-BD", profile = "standard", **options))]
fn clean<'py>(
    py: Python<'py>,
    text: &Bound<'py, PyString>,
    locale: &str,
    profile: &str,
    options: Option<&Bound<'py, PyDict>>,
) -> PyResult<Bound<'py, PyString>> {
    let n = Options::from_kwargs(options)?.build(locale, profile)?;
    clean_one(py, &n, text)
}

/// Cleans every text with a profile plus option overrides; order is preserved.
#[pyfunction]
#[expect(
    clippy::needless_pass_by_value,
    reason = "PyO3 extracts arguments as owned values"
)]
#[pyo3(signature = (texts, *, locale = "bn-BD", profile = "standard", threads = None, **options))]
fn clean_batch<'py>(
    py: Python<'py>,
    texts: Vec<Bound<'py, PyString>>,
    locale: &str,
    profile: &str,
    threads: Option<Bound<'py, PyAny>>,
    options: Option<&Bound<'py, PyDict>>,
) -> PyResult<Vec<Bound<'py, PyString>>> {
    let n = Options::from_kwargs(options)?.build(locale, profile)?;
    clean_many(py, &n, &texts, threads.as_ref())
}

/// Adds the `normalize` submodule's functions and classes.
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyNormalizer>()?;
    m.add_class::<PyChange>()?;
    for f in [
        wrap_pyfunction!(clean, m)?,
        wrap_pyfunction!(clean_batch, m)?,
    ] {
        f.setattr("__module__", "banglakit.normalize")?;
        m.add_function(f)?;
    }
    Ok(())
}
