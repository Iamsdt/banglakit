//! Bindings for `banglakit_normalize`: argument conversion, error mapping and
//! GIL release only. Option strings are parsed by the Rust crate.

use banglakit_normalize as bn;
use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyString};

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
    /// Reads `**options`. Unknown names raise `ValueError`; wrong value types raise `TypeError`.
    fn from_kwargs(kwargs: Option<&Bound<'_, PyDict>>) -> PyResult<Self> {
        let mut o = Self::default();
        let Some(kwargs) = kwargs else {
            return Ok(o);
        };
        for (key, value) in kwargs.iter() {
            let key: String = key.extract()?;
            match key.as_str() {
                "form" => o.form = value.extract()?,
                "nukta" => o.nukta = value.extract()?,
                "digits" => o.digits = value.extract()?,
                "emails" => o.emails = value.extract()?,
                "urls" => o.urls = value.extract()?,
                "emoji" => o.emoji = value.extract()?,
                "punctuation" => o.punctuation = value.extract()?,
                "collapse_whitespace" => o.collapse_whitespace = value.extract()?,
                "disable" => {
                    if !value.is_none() {
                        o.disable = value.extract()?;
                    }
                }
                _ => {
                    return Err(PyValueError::new_err(format!(
                        "unknown option: {key:?} (expected one of: {})",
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
        std::borrow::Cow::Borrowed(_) => None,
        std::borrow::Cow::Owned(changed) => Some(changed),
    });
    match out {
        None if text.is_exact_instance_of::<PyString>() => Ok(text.clone()),
        None => Ok(PyString::new(py, &s)),
        Some(changed) => Ok(PyString::new(py, &changed)),
    }
}

/// Cleans a batch with the GIL released; `threads` picks a dedicated rayon pool size.
fn clean_many(
    py: Python<'_>,
    n: &bn::Normalizer,
    texts: &[String],
    threads: Option<isize>,
) -> PyResult<Vec<String>> {
    let Some(threads) = threads else {
        return Ok(py.detach(|| n.clean_batch(texts)));
    };
    let threads = usize::try_from(threads)
        .ok()
        .filter(|&t| t > 0)
        .ok_or_else(|| PyValueError::new_err(format!("threads must be >= 1, got {threads}")))?;
    py.detach(|| {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .map(|pool| pool.install(|| n.clean_batch(texts)))
    })
    .map_err(|e| PyRuntimeError::new_err(format!("cannot start thread pool: {e}")))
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
    fn clean_batch(
        &self,
        py: Python<'_>,
        texts: Vec<String>,
        threads: Option<isize>,
    ) -> PyResult<Vec<String>> {
        clean_many(py, &self.inner, &texts, threads)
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
fn clean_batch(
    py: Python<'_>,
    texts: Vec<String>,
    locale: &str,
    profile: &str,
    threads: Option<isize>,
    options: Option<&Bound<'_, PyDict>>,
) -> PyResult<Vec<String>> {
    let n = Options::from_kwargs(options)?.build(locale, profile)?;
    clean_many(py, &n, &texts, threads)
}

/// Adds the `normalize` submodule's functions and classes.
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyNormalizer>()?;
    m.add_class::<PyChange>()?;
    m.add_function(wrap_pyfunction!(clean, m)?)?;
    m.add_function(wrap_pyfunction!(clean_batch, m)?)?;
    Ok(())
}
