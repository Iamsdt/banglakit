# Contributing

Thanks for helping. Issues and pull requests are welcome.

## Setup

You need Rust (see `rust-toolchain.toml`), Python 3.9+ and [uv](https://docs.astral.sh/uv/).

```bash
uv venv .venv && uv pip install maturin pytest
.venv/bin/maturin develop        # build the Python extension into .venv
```

## Checks (run before opening a PR)

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
.venv/bin/pytest tests/python
```

The docs site lives in `website/` (`npm ci && npm run build`).

## Expectations

- Test first: add a failing test, then the code that makes it pass.
- Every rule is named and documented (what it changes, why, examples) and can be switched off.
- Every public function takes a locale (`bn-BD` default, `bn-IN`).
- No logic in `banglakit-py`; it only converts types and errors.

## Clean-room rule (csebuetnlp)

The csebuetnlp normalizer is CC BY-NC-SA 4.0. Never copy its code, regex tables, character maps or
test data into this repo, and do not mirror its function or option names. It may be used only as an
external black box in benchmark and comparison scripts. Write rules from Unicode and Bengali
orthography sources. Check the license of any other source before porting from it.

## Licensing

The project is Apache-2.0. By submitting a contribution you agree it is licensed under Apache-2.0
(inbound = outbound). There is no CLA and no DCO sign-off.
