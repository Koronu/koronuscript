# Changelog

All notable changes to Koronuscript are documented in this file.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [1.0.0] - 2026-12-09

First public release: a complete, working interpreter for an experimental
scripting language with a self-invented syntax, built by an AI as a
language-design exercise.

### Added

- Tree-walking interpreter written in Rust (`koronu` CLI, clap-based).
- Language core:
  - user-defined variable keywords (`num >> pi = 3.14`) with one-shot
    keyword uniqueness and multi-variable declaration blocks;
  - `print(...)` that evaluates single expressions and falls back to raw
    text output with variable interpolation;
  - `ask(...)` input expression with auto-typed lines;
  - `if` / `else if` / `else`, `while`, `do-while`, inclusive `for` ranges
    with optional `step` (negative steps count down), `break`, `continue`;
  - functions (`func >>`), native bindings (`native >>`), snapshot-based
    call scoping and a 256-frame recursion limit;
  - module system (`import`) with namespaced functions, natives and
    qualified variable access (`math.pi` works inside expressions);
  - values: null, 64-bit integers, floats, strings, booleans, arrays,
    dicts; uppercase `AND` / `OR` / `NOT` with short-circuiting.
- Two-layer standard library: nine native Rust modules (`math`, `array`,
  `dict`, `string`, `json`, `random`, `os`, `datetime`, `http`) plus
  Koronuscript wrappers and helpers in `lib/*.kst`.
- `install.sh` system-wide installer (binary + `lib/` into the share
  directory; honors `PREFIX`, Termux-aware).
- Documentation: language reference, standard library reference, README.
- Eleven annotated, runnable examples under `examples/`.
- Regression harness `tests/run.sh` with expected-output fixtures for all
  offline examples.
- GitHub Actions CI (build + example tests + version smoke check).

### Fixed

Hardening applied to the first working build before release:

- **Module resolution** — `import` now searches next to the running script
  (`<script dir>/lib`), then `$KORONUSCRIPT_LIB`, the working directory,
  and finally the system-wide install location used by `install.sh`.
  Previously installed libraries could never be found outside the repo.
- **Qualified dot access** — imported constants such as `math.pi` failed
  with `cannot dot-access string` inside expressions; dot access now falls
  back to the qualified keyword lookup.
- **Unterminated blocks** — a missing `}` was silently accepted; it is now
  a parse error (`unterminated block: expected '}'`).
- **`array.sort` precision** — pure-integer arrays are sorted as `i64`
  values instead of round-tripping through `f64`, which corrupted
  integers beyond 2^53.
- Removed unused dependencies (`anyhow`, `owo-colors`) and dead code in
  the import handler.

[1.0.0]: https://github.com/Koronu/koronuscript/releases/tag/v1.0.0
