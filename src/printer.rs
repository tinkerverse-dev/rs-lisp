use crate::types::MalVal;

pub fn pr_str(val: &MalVal, print_readably: bool) -> String {
    match val {
        MalVal::Nil => "nil".to_string(),
        MalVal::Bool(b) => b.to_string(),
        MalVal::Int(n) => n.to_string(),
        MalVal::Sym(s) => s.clone(),
        MalVal::Keyword(k) => format!(":{k}"),
        MalVal::Str(s) => {
            if print_readably {
                let escaped = s
                    .replace('\\', "\\\\")
                    .replace('"', "\\\"")
                    .replace('\n', "\\n");
                format!("\"{escaped}\"")
            } else {
                s.clone()
            }
        }
        MalVal::List(items) => {
            let inner: Vec<String> = items.iter().map(|v| pr_str(v, print_readably)).collect();
            format!("({})", inner.join(" "))
        }
        MalVal::Vector(items) => {
            let inner: Vec<String> = items.iter().map(|v| pr_str(v, print_readably)).collect();
            format!("[{}]", inner.join(" "))
        }
        MalVal::Map(map) => {
            let mut parts = Vec::with_capacity(map.len() * 2);
            for (k, v) in map {
                parts.push(pr_str(&MalVal::from_map_key(k), print_readably));
                parts.push(pr_str(v, print_readably));
            }
            format!("{{{}}}", parts.join(" "))
        }
        MalVal::Builtin(name, _) => format!("#<builtin:{name}>"),
        MalVal::Closure(c) => {
            if c.is_macro {
                "#<macro>".to_string()
            } else {
                "#<function>".to_string()
            }
        }
        MalVal::Atom(a) => format!("(atom {})", pr_str(&a.borrow(), print_readably)),
    }
}
