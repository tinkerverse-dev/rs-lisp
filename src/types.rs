use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use crate::env::EnvData;

pub type MalEnv = Rc<RefCell<EnvData>>;
pub type BuiltinFn = fn(&[MalVal]) -> Result<MalVal, MalErr>;

#[derive(Debug, Clone)]
pub struct ClosureData {
    pub params: Vec<String>,
    pub ast: MalVal,
    pub env: MalEnv,
    pub is_macro: bool,
}

#[derive(Debug, Clone)]
pub enum MalVal {
    Nil,
    Bool(bool),
    Int(i64),
    Str(String),
    Sym(String),
    Keyword(String),
    List(Vec<MalVal>),
    Vector(Vec<MalVal>),
    Map(BTreeMap<String, MalVal>),
    Builtin(String, BuiltinFn),
    Closure(Rc<ClosureData>),
    Atom(Rc<RefCell<MalVal>>),
}

impl PartialEq for MalVal {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (MalVal::Nil, MalVal::Nil) => true,
            (MalVal::Bool(a), MalVal::Bool(b)) => a == b,
            (MalVal::Int(a), MalVal::Int(b)) => a == b,
            (MalVal::Str(a), MalVal::Str(b)) => a == b,
            (MalVal::Sym(a), MalVal::Sym(b)) => a == b,
            (MalVal::Keyword(a), MalVal::Keyword(b)) => a == b,
            (MalVal::List(a) | MalVal::Vector(a), MalVal::List(b) | MalVal::Vector(b)) => a == b,
            (MalVal::Map(a), MalVal::Map(b)) => a == b,
            (MalVal::Builtin(a, _), MalVal::Builtin(b, _)) => a == b,
            (MalVal::Closure(a), MalVal::Closure(b)) => Rc::ptr_eq(a, b),
            (MalVal::Atom(a), MalVal::Atom(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum MalErr {
    Msg(String),
    Thrown(MalVal),
}

impl MalErr {
    pub fn into_val(self) -> MalVal {
        match self {
            MalErr::Msg(m) => MalVal::Str(m),
            MalErr::Thrown(v) => v,
        }
    }

    pub fn display_string(&self) -> String {
        match self {
            MalErr::Msg(m) => m.clone(),
            MalErr::Thrown(v) => crate::printer::pr_str(v, true),
        }
    }
}

impl MalVal {
    pub fn is_truthy(&self) -> bool {
        !matches!(self, MalVal::Nil | MalVal::Bool(false))
    }

    pub fn as_seq(&self) -> Option<&[MalVal]> {
        match self {
            MalVal::List(v) | MalVal::Vector(v) => Some(v.as_slice()),
            _ => None,
        }
    }

    pub fn map_key(&self) -> Result<String, MalErr> {
        match self {
            MalVal::Str(s) => Ok(format!("s:{s}")),
            MalVal::Keyword(k) => Ok(format!("k:{k}")),
            _ => Err(MalErr::Msg(
                "map keys must be strings or keywords".to_string(),
            )),
        }
    }

    pub fn from_map_key(key: &str) -> MalVal {
        if let Some(k) = key.strip_prefix("k:") {
            MalVal::Keyword(k.to_string())
        } else if let Some(s) = key.strip_prefix("s:") {
            MalVal::Str(s.to_string())
        } else {
            MalVal::Str(key.to_string())
        }
    }
}
