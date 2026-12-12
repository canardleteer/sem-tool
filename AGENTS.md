# Development checks

Use `cargo xtask check` or its alias `cargo xtask ci` for the local quality
checks. Use `cargo xtask coverage` to generate a report and
`cargo xtask coverage-open` to generate and open one. See
[xtask/AGENTS.md](xtask/AGENTS.md) for the command contract. The project has no
container image or profiling workflow.

Keep workflow and script invocations aligned with the xtask commands. Keep the
xtask independent of the CI provider.

Prefer xtask for typed, cross-platform Cargo orchestration. Inspect overlapping
Python scripts and propose a migration first. Get approval before replacing
mature scripts or changing their callers. Keep Python when its ecosystem or
data-processing tools fit better.
