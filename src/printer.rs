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
                    .replace('\n', "\\n")
                    .replace('\t', "\\t")
                    .replace('\r', "\\r");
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
        MalVal::Eval(_) => "#<builtin:eval>".to_string(),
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

#[cfg(test)]
mod tests {
    use super::pr_str;
    use crate::reader::read_str;
    use crate::types::MalVal;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn round_trips_escaped_strings_and_formats_collections() {
        let s = MalVal::Str("a\"b\\c\nd\te\rf".to_string());
        let readable = pr_str(&s, true);
        assert_eq!(readable, r#""a\"b\\c\nd\te\rf""#);
        assert_eq!(read_str(&readable).unwrap().unwrap(), s);
        assert_eq!(pr_str(&s, false), "a\"b\\c\nd\te\rf");

        let atom = MalVal::Atom(Rc::new(RefCell::new(MalVal::Int(7))));
        assert_eq!(pr_str(&atom, true), "(atom 7)");
    }
}
