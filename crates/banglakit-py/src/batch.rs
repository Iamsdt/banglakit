//! Shared helpers for batch bindings: `threads=` validation and cached rayon pools.

use pyo3::exceptions::{PyRuntimeError, PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyInt};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

/// Name of a Python value's type, for error messages.
pub fn type_name(value: &Bound<'_, PyAny>) -> String {
    value
        .get_type()
        .name()
        .map_or_else(|_| "object".to_owned(), |n| n.to_string())
}

/// Batches smaller than this run sequentially.
pub const PARALLEL_MIN: usize = 64;

type PoolCache = Mutex<HashMap<usize, Arc<rayon::ThreadPool>>>;

/// Largest accepted `threads` value.
fn max_threads() -> usize {
    std::thread::available_parallelism().map_or(1, usize::from) * 4
}

/// Validates `threads`: `None` or an int in `1..=max_threads()` (bool is rejected).
pub fn parse_threads(threads: Option<&Bound<'_, PyAny>>) -> PyResult<Option<usize>> {
    let Some(value) = threads.filter(|v| !v.is_none()) else {
        return Ok(None);
    };
    if value.is_instance_of::<PyBool>() || !value.is_instance_of::<PyInt>() {
        return Err(PyTypeError::new_err(format!(
            "threads: expected int or None, got {}",
            type_name(value)
        )));
    }
    let max = max_threads();
    let n: Option<usize> = value
        .extract::<isize>()
        .ok()
        .and_then(|v| usize::try_from(v).ok());
    match n {
        Some(t) if (1..=max).contains(&t) => Ok(Some(t)),
        _ => Err(PyValueError::new_err(format!(
            "threads must be between 1 and {max} (4 x available CPUs), got {value}"
        ))),
    }
}

/// Returns a cached dedicated pool of `size` threads.
pub fn pool(size: usize) -> PyResult<Arc<rayon::ThreadPool>> {
    static POOLS: OnceLock<PoolCache> = OnceLock::new();
    let mut pools = POOLS
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    if let Some(p) = pools.get(&size) {
        return Ok(Arc::clone(p));
    }
    let p = Arc::new(
        rayon::ThreadPoolBuilder::new()
            .num_threads(size)
            .build()
            .map_err(|e| PyRuntimeError::new_err(format!("cannot start thread pool: {e}")))?,
    );
    pools.insert(size, Arc::clone(&p));
    Ok(p)
}

/// The dedicated pool to use for a batch of `len` items, if any.
pub fn pool_for(threads: Option<usize>, len: usize) -> PyResult<Option<Arc<rayon::ThreadPool>>> {
    match threads {
        Some(t) if t > 1 && len >= PARALLEL_MIN => Ok(Some(pool(t)?)),
        _ => Ok(None),
    }
}

/// Maps `f` over `items`: on `pool` if given, on rayon's global pool for large
/// batches when `threads` is `None`, else sequentially. Call inside `py.detach`.
pub fn map_items<I, T, F>(
    items: &[I],
    threads: Option<usize>,
    pool: Option<&rayon::ThreadPool>,
    f: F,
) -> Vec<T>
where
    I: Sync,
    T: Send,
    F: Fn(&I) -> T + Sync + Send,
{
    use rayon::prelude::*;
    match (pool, threads) {
        (Some(p), _) => p.install(|| items.par_iter().map(&f).collect()),
        (None, None) if items.len() >= PARALLEL_MIN => items.par_iter().map(&f).collect(),
        (None, _) => items.iter().map(&f).collect(),
    }
}
