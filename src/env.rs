use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use crate::types::{MalEnv, MalErr, MalVal};

#[derive(Debug, Default)]
pub struct EnvData {
    data: BTreeMap<String, MalVal>,
    outer: Option<MalEnv>,
}

impl EnvData {
    pub fn new(outer: Option<MalEnv>) -> MalEnv {
        Rc::new(RefCell::new(Self {
            data: BTreeMap::new(),
            outer,
        }))
    }

    pub fn with_bindings(
        outer: Option<MalEnv>,
        params: &[String],
        exprs: &[MalVal],
    ) -> Result<MalEnv, MalErr> {
        let env = Self::new(outer);
        let mut idx = 0;
        let mut i = 0;
        while i < params.len() {
            if params[i] == "&" {
                let rest_name = params.get(i + 1).ok_or_else(|| {
                    MalErr::Msg("missing variadic parameter after '&'".to_string())
                })?;
                if i + 2 != params.len() || rest_name == "&" {
                    return Err(MalErr::Msg(
                        "variadic '&' must be followed by exactly one parameter name".to_string(),
                    ));
                }
                let tail = if idx < exprs.len() {
                    exprs[idx..].to_vec()
                } else {
                    Vec::new()
                };
                env.borrow_mut().set(rest_name, MalVal::List(tail));
                return Ok(env);
            }
            let val = exprs.get(idx).cloned().ok_or_else(|| {
                MalErr::Msg(format!(
                    "expected at least {} arguments, got {}",
                    i + 1,
                    exprs.len()
                ))
            })?;
            env.borrow_mut().set(&params[i], val);
            idx += 1;
            i += 1;
        }
        if exprs.len() != params.len() {
            return Err(MalErr::Msg(format!(
                "expected {} arguments, got {}",
                params.len(),
                exprs.len()
            )));
        }
        Ok(env)
    }

    pub fn set(&mut self, key: &str, val: MalVal) {
        self.data.insert(key.to_string(), val);
    }

    pub fn get(&self, key: &str) -> Result<MalVal, MalErr> {
        if let Some(v) = self.data.get(key) {
            return Ok(v.clone());
        }
        if let Some(ref outer) = self.outer {
            return outer.borrow().get(key);
        }
        Err(MalErr::Msg(format!("'{key}' not found")))
    }
}

#[cfg(test)]
mod tests {
    use super::EnvData;
    use crate::types::MalVal;
    use std::rc::Rc;

    #[test]
    fn resolves_lexical_chain_shadowing_and_variadic_bindings() {
        let root = EnvData::new(None);
        root.borrow_mut().set("x", MalVal::Int(10));
        root.borrow_mut().set("y", MalVal::Int(20));

        let child = EnvData::with_bindings(
            Some(Rc::clone(&root)),
            &["x".to_string(), "&".to_string(), "rest".to_string()],
            &[MalVal::Int(99), MalVal::Int(1), MalVal::Int(2)],
        )
        .unwrap();

        assert_eq!(child.borrow().get("x").unwrap(), MalVal::Int(99));
        assert_eq!(child.borrow().get("y").unwrap(), MalVal::Int(20));
        assert_eq!(
            child.borrow().get("rest").unwrap(),
            MalVal::List(vec![MalVal::Int(1), MalVal::Int(2)])
        );
        assert!(child.borrow().get("missing").is_err());
    }

    #[test]
    fn rejects_arity_mismatches_and_dangling_variadic_marker() {
        assert!(EnvData::with_bindings(None, &["a".to_string()], &[]).is_err());
        assert!(EnvData::with_bindings(
            None,
            &["a".to_string()],
            &[MalVal::Int(1), MalVal::Int(2)]
        )
        .is_err());
        assert!(EnvData::with_bindings(None, &["&".to_string()], &[]).is_err());
        assert!(EnvData::with_bindings(
            None,
            &["&".to_string(), "a".to_string(), "b".to_string()],
            &[MalVal::Int(1)]
        )
        .is_err());
    }
}
