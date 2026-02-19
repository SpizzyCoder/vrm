# Repository Guidelines

## Project Structure & Module Organization
This repository contains a small Rust CLI for deleting files and directories.

- `src/main.rs`: CLI argument parsing (`clap`) and deletion workflow.
- `src/printer.rs`: output behavior for normal, verbose, and error streams.
- `Cargo.toml`: package metadata and dependencies.
- `README.md`: user-facing usage and behavior notes.
- `target/`: build artifacts (generated; do not commit).

Keep new modules in `src/` and expose them with `mod ...` from `src/main.rs` (or `src/lib.rs` if introduced later).

## Build, Test, and Development Commands
- `cargo build`: compile debug binaries.
- `cargo run -- --help`: run locally and show CLI help.
- `cargo check`: fast compile/type check without linking.
- `cargo test`: run tests (currently minimal/none; add tests as features expand).
- `cargo fmt --all`: format code with rustfmt.
- `cargo clippy --all-targets -- -D warnings`: lint and fail on warnings.

Example:
```bash
cargo run -- --verbose ./tmp/sample.txt
```

## Coding Style & Naming Conventions
- Use Rust 2021 defaults and `rustfmt` formatting (4-space indentation).
- Prefer clear, small functions and explicit error messages.
- Naming: `snake_case` for functions/variables/modules, `PascalCase` for structs/enums, `SCREAMING_SNAKE_CASE` for constants.
- Keep CLI behavior explicit and cross-platform (use `PathBuf`/`display()` patterns as in existing code).

## Testing Guidelines
- Add unit tests near logic-heavy code (`mod tests` in the same file) and integration tests in `tests/` when needed.
- Name tests by behavior, e.g. `deletes_file_path`, `returns_error_for_missing_path`.
- Because `vrm` is destructive, tests should create temporary fixtures and never target real project paths.
- Run `cargo test` before opening a PR.

## Commit & Pull Request Guidelines
- Follow the existing commit style: short, imperative subject lines (e.g., `Use clap arg constraints for conflicts and required paths`).
- Keep commits focused and logically grouped.
- PRs should include:
  - what changed and why,
  - any behavior or CLI output changes,
  - test/lint results (`cargo test`, `cargo clippy`, `cargo fmt --check`),
  - linked issue(s) when applicable.

## Security & Safety Notes
`vrm` permanently deletes targets (no trash, no prompt). Validate paths carefully in code and docs, and prefer defensive checks when changing deletion logic.
