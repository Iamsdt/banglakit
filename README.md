# banglakit

Bengali (Bangla) text toolkit: Rust core, Python API. Locales `bn-BD` (default) and `bn-IN`.

Status: pre-alpha. Nothing is implemented yet.

## Layout

- `crates/banglakit-core`: shared types (`Locale`, `Error`)
- `crates/banglakit-normalize`: normalization (skeleton)
- `crates/banglakit`: umbrella crate with feature flags
- `crates/banglakit-py`: PyO3 bindings (`banglakit._banglakit`, one abi3 wheel)
- `python/banglakit`: Python package and type stubs

## Benchmarks

TBD

## License

Apache-2.0
