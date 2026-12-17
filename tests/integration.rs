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
