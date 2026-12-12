# sem-tool xtask

`xtask` is a non-publishable member of the root Cargo workspace. The alias in
`../.cargo/config.toml` builds the launcher in `target/xtask` so Cargo can build
the workspace while the launcher is running on Windows.

`cargo xtask check` and `cargo xtask ci` stop on the first failed step. The step
order is `fmt`, `check`, `clippy`, `audit`, `test`, `build`. Use
`--only=STEP,...` or `--exclude=STEP,...` to select steps. Cargo build and test
commands use the lockfile. Tests run with snapshot updates disabled.

Feature-aware steps enable all features by default. Use `--no-default-features`
for the default YAML spelling or `--features plain-yaml-scalars` for the opt-in
mode. Explicit `--features` and `--no-default-features` may be combined.

Install the format and lint components with `rustup component add rustfmt
clippy`. Install the audit subcommand with `cargo install --locked cargo-audit`.

`cargo xtask coverage` defaults to LLVM coverage and writes
`target/coverage/llvm-cov/html/index.html`. Install it with
`cargo install --locked cargo-llvm-cov` and
`rustup component add llvm-tools-preview`.

`cargo xtask coverage --engine tarpaulin` uses Tarpaulin's LLVM backend and
writes `target/coverage/tarpaulin/tarpaulin-report.html`. Install it with
`cargo install --locked cargo-tarpaulin`.

Coverage accepts the same feature options as `check`. Both `coverage --open`
and `coverage-open` generate a fresh report before opening it.

Keep CI callers aligned with this interface. The xtask is synchronous and
provider-independent. Tokio and tracing are available if a future task needs
asynchronous work. This repository has no Python Cargo orchestration, container
builds, or profiling workflow.
