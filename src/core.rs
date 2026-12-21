use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use crate::eval::apply_callable;
use crate::printer::pr_str;
use crate::reader::read_str;
use crate::types::{BuiltinFn, MalErr, MalVal};

pub fn builtins() -> Vec<(&'static str, BuiltinFn)> {
    vec![
        ("+", add),
        ("-", sub),
        ("*", mul),
        ("/", div),
        ("=", eq_val),
        ("<", lt),
        ("<=", lte),
        (">", gt),
        (">=", gte),
        ("not", not_fn),
        ("nil?", is_nil),
        ("true?", is_true),
        ("false?", is_false),
        ("symbol?", is_symbol),
        ("keyword?", is_keyword),
        ("string?", is_string),
        ("number?", is_number),
        ("fn?", is_fn),
        ("macro?", is_macro),
        ("sequential?", is_sequential),
        ("list", list_fn),
        ("list?", is_list),
        ("vector", vector_fn),
        ("vector?", is_vector),
        ("vec", vec_fn),
        ("hash-map", hash_map),
        ("map?", is_map),
        ("assoc", assoc),
        ("dissoc", dissoc),
        ("get", map_get),
        ("contains?", map_contains),
        ("keys", map_keys),
        ("vals", map_vals),
        ("count", count_fn),
        ("empty?", empty_fn),
        ("cons", cons_fn),
        ("concat", concat_fn),
        ("first", first_fn),
        ("rest", rest_fn),
        ("nth", nth_fn),
        ("str", str_fn),
        ("pr-str", pr_str_fn),
        ("read-string", read_string_fn),
        ("atom", atom_fn),
        ("atom?", is_atom),
        ("deref", deref_fn),
        ("reset!", reset_fn),
        ("swap!", swap_fn),
        ("throw", throw_fn),
        ("apply", apply_fn),
        ("map", map_fn),
        ("filter", filter_fn),
    ]
}

fn as_int(v: &MalVal) -> Result<i64, MalErr> {
    match v {
        MalVal::Int(n) => Ok(*n),
        _ => Err(MalErr::Msg("expected integer".to_string())),
    }
}

fn add(args: &[MalVal]) -> Result<MalVal, MalErr> {
    let mut sum = 0i64;
    for a in args {
        sum = sum
            .checked_add(as_int(a)?)
            .ok_or_else(|| MalErr::Msg("integer overflow".to_string()))?;
    }
    Ok(MalVal::Int(sum))
}

fn sub(args: &[MalVal]) -> Result<MalVal, MalErr> {
    if args.is_empty() {
        return Err(MalErr::Msg("- expects at least 1 argument".to_string()));
    }
    let first = as_int(&args[0])?;
    if args.len() == 1 {
        return first
            .checked_neg()
            .map(MalVal::Int)
            .ok_or_else(|| MalErr::Msg("integer overflow".to_string()));
    }
    let mut acc = first;
    for a in &args[1..] {
        acc = acc
            .checked_sub(as_int(a)?)
            .ok_or_else(|| MalErr::Msg("integer overflow".to_string()))?;
    }
    Ok(MalVal::Int(acc))
}

fn mul(args: &[MalVal]) -> Result<MalVal, MalErr> {
    let mut prod = 1i64;
    for a in args {
        prod = prod
            .checked_mul(as_int(a)?)
            .ok_or_else(|| MalErr::Msg("integer overflow".to_string()))?;
    }
    Ok(MalVal::Int(prod))
}

fn div(args: &[MalVal]) -> Result<MalVal, MalErr> {
    if args.len() < 2 {
        return Err(MalErr::Msg("/ expects at least 2 arguments".to_string()));
    }
    let mut acc = as_int(&args[0])?;
    for a in &args[1..] {
        let rhs = as_int(a)?;
        if rhs == 0 {
            return Err(MalErr::Msg("division by zero".to_string()));
        }
        acc = acc
            .checked_div(rhs)
            .ok_or_else(|| MalErr::Msg("integer overflow".to_string()))?;
    }
    Ok(MalVal::Int(acc))
}

fn eq_val(args: &[MalVal]) -> Result<MalVal, MalErr> {
    if args.len() != 2 {
        return Err(MalErr::Msg("= expects 2 arguments".to_string()));
    }
    Ok(MalVal::Bool(args[0] == args[1]))
}

fn cmp_op(args: &[MalVal], f: fn(i64, i64) -> bool) -> Result<MalVal, MalErr> {
    if args.len() != 2 {
        return Err(MalErr::Msg("comparison expects 2 arguments".to_string()));
    }
    Ok(MalVal::Bool(f(as_int(&args[0])?, as_int(&args[1])?)))
}

fn lt(a: &[MalVal]) -> Result<MalVal, MalErr> {
    cmp_op(a, |x, y| x < y)
}
fn lte(a: &[MalVal]) -> Result<MalVal, MalErr> {
    cmp_op(a, |x, y| x <= y)
}
fn gt(a: &[MalVal]) -> Result<MalVal, MalErr> {
    cmp_op(a, |x, y| x > y)
}
fn gte(a: &[MalVal]) -> Result<MalVal, MalErr> {
    cmp_op(a, |x, y| x >= y)
}

fn unary_arg<'a>(args: &'a [MalVal], name: &str) -> Result<&'a MalVal, MalErr> {
    if args.len() != 1 {
        return Err(MalErr::Msg(format!("{name} expects 1 argument")));
    }
    Ok(&args[0])
}

fn not_fn(args: &[MalVal]) -> Result<MalVal, MalErr> {
    Ok(MalVal::Bool(!unary_arg(args, "not")?.is_truthy()))
}

fn is_nil(args: &[MalVal]) -> Result<MalVal, MalErr> {
    Ok(MalVal::Bool(matches!(
        unary_arg(args, "nil?")?,
        MalVal::Nil
    )))
}
fn is_true(args: &[MalVal]) -> Result<MalVal, MalErr> {
    Ok(MalVal::Bool(matches!(
        unary_arg(args, "true?")?,
        MalVal::Bool(true)
    )))
}
fn is_false(args: &[MalVal]) -> Result<MalVal, MalErr> {
    Ok(MalVal::Bool(matches!(
        unary_arg(args, "false?")?,
        MalVal::Bool(false)
    )))
}
fn is_symbol(args: &[MalVal]) -> Result<MalVal, MalErr> {
    Ok(MalVal::Bool(matches!(
        unary_arg(args, "symbol?")?,
        MalVal::Sym(_)
    )))
}
fn is_keyword(args: &[MalVal]) -> Result<MalVal, MalErr> {
    Ok(MalVal::Bool(matches!(
        unary_arg(args, "keyword?")?,
        MalVal::Keyword(_)
    )))
}
fn is_string(args: &[MalVal]) -> Result<MalVal, MalErr> {
    Ok(MalVal::Bool(matches!(
        unary_arg(args, "string?")?,
        MalVal::Str(_)
    )))
}
fn is_number(args: &[MalVal]) -> Result<MalVal, MalErr> {
    Ok(MalVal::Bool(matches!(
        unary_arg(args, "number?")?,
        MalVal::Int(_)
    )))
}
fn is_fn(args: &[MalVal]) -> Result<MalVal, MalErr> {
    Ok(MalVal::Bool(match unary_arg(args, "fn?")? {
        MalVal::Builtin(_, _) | MalVal::Eval(_) => true,
        MalVal::Closure(c) => !c.is_macro,
        _ => false,
    }))
}
fn is_macro(args: &[MalVal]) -> Result<MalVal, MalErr> {
    Ok(MalVal::Bool(matches!(
        unary_arg(args, "macro?")?,
        MalVal::Closure(c) if c.is_macro
    )))
}
fn is_sequential(args: &[MalVal]) -> Result<MalVal, MalErr> {
    Ok(MalVal::Bool(matches!(
        unary_arg(args, "sequential?")?,
        MalVal::List(_) | MalVal::Vector(_)
    )))
}

fn list_fn(args: &[MalVal]) -> Result<MalVal, MalErr> {
    Ok(MalVal::List(args.to_vec()))
}
fn is_list(args: &[MalVal]) -> Result<MalVal, MalErr> {
    Ok(MalVal::Bool(matches!(
        unary_arg(args, "list?")?,
        MalVal::List(_)
    )))
}
fn vector_fn(args: &[MalVal]) -> Result<MalVal, MalErr> {
    Ok(MalVal::Vector(args.to_vec()))
}
fn is_vector(args: &[MalVal]) -> Result<MalVal, MalErr> {
    Ok(MalVal::Bool(matches!(
        unary_arg(args, "vector?")?,
        MalVal::Vector(_)
    )))
}
fn vec_fn(args: &[MalVal]) -> Result<MalVal, MalErr> {
    let first = unary_arg(args, "vec")?;
    let seq = first
        .as_seq()
        .ok_or_else(|| MalErr::Msg("vec expects sequence".to_string()))?;
    Ok(MalVal::Vector(seq.to_vec()))
}
fn is_map(args: &[MalVal]) -> Result<MalVal, MalErr> {
    Ok(MalVal::Bool(matches!(
        unary_arg(args, "map?")?,
        MalVal::Map(_)
    )))
}

fn hash_map(args: &[MalVal]) -> Result<MalVal, MalErr> {
    if !args.len().is_multiple_of(2) {
        return Err(MalErr::Msg(
            "hash-map requires even number of arguments".to_string(),
        ));
    }
    let mut map = BTreeMap::new();
    for pair in args.as_chunks::<2>().0 {
        map.insert(pair[0].map_key()?, pair[1].clone());
    }
    Ok(MalVal::Map(map))
}

fn assoc(args: &[MalVal]) -> Result<MalVal, MalErr> {
    let Some(MalVal::Map(m)) = args.first() else {
        return Err(MalErr::Msg("assoc expects a map".to_string()));
    };
    if !(args.len() - 1).is_multiple_of(2) {
        return Err(MalErr::Msg("assoc expects key-value pairs".to_string()));
    }
    let mut out = m.clone();
    for pair in args[1..].as_chunks::<2>().0 {
        out.insert(pair[0].map_key()?, pair[1].clone());
    }
    Ok(MalVal::Map(out))
}

fn dissoc(args: &[MalVal]) -> Result<MalVal, MalErr> {
    let Some(MalVal::Map(m)) = args.first() else {
        return Err(MalErr::Msg("dissoc expects a map".to_string()));
    };
    let mut out = m.clone();
    for k in &args[1..] {
        out.remove(&k.map_key()?);
    }
    Ok(MalVal::Map(out))
}

fn map_get(args: &[MalVal]) -> Result<MalVal, MalErr> {
    if args.len() != 2 {
        return Err(MalErr::Msg("get expects 2 arguments".to_string()));
    }
    match &args[0] {
        MalVal::Nil => Ok(MalVal::Nil),
        MalVal::Map(m) => Ok(m.get(&args[1].map_key()?).cloned().unwrap_or(MalVal::Nil)),
        _ => Err(MalErr::Msg("get expects map or nil".to_string())),
    }
}

fn map_contains(args: &[MalVal]) -> Result<MalVal, MalErr> {
    if args.len() != 2 {
        return Err(MalErr::Msg("contains? expects 2 arguments".to_string()));
    }
    match &args[0] {
        MalVal::Map(m) => Ok(MalVal::Bool(m.contains_key(&args[1].map_key()?))),
        _ => Ok(MalVal::Bool(false)),
    }
}

fn map_keys(args: &[MalVal]) -> Result<MalVal, MalErr> {
    let Some(MalVal::Map(m)) = args.first() else {
        return Err(MalErr::Msg("keys expects map".to_string()));
    };
    Ok(MalVal::List(
        m.keys().map(|k| MalVal::from_map_key(k)).collect(),
    ))
}

fn map_vals(args: &[MalVal]) -> Result<MalVal, MalErr> {
    let Some(MalVal::Map(m)) = args.first() else {
        return Err(MalErr::Msg("vals expects map".to_string()));
    };
    Ok(MalVal::List(m.values().cloned().collect()))
}

fn count_fn(args: &[MalVal]) -> Result<MalVal, MalErr> {
    match args.first() {
        Some(MalVal::Nil) => Ok(MalVal::Int(0)),
        Some(MalVal::List(v) | MalVal::Vector(v)) => Ok(MalVal::Int(v.len() as i64)),
        Some(MalVal::Map(m)) => Ok(MalVal::Int(m.len() as i64)),
        Some(MalVal::Str(s)) => Ok(MalVal::Int(s.chars().count() as i64)),
        _ => Err(MalErr::Msg(
            "count expects sequence, map, string, or nil".to_string(),
        )),
    }
}

fn empty_fn(args: &[MalVal]) -> Result<MalVal, MalErr> {
    match args.first() {
        Some(MalVal::Nil) => Ok(MalVal::Bool(true)),
        Some(MalVal::List(v) | MalVal::Vector(v)) => Ok(MalVal::Bool(v.is_empty())),
        _ => Err(MalErr::Msg("empty? expects sequence or nil".to_string())),
    }
}

fn cons_fn(args: &[MalVal]) -> Result<MalVal, MalErr> {
    if args.len() != 2 {
        return Err(MalErr::Msg("cons expects 2 arguments".to_string()));
    }
    let tail = args[1]
        .as_seq()
        .ok_or_else(|| MalErr::Msg("cons expects sequence".to_string()))?;
    let mut out = Vec::with_capacity(1 + tail.len());
    out.push(args[0].clone());
    out.extend_from_slice(tail);
    Ok(MalVal::List(out))
}

fn concat_fn(args: &[MalVal]) -> Result<MalVal, MalErr> {
    let mut out = Vec::new();
    for a in args {
        let seq = a
            .as_seq()
            .ok_or_else(|| MalErr::Msg("concat expects sequences".to_string()))?;
        out.extend_from_slice(seq);
    }
    Ok(MalVal::List(out))
}

fn first_fn(args: &[MalVal]) -> Result<MalVal, MalErr> {
    match args.first() {
        Some(MalVal::Nil) => Ok(MalVal::Nil),
        Some(v) => {
            let seq = v
                .as_seq()
                .ok_or_else(|| MalErr::Msg("first expects sequence".to_string()))?;
            Ok(seq.first().cloned().unwrap_or(MalVal::Nil))
        }
        None => Err(MalErr::Msg("first expects 1 argument".to_string())),
    }
}

fn rest_fn(args: &[MalVal]) -> Result<MalVal, MalErr> {
    match args.first() {
        Some(MalVal::Nil) => Ok(MalVal::List(Vec::new())),
        Some(v) => {
            let seq = v
                .as_seq()
                .ok_or_else(|| MalErr::Msg("rest expects sequence".to_string()))?;
            Ok(MalVal::List(if seq.len() > 1 {
                seq[1..].to_vec()
            } else {
                Vec::new()
            }))
        }
        None => Err(MalErr::Msg("rest expects 1 argument".to_string())),
    }
}

fn nth_fn(args: &[MalVal]) -> Result<MalVal, MalErr> {
    if args.len() != 2 {
        return Err(MalErr::Msg("nth expects 2 arguments".to_string()));
    }
    let seq = args[0]
        .as_seq()
        .ok_or_else(|| MalErr::Msg("nth expects sequence".to_string()))?;
    let idx = as_int(&args[1])?;
    if idx < 0 || (idx as usize) >= seq.len() {
        return Err(MalErr::Msg(format!("index {idx} out of bounds")));
    }
    Ok(seq[idx as usize].clone())
}

fn str_fn(args: &[MalVal]) -> Result<MalVal, MalErr> {
    let out: String = args.iter().map(|v| pr_str(v, false)).collect();
    Ok(MalVal::Str(out))
}

fn pr_str_fn(args: &[MalVal]) -> Result<MalVal, MalErr> {
    let parts: Vec<String> = args.iter().map(|v| pr_str(v, true)).collect();
    Ok(MalVal::Str(parts.join(" ")))
}

fn read_string_fn(args: &[MalVal]) -> Result<MalVal, MalErr> {
    let Some(MalVal::Str(s)) = args.first() else {
        return Err(MalErr::Msg("read-string expects string".to_string()));
    };
    Ok(read_str(s)?.unwrap_or(MalVal::Nil))
}

fn atom_fn(args: &[MalVal]) -> Result<MalVal, MalErr> {
    let val = args
        .first()
        .ok_or_else(|| MalErr::Msg("atom expects 1 argument".to_string()))?;
    Ok(MalVal::Atom(Rc::new(RefCell::new(val.clone()))))
}

fn is_atom(args: &[MalVal]) -> Result<MalVal, MalErr> {
    Ok(MalVal::Bool(matches!(
        unary_arg(args, "atom?")?,
        MalVal::Atom(_)
    )))
}

fn deref_fn(args: &[MalVal]) -> Result<MalVal, MalErr> {
    let Some(MalVal::Atom(a)) = args.first() else {
        return Err(MalErr::Msg("deref expects atom".to_string()));
    };
    Ok(a.borrow().clone())
}

fn reset_fn(args: &[MalVal]) -> Result<MalVal, MalErr> {
    if args.len() != 2 {
        return Err(MalErr::Msg("reset! expects 2 arguments".to_string()));
    }
    let MalVal::Atom(ref a) = args[0] else {
        return Err(MalErr::Msg("reset! expects atom".to_string()));
    };
    *a.borrow_mut() = args[1].clone();
    Ok(args[1].clone())
}

fn swap_fn(args: &[MalVal]) -> Result<MalVal, MalErr> {
    if args.len() < 2 {
        return Err(MalErr::Msg("swap! expects atom and function".to_string()));
    }
    let MalVal::Atom(ref a) = args[0] else {
        return Err(MalErr::Msg("swap! expects atom".to_string()));
    };
    let cur = a.borrow().clone();
    let mut call_args = Vec::with_capacity(args.len() - 1);
    call_args.push(cur);
    call_args.extend_from_slice(&args[2..]);
    let next_val = apply_callable(&args[1], &call_args)?;
    *a.borrow_mut() = next_val.clone();
    Ok(next_val)
}

fn throw_fn(args: &[MalVal]) -> Result<MalVal, MalErr> {
    let val = args.first().cloned().unwrap_or(MalVal::Nil);
    Err(MalErr::Thrown(val))
}

fn apply_fn(args: &[MalVal]) -> Result<MalVal, MalErr> {
    if args.len() < 2 {
        return Err(MalErr::Msg(
            "apply expects function and sequence".to_string(),
        ));
    }
    let mut flat = args[1..args.len() - 1].to_vec();
    let last_seq = args[args.len() - 1]
        .as_seq()
        .ok_or_else(|| MalErr::Msg("last argument to apply must be a sequence".to_string()))?;
    flat.extend_from_slice(last_seq);
    apply_callable(&args[0], &flat)
}

fn map_fn(args: &[MalVal]) -> Result<MalVal, MalErr> {
    if args.len() != 2 {
        return Err(MalErr::Msg("map expects function and sequence".to_string()));
    }
    let seq = args[1]
        .as_seq()
        .ok_or_else(|| MalErr::Msg("map expects sequence".to_string()))?;
    let mut out = Vec::with_capacity(seq.len());
    for item in seq {
        out.push(apply_callable(&args[0], std::slice::from_ref(item))?);
    }
    Ok(MalVal::List(out))
}

fn filter_fn(args: &[MalVal]) -> Result<MalVal, MalErr> {
    if args.len() != 2 {
        return Err(MalErr::Msg(
            "filter expects predicate and sequence".to_string(),
        ));
    }
    let seq = args[1]
        .as_seq()
        .ok_or_else(|| MalErr::Msg("filter expects sequence".to_string()))?;
    let mut out = Vec::new();
    for item in seq {
        if apply_callable(&args[0], std::slice::from_ref(item))?.is_truthy() {
            out.push(item.clone());
        }
    }
    Ok(MalVal::List(out))
}

#[cfg(test)]
mod tests {
    use crate::{default_env, eval_str, pr_str};

    #[test]
    fn checked_arithmetic_rejects_overflow_and_division_by_zero() {
        let env = default_env();
        assert!(eval_str("(/ 10 0)", &env).is_err());
        assert!(eval_str("(+ 9223372036854775807 1)", &env).is_err());
        assert!(eval_str("(- -9223372036854775808)", &env).is_err());
        assert!(eval_str("(- -9223372036854775808 1)", &env).is_err());
        assert!(eval_str("(* 9223372036854775807 2)", &env).is_err());
        assert!(eval_str("(/ -9223372036854775808 -1)", &env).is_err());
    }

    #[test]
    fn collections_predicates_and_reentrant_atom_swap() {
        let env = default_env();
        let res = eval_str(
            r#"
            (def! m (assoc {:a 1} :b 2))
            (def! m2 (dissoc m :a))
            (def! a (atom 5))
            (swap! a (fn* (cur inc) (+ cur @a inc)) 3)
            [(get m2 :b) (contains? m2 :a) (empty? nil) (vec (list 1 2))
             (nil? nil) (true? true) (false? false) (keyword? :k) (number? 9)
             (string? "s") (symbol? 'x) (fn? +) (sequential? [1]) @a]
            "#,
            &env,
        )
        .unwrap();
        assert_eq!(
            pr_str(&res, true),
            "[2 false true [1 2] true true true true true true true true true 13]"
        );

        assert!(eval_str("(swap! a 123)", &env).is_err());
        assert_eq!(pr_str(&eval_str("@a", &env).unwrap(), true), "13");
        assert!(eval_str("(nth [1 2] 5)", &env).is_err());
        assert!(eval_str("(nth [1 2] -1)", &env).is_err());
        assert!(eval_str("(nil?)", &env).is_err());
        assert!(eval_str("(nil? nil 1)", &env).is_err());
        assert!(eval_str("(list?)", &env).is_err());
    }
}
