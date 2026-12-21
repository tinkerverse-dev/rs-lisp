use std::collections::BTreeMap;
use std::rc::Rc;

use crate::core;
use crate::env::EnvData;
use crate::types::{ClosureData, MalEnv, MalErr, MalVal};

pub fn default_env() -> MalEnv {
    let env = EnvData::new(None);
    for (name, func) in core::builtins() {
        env.borrow_mut()
            .set(name, MalVal::Builtin(name.to_string(), func));
    }
    env.borrow_mut().set("eval", MalVal::Eval(Rc::clone(&env)));
    let eval_env = Rc::clone(&env);
    let _ = eval_str(
        "(defmacro! cond (fn* (& xs) (if (> (count xs) 0) (list 'if (first xs) (if (> (count xs) 1) (nth xs 1) (throw \"odd forms to cond\")) (cons 'cond (rest (rest xs)))))))",
        &eval_env,
    );
    env
}

pub fn eval_str(src: &str, env: &MalEnv) -> Result<MalVal, MalErr> {
    let forms = crate::reader::read_all(src)?;
    let mut last = MalVal::Nil;
    for form in forms {
        last = eval(form, Rc::clone(env))?;
    }
    Ok(last)
}

pub fn apply_callable(func: &MalVal, args: &[MalVal]) -> Result<MalVal, MalErr> {
    match func {
        MalVal::Builtin(_, f) => f(args),
        MalVal::Eval(root_env) => {
            if args.len() != 1 {
                return Err(MalErr::Msg("eval expects 1 argument".to_string()));
            }
            eval(args[0].clone(), Rc::clone(root_env))
        }
        MalVal::Closure(c) => {
            let call_env = EnvData::with_bindings(Some(Rc::clone(&c.env)), &c.params, args)?;
            eval(c.ast.clone(), call_env)
        }
        _ => Err(MalErr::Msg("value is not callable".to_string())),
    }
}

/// Iterative evaluator with true tail-call optimization via loop replacement.
pub fn eval(mut ast: MalVal, mut env: MalEnv) -> Result<MalVal, MalErr> {
    loop {
        ast = macroexpand(ast, &env)?;
        let MalVal::List(items) = ast else {
            return eval_ast(ast, &env);
        };
        if items.is_empty() {
            return Ok(MalVal::List(items));
        }

        if let MalVal::Sym(ref head) = items[0] {
            match head.as_str() {
                "def!" => {
                    if items.len() != 3 {
                        return Err(MalErr::Msg("def! expects 2 arguments".to_string()));
                    }
                    let MalVal::Sym(ref name) = items[1] else {
                        return Err(MalErr::Msg(
                            "def! first argument must be symbol".to_string(),
                        ));
                    };
                    let val = eval(items[2].clone(), Rc::clone(&env))?;
                    env.borrow_mut().set(name, val.clone());
                    return Ok(val);
                }
                "defmacro!" => {
                    if items.len() != 3 {
                        return Err(MalErr::Msg("defmacro! expects 2 arguments".to_string()));
                    }
                    let MalVal::Sym(ref name) = items[1] else {
                        return Err(MalErr::Msg(
                            "defmacro! first argument must be symbol".to_string(),
                        ));
                    };
                    let val = eval(items[2].clone(), Rc::clone(&env))?;
                    let MalVal::Closure(c) = val else {
                        return Err(MalErr::Msg("defmacro! requires a function".to_string()));
                    };
                    let macro_val = MalVal::Closure(Rc::new(ClosureData {
                        params: c.params.clone(),
                        ast: c.ast.clone(),
                        env: Rc::clone(&c.env),
                        is_macro: true,
                    }));
                    env.borrow_mut().set(name, macro_val.clone());
                    return Ok(macro_val);
                }
                "let*" => {
                    if items.len() != 3 {
                        return Err(MalErr::Msg("let* expects bindings and body".to_string()));
                    }
                    let bindings = items[1].as_seq().ok_or_else(|| {
                        MalErr::Msg("let* bindings must be list or vector".to_string())
                    })?;
                    if !bindings.len().is_multiple_of(2) {
                        return Err(MalErr::Msg(
                            "let* bindings must have even elements".to_string(),
                        ));
                    }
                    let let_env = EnvData::new(Some(Rc::clone(&env)));
                    for pair in bindings.as_chunks::<2>().0 {
                        let MalVal::Sym(ref name) = pair[0] else {
                            return Err(MalErr::Msg("let* binding key must be symbol".to_string()));
                        };
                        let v = eval(pair[1].clone(), Rc::clone(&let_env))?;
                        let_env.borrow_mut().set(name, v);
                    }
                    ast = items[2].clone();
                    env = let_env;
                    continue;
                }
                "do" => {
                    if items.len() == 1 {
                        return Ok(MalVal::Nil);
                    }
                    for expr in &items[1..items.len() - 1] {
                        eval(expr.clone(), Rc::clone(&env))?;
                    }
                    ast = items[items.len() - 1].clone();
                    continue;
                }
                "if" => {
                    if items.len() < 3 || items.len() > 4 {
                        return Err(MalErr::Msg("if expects 2 or 3 arguments".to_string()));
                    }
                    let cond = eval(items[1].clone(), Rc::clone(&env))?;
                    if cond.is_truthy() {
                        ast = items[2].clone();
                    } else if items.len() == 4 {
                        ast = items[3].clone();
                    } else {
                        return Ok(MalVal::Nil);
                    }
                    continue;
                }
                "fn*" => {
                    if items.len() != 3 {
                        return Err(MalErr::Msg("fn* expects params and body".to_string()));
                    }
                    let param_seq = items[1].as_seq().ok_or_else(|| {
                        MalErr::Msg("fn* params must be list or vector".to_string())
                    })?;
                    let mut params = Vec::with_capacity(param_seq.len());
                    for p in param_seq {
                        let MalVal::Sym(s) = p else {
                            return Err(MalErr::Msg("fn* parameter must be symbol".to_string()));
                        };
                        params.push(s.clone());
                    }
                    return Ok(MalVal::Closure(Rc::new(ClosureData {
                        params,
                        ast: items[2].clone(),
                        env: Rc::clone(&env),
                        is_macro: false,
                    })));
                }
                "quote" => {
                    return Ok(items.get(1).cloned().unwrap_or(MalVal::Nil));
                }
                "quasiquote" => {
                    let arg = items.get(1).cloned().unwrap_or(MalVal::Nil);
                    ast = quasiquote(&arg)?;
                    continue;
                }
                "macroexpand" => {
                    let arg = items.get(1).cloned().unwrap_or(MalVal::Nil);
                    return macroexpand(arg, &env);
                }
                "try*" => {
                    if items.len() < 2 || items.len() > 3 {
                        return Err(MalErr::Msg(
                            "try* expects body and optional (catch* sym expr)".to_string(),
                        ));
                    }
                    let catch_clause = if let Some(raw_catch) = items.get(2) {
                        let MalVal::List(catch_form) = raw_catch else {
                            return Err(MalErr::Msg(
                                "try* second argument must be (catch* sym expr)".to_string(),
                            ));
                        };
                        if catch_form.len() != 3
                            || !matches!(&catch_form[0], MalVal::Sym(s) if s == "catch*")
                        {
                            return Err(MalErr::Msg(
                                "try* catch clause must have form (catch* sym expr)".to_string(),
                            ));
                        }
                        let MalVal::Sym(ref err_sym) = catch_form[1] else {
                            return Err(MalErr::Msg("catch* variable must be symbol".to_string()));
                        };
                        Some((err_sym.clone(), catch_form[2].clone()))
                    } else {
                        None
                    };
                    match eval(items[1].clone(), Rc::clone(&env)) {
                        Ok(val) => return Ok(val),
                        Err(err) => {
                            if let Some((err_sym, handler_ast)) = catch_clause {
                                let catch_env = EnvData::new(Some(Rc::clone(&env)));
                                catch_env.borrow_mut().set(&err_sym, err.into_val());
                                ast = handler_ast;
                                env = catch_env;
                                continue;
                            }
                            return Err(err);
                        }
                    }
                }
                _ => {}
            }
        }

        let evaled = eval_ast_list(&items, &env)?;
        let func = &evaled[0];
        let args = &evaled[1..];
        match func {
            MalVal::Builtin(_, f) => return f(args),
            MalVal::Eval(root_env) => {
                if args.len() != 1 {
                    return Err(MalErr::Msg("eval expects 1 argument".to_string()));
                }
                ast = args[0].clone();
                env = Rc::clone(root_env);
                continue;
            }
            MalVal::Closure(c) => {
                env = EnvData::with_bindings(Some(Rc::clone(&c.env)), &c.params, args)?;
                ast = c.ast.clone();
                continue;
            }
            _ => {
                return Err(MalErr::Msg(
                    "first element of list is not callable".to_string(),
                ))
            }
        }
    }
}

fn eval_ast(ast: MalVal, env: &MalEnv) -> Result<MalVal, MalErr> {
    match ast {
        MalVal::Sym(s) => env.borrow().get(&s),
        MalVal::List(items) => Ok(MalVal::List(eval_ast_list(&items, env)?)),
        MalVal::Vector(items) => Ok(MalVal::Vector(eval_ast_list(&items, env)?)),
        MalVal::Map(map) => {
            let mut out = BTreeMap::new();
            for (k, v) in map {
                out.insert(k, eval(v, Rc::clone(env))?);
            }
            Ok(MalVal::Map(out))
        }
        other => Ok(other),
    }
}

fn eval_ast_list(items: &[MalVal], env: &MalEnv) -> Result<Vec<MalVal>, MalErr> {
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        out.push(eval(item.clone(), Rc::clone(env))?);
    }
    Ok(out)
}

fn is_macro_call(ast: &MalVal, env: &MalEnv) -> Option<(Rc<ClosureData>, Vec<MalVal>)> {
    let MalVal::List(items) = ast else {
        return None;
    };
    let MalVal::Sym(ref name) = items.first()? else {
        return None;
    };
    let val = env.borrow().get(name).ok()?;
    let MalVal::Closure(c) = val else {
        return None;
    };
    if c.is_macro {
        Some((c, items[1..].to_vec()))
    } else {
        None
    }
}

fn macroexpand(mut ast: MalVal, env: &MalEnv) -> Result<MalVal, MalErr> {
    while let Some((mac, args)) = is_macro_call(&ast, env) {
        let call_env = EnvData::with_bindings(Some(Rc::clone(&mac.env)), &mac.params, &args)?;
        ast = eval(mac.ast.clone(), call_env)?;
    }
    Ok(ast)
}

fn quasiquote(ast: &MalVal) -> Result<MalVal, MalErr> {
    match ast {
        MalVal::List(items) => {
            if items.len() == 2 && matches!(&items[0], MalVal::Sym(s) if s == "unquote") {
                return Ok(items[1].clone());
            }
            Ok(qq_iter(items))
        }
        MalVal::Vector(items) => Ok(MalVal::List(vec![
            MalVal::Sym("vec".to_string()),
            qq_iter(items),
        ])),
        MalVal::Sym(_) | MalVal::Map(_) => Ok(MalVal::List(vec![
            MalVal::Sym("quote".to_string()),
            ast.clone(),
        ])),
        other => Ok(other.clone()),
    }
}

fn qq_iter(items: &[MalVal]) -> MalVal {
    let mut acc = MalVal::List(Vec::new());
    for elt in items.iter().rev() {
        if let MalVal::List(inner) = elt {
            if inner.len() == 2 && matches!(&inner[0], MalVal::Sym(s) if s == "splice-unquote") {
                acc = MalVal::List(vec![
                    MalVal::Sym("concat".to_string()),
                    inner[1].clone(),
                    acc,
                ]);
                continue;
            }
        }
        let quoted_elt = quasiquote(elt).unwrap_or(MalVal::Nil);
        acc = MalVal::List(vec![MalVal::Sym("cons".to_string()), quoted_elt, acc]);
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::{default_env, eval_str};
    use crate::printer::pr_str;

    #[test]
    fn cond_macro_and_vector_quasiquote_and_eval_builtin_work() {
        let env = default_env();
        assert_eq!(
            pr_str(
                &eval_str("(cond false 1 true 2 :else 3)", &env).unwrap(),
                true
            ),
            "2"
        );
        assert_eq!(pr_str(&eval_str("(cond)", &env).unwrap(), true), "nil");
        assert!(eval_str("(cond true)", &env).is_err());

        let v = eval_str("(let* (xs '(2 3)) `[1 ~@xs 4])", &env).unwrap();
        assert_eq!(pr_str(&v, true), "[1 2 3 4]");

        let e = eval_str(r#"(do (def! a 7) (eval (read-string "(+ a 35)")))"#, &env).unwrap();
        assert_eq!(pr_str(&e, true), "42");
        assert_eq!(
            pr_str(
                &eval_str("(apply eval (list '(+ 2 3)))", &env).unwrap(),
                true
            ),
            "5"
        );
        // Per MAL Step 6, eval runs in the root environment, not local let* scopes.
        assert!(eval_str("(let* (local_only 99) (eval 'local_only))", &env).is_err());
        assert_eq!(
            pr_str(
                &eval_str("(let* (x 1) (do (eval '(def! root_y 7)) root_y))", &env).unwrap(),
                true
            ),
            "7"
        );
    }

    #[test]
    fn try_catch_handles_runtime_errors_and_macroexpand_inspects_forms() {
        let env = default_env();
        let caught_div = eval_str("(try* (/ 1 0) (catch* e e))", &env).unwrap();
        assert_eq!(pr_str(&caught_div, false), "division by zero");

        let expanded = eval_str("(macroexpand (cond true 1))", &env).unwrap();
        assert_eq!(pr_str(&expanded, true), "(if true 1 (cond))");
        assert_eq!(
            pr_str(&eval_str("(macro? cond)", &env).unwrap(), true),
            "true"
        );
    }

    #[test]
    fn rejects_malformed_special_forms_and_non_callable_heads() {
        let env = default_env();
        for bad in [
            "(def! 1 2)",
            "(def! a)",
            "(defmacro! m 42)",
            "(let* (a) a)",
            "(let* 123 1)",
            "(if true)",
            "(fn* (1) 2)",
            "(try*)",
            "(try* 42 (not-catch e e))",
            "(try* 42 (catch* 1 2))",
            "(try* 42 (catch* e e) extra)",
            "((fn* (& a b) a) 1 2)",
            "(42 1 2)",
            "(eval 1 2)",
        ] {
            assert!(eval_str(bad, &env).is_err(), "expected error for {bad}");
        }
    }
}
