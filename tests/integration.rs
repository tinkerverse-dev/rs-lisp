use std::io::Write;
use std::process::{Command, Stdio};

use rs_lisp::{default_env, eval_str, pr_str};

#[test]
fn arithmetic_and_lexical_closures() {
    let env = default_env();
    let out = eval_str(
        r#"
        (def! make-adder (fn* (base) (fn* (x) (+ base x))))
        (def! add10 (make-adder 10))
        (add10 32)
        "#,
        &env,
    )
    .unwrap();
    assert_eq!(pr_str(&out, true), "42");
}

#[test]
fn tco_handles_deep_tail_recursion_without_stack_overflow() {
    let env = default_env();
    let out = eval_str(
        r#"
        (def! sum-to (fn* (n acc)
          (if (= n 0)
              acc
              (sum-to (- n 1) (+ acc n)))))
        (sum-to 50000 0)
        "#,
        &env,
    )
    .unwrap();
    assert_eq!(pr_str(&out, true), "1250025000");
}

#[test]
fn macros_quasiquote_and_atoms() {
    let env = default_env();
    let out = eval_str(
        r#"
        (defmacro! unless (fn* (pred a b) `(if ~pred ~b ~a)))
        (def! xs (list 2 3))
        (def! spliced `(1 ~@xs 4))
        (def! counter (atom 10))
        (swap! counter (fn* (v) (+ v (count spliced))))
        (unless false (+ @counter 1) 0)
        "#,
        &env,
    )
    .unwrap();
    assert_eq!(pr_str(&out, true), "15");
}

#[test]
fn try_catch_throw_and_higher_order_stdlib() {
    let env = default_env();
    let caught = eval_str(
        r#"
        (try*
          (do (throw {:code 404 :msg "missing"}))
          (catch* err (get err :code)))
        "#,
        &env,
    )
    .unwrap();
    assert_eq!(pr_str(&caught, true), "404");

    let hof = eval_str(
        r#"
        (def! nums (list 1 2 3 4 5 6))
        (def! evens (filter (fn* (n) (= (* (/ n 2) 2) n)) nums))
        (def! doubled (map (fn* (n) (* n 10)) evens))
        (apply + doubled)
        "#,
        &env,
    )
    .unwrap();
    assert_eq!(pr_str(&hof, true), "120");
}

#[test]
fn cli_eval_flag_and_repl_stdin_session() {
    let bin = env!("CARGO_BIN_EXE_rs-lisp");

    let ok = Command::new(bin)
        .args(["-e", "(cond false 0 true (+ 20 22))"])
        .output()
        .unwrap();
    assert!(ok.status.success());
    assert_eq!(String::from_utf8(ok.stdout).unwrap().trim(), "42");

    let err = Command::new(bin).args(["-e", "(/ 1 0)"]).output().unwrap();
    assert_eq!(err.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&err.stderr).contains("division by zero"));

    let missing_expr = Command::new(bin).arg("-e").output().unwrap();
    assert_eq!(missing_expr.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&missing_expr.stderr).contains("requires"));

    let mut child = Command::new(bin)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        writeln!(stdin, "(def! x 21)").unwrap();
        writeln!(stdin, "(+ x x)").unwrap();
    }
    let repl_out = child.wait_with_output().unwrap();
    assert!(repl_out.status.success());
    let lines: Vec<&str> = std::str::from_utf8(&repl_out.stdout)
        .unwrap()
        .lines()
        .collect();
    assert_eq!(lines, vec!["21", "42"]);
}
