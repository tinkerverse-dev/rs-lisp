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
