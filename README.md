# rs-lisp

A Make-A-Lisp (MAL) style Lisp interpreter built in pure Rust using only the standard library (`Rc`, `RefCell`, `BTreeMap`). It supports lexical closures, iterative Tail-Call Optimization (`TCO`), `defmacro!`, `quasiquote` / `unquote` / `splice-unquote`, mutable `atom` values, structured exception handling (`try*` / `catch*` / `throw`), and higher-order standard library functions.

## Supported Features

- Data types: integers, strings, booleans, `nil`, symbols, `:keywords`, lists `(...)`, vectors `[...]`, hash-maps `{...}`, closures, and atoms
- Special forms: `def!`, `defmacro!`, `let*`, `do`, `if`, `fn*`, `quote`, `quasiquote`, `try*`/`catch*`, `macroexpand`
- Iterative tail-call optimization executing deep recursion (50,000+ frames) in constant Rust stack space
- Builtins: arithmetic, comparisons, list/vector/map accessors, `atom`/`deref`/`reset!`/`swap!`, `throw`, `apply`, `map`, `filter`, `eval`
- Interactive stdin REPL and `-e` expression evaluation flag

## Running and Testing

```sh
cargo run -- -e "(do (def! inc (fn* (x) (+ x 1))) (map inc (list 1 2 3)))"
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --verbose
```

## License

MIT
