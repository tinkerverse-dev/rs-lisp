# rs-lisp

[![CI](https://github.com/tinkerverse-dev/rs-lisp/actions/workflows/ci.yml/badge.svg)](https://github.com/tinkerverse-dev/rs-lisp/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

A Make-A-Lisp (MAL) Step 0-9 Lisp interpreter written in pure Rust (`std` only: `Rc`, `RefCell`, `BTreeMap`, zero external crates). It supports lexical closures, iterative Tail-Call Optimization (`TCO`), `defmacro!`, `quasiquote`/`unquote`/`splice-unquote` across lists and vectors, mutable `atom` cells, structured `try*`/`catch*`/`throw` exceptions, first-class `eval`, and an interactive REPL.

## Architecture

```text
  Source text / REPL stdin (src/main.rs)
         |
         v
  src/reader.rs     Tokenizer + recursive reader (', `, ~, ~@, @, (), [], {})
         |
         v
  src/eval.rs       Iterative TCO loop (loop { ast = ...; env = ...; continue; })
    |               - Macro expansion (defmacro!, cond, macroexpand)
    |               - Special forms (def!, let*, do, if, fn*, quote, quasiquote, try*/catch*)
    |               - First-class eval & lexical closures in constant Rust stack space
    +-----------------------+-----------------------+
    |                       |                       |
    v                       v                       v
  src/env.rs          src/core.rs            src/types.rs & src/printer.rs
  Lexical EnvData     Checked math (+-*/),   MalVal / MalErr values,
  & variadic '&'      seq/map/atom/HOF,      round-trip pr_str
                      MAL type predicates
```

## Module Layout

- `src/types.rs`: Core `MalVal` and `MalErr` representations, MAL truthiness, and list/vector structural equality
- `src/env.rs`: Lexical `EnvData` chain with fixed and variadic (`& rest`) parameter binding
- `src/reader.rs`: S-expression tokenizer and parser with comments, comma whitespace, escapes, and reader macros
- `src/printer.rs`: Readable and display `pr_str` serializer with lossless string escaping
- `src/core.rs`: Standard library builtins (checked `i64` arithmetic, lists/vectors/maps, `vec`, `atom`/`deref`/`reset!`/`swap!`, `apply`/`map`/`filter`, MAL type predicates)
- `src/eval.rs`: Iterative TCO evaluator, `quasiquote` lowering, `macroexpand`, `cond` macro, and `default_env`
- `src/main.rs`: One-shot `-e` evaluator and line-oriented stdin REPL
- `tests/integration.rs`: End-to-end closure, 50,000-frame TCO, macro/atom, `try*`/`catch*`, and CLI/REPL tests

## Usage

```sh
cargo run -- -e "(do (def! inc (fn* (x) (+ x 1))) (map inc (list 1 2 3)))"
cargo run -- -e "(cond false 1 true 42)"
echo "(+ 20 22)" | cargo run
```

## Verification

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --verbose
```

## Design Trade-offs

- **`Rc<RefCell<EnvData>>` over tracing GC**: Reference-counted environments keep the runtime minimal and deterministic in safe Rust without a custom mark-and-sweep collector. Self-referential recursive closures captured in their own lexical environment can form reference cycles, which is an explicit trade-off of `Rc`.
- **Iterative TCO loop**: Tail positions in `let*`, `do`, `if`, `quasiquote`, `try*`/`catch*`, `eval`, and user closures overwrite `(ast, env)` and `continue` the `eval()` loop, allowing 50,000+ tail calls without growing the Rust call stack.
- **Checked 64-bit integer arithmetic**: `+`, `-`, `*`, and `/` use checked operations so overflow and division by zero raise catchable `MalErr` exceptions instead of panicking.

## License

MIT License. See [LICENSE](LICENSE).
