# Contributing to Koronuscript

Thanks for looking at this experimental language! Koronuscript is an
AI-written toy project — a playground for syntax design, not production
software. That said, contributions that keep it tidy and honest are welcome.

## Ground rules

1. **English only** — all code, comments, commit messages and documentation
   are written in English.
2. **Document what actually happens.** This language has deliberate quirks
   (keyword-based variables, forgiving `print`). Never describe behaviour in
   the docs that you have not verified by running the interpreter.
3. **Keep docs and tests in sync.** Any behaviour change must update
   `docs/LANGUAGE.md` / `docs/STDLIB.md` and, if it affects an example, the
   fixture in `tests/expected/`.

## Development setup

Requirements: a stable Rust toolchain (1.74+). Everything else comes from
`cargo`.

```bash
git clone https://github.com/Koronu/koronuscript.git
cd koronuscript
cargo build            # debug build
cargo build --release  # optimized build
```

## Running the tests

Two layers:

```bash
# Example regression tests: run every offline example and diff against
# tests/expected/*.txt
bash tests/run.sh

# Or point the harness at any binary:
KORONU_BIN=./target/debug/koronu bash tests/run.sh
```

When you intentionally change behaviour, regenerate a fixture instead of
hand-editing it, and double-check the new output is actually correct:

```bash
./target/release/koronu run examples/arrays.kst > tests/expected/arrays.txt
```

`examples/http_get.kst` needs internet access and is deliberately excluded
from the test harness.

## Code layout

```text
src/lexer/       chars -> tokens (print/ask raw-text capture happens here)
src/parser/      tokens -> AST (one file per statement family)
src/ast/         AST types
src/interpreter/ evaluator: environment, statement execution, expressions
src/stdlib/      native modules registered as "module.function"
lib/*.kst        standard library written in Koronuscript itself
examples/        annotated examples doubling as regression fixtures
tests/           test harness + expected outputs
docs/            LANGUAGE.md and STDLIB.md
```

## Guidelines for changes

- **Interpreter changes**: keep error messages specific (they include
  line/column where possible). Runtime errors should never panic — return a
  `KoronuError`.
- **New native functions**: implement in `src/stdlib/<module>.rs`, register
  with the `module.name` prefix, and declare the binding in the matching
  `lib/<module>.kst` with `native >> name(params)`. Arity is enforced
  automatically by the caller.
- **New syntax**: extend the lexer/parser, the AST, the evaluator, the
  grammar sketch in `docs/LANGUAGE.md`, and add an example.
- **New example**: must be deterministic (dict key order is not!), then
  generate its fixture and add it to `tests/run.sh`.

## Commit style

Short imperative subject line, body explaining the *why* when non-obvious:

```text
Fix import resolution next to the running script

Previously load_lib only looked at ./lib relative to the CWD, so
installed libraries were never used...
```

## License

By contributing you agree that your contributions are licensed under the
GNU General Public License v3 or later, same as the rest of the project.
