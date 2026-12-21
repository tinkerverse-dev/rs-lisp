use std::collections::BTreeMap;

use crate::types::{MalErr, MalVal};

struct Reader {
    tokens: Vec<String>,
    pos: usize,
}

impl Reader {
    fn peek(&self) -> Option<&str> {
        self.tokens.get(self.pos).map(String::as_str)
    }

    fn next(&mut self) -> Option<String> {
        let tok = self.tokens.get(self.pos)?.clone();
        self.pos += 1;
        Some(tok)
    }
}

pub fn tokenize(input: &str) -> Result<Vec<String>, MalErr> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() || c == ',' {
            i += 1;
            continue;
        }
        if c == ';' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '~' && chars.get(i + 1) == Some(&'@') {
            tokens.push("~@".to_string());
            i += 2;
            continue;
        }
        if matches!(
            c,
            '(' | ')' | '[' | ']' | '{' | '}' | '\'' | '`' | '~' | '@' | '^'
        ) {
            tokens.push(c.to_string());
            i += 1;
            continue;
        }
        if c == '"' {
            let mut s = String::from("\"");
            i += 1;
            let mut closed = false;
            while i < chars.len() {
                let ch = chars[i];
                s.push(ch);
                if ch == '\\' {
                    i += 1;
                    if i < chars.len() {
                        s.push(chars[i]);
                    }
                } else if ch == '"' {
                    closed = true;
                    i += 1;
                    break;
                }
                i += 1;
            }
            if !closed {
                return Err(MalErr::Msg("unterminated string literal".to_string()));
            }
            tokens.push(s);
            continue;
        }

        let mut atom = String::new();
        while i < chars.len() {
            let ch = chars[i];
            if ch.is_whitespace()
                || matches!(ch, '(' | ')' | '[' | ']' | '{' | '}' | '"' | ';' | ',')
            {
                break;
            }
            atom.push(ch);
            i += 1;
        }
        tokens.push(atom);
    }

    Ok(tokens)
}

pub fn read_str(input: &str) -> Result<Option<MalVal>, MalErr> {
    let tokens = tokenize(input)?;
    if tokens.is_empty() {
        return Ok(None);
    }
    let mut reader = Reader { tokens, pos: 0 };
    read_form(&mut reader).map(Some)
}

pub fn read_all(input: &str) -> Result<Vec<MalVal>, MalErr> {
    let tokens = tokenize(input)?;
    let mut reader = Reader { tokens, pos: 0 };
    let mut forms = Vec::new();
    while reader.peek().is_some() {
        forms.push(read_form(&mut reader)?);
    }
    Ok(forms)
}

fn read_form(reader: &mut Reader) -> Result<MalVal, MalErr> {
    let tok = reader
        .peek()
        .ok_or_else(|| MalErr::Msg("unexpected EOF".to_string()))?;
    match tok {
        "'" => read_macro(reader, "quote"),
        "`" => read_macro(reader, "quasiquote"),
        "~" => read_macro(reader, "unquote"),
        "~@" => read_macro(reader, "splice-unquote"),
        "@" => read_macro(reader, "deref"),
        "(" => read_seq(reader, ")", false),
        "[" => read_seq(reader, "]", true),
        "{" => read_map(reader),
        ")" | "]" | "}" => Err(MalErr::Msg(format!("unexpected '{tok}'"))),
        _ => read_atom(reader),
    }
}

fn read_macro(reader: &mut Reader, sym: &str) -> Result<MalVal, MalErr> {
    reader.next();
    let target = read_form(reader)?;
    Ok(MalVal::List(vec![MalVal::Sym(sym.to_string()), target]))
}

fn read_seq(reader: &mut Reader, end_tok: &str, is_vector: bool) -> Result<MalVal, MalErr> {
    reader.next();
    let mut items = Vec::new();
    loop {
        let Some(tok) = reader.peek() else {
            return Err(MalErr::Msg(format!("expected '{end_tok}', got EOF")));
        };
        if tok == end_tok {
            reader.next();
            break;
        }
        items.push(read_form(reader)?);
    }
    if is_vector {
        Ok(MalVal::Vector(items))
    } else {
        Ok(MalVal::List(items))
    }
}

fn read_map(reader: &mut Reader) -> Result<MalVal, MalErr> {
    reader.next();
    let mut map = BTreeMap::new();
    loop {
        let Some(tok) = reader.peek() else {
            return Err(MalErr::Msg("expected '}', got EOF".to_string()));
        };
        if tok == "}" {
            reader.next();
            break;
        }
        let k = read_form(reader)?;
        let v = read_form(reader)?;
        map.insert(k.map_key()?, v);
    }
    Ok(MalVal::Map(map))
}

fn read_atom(reader: &mut Reader) -> Result<MalVal, MalErr> {
    let tok = reader.next().expect("token checked");
    if tok.starts_with('"') && tok.ends_with('"') && tok.len() >= 2 {
        return Ok(MalVal::Str(unescape_string(&tok[1..tok.len() - 1])));
    }
    if let Some(kw) = tok.strip_prefix(':') {
        return Ok(MalVal::Keyword(kw.to_string()));
    }
    if let Ok(num) = tok.parse::<i64>() {
        return Ok(MalVal::Int(num));
    }
    match tok.as_str() {
        "nil" => Ok(MalVal::Nil),
        "true" => Ok(MalVal::Bool(true)),
        "false" => Ok(MalVal::Bool(false)),
        _ => Ok(MalVal::Sym(tok)),
    }
}

fn unescape_string(raw: &str) -> String {
    let mut out = String::new();
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{read_all, read_str};
    use crate::types::MalVal;

    #[test]
    fn reads_comments_commas_reader_macros_and_escapes() {
        assert_eq!(read_str("   ; only comment\n").unwrap(), None);
        let forms = read_all("'(1, 2) `[~a ~@b] @c \"hi\\t\\n\"").unwrap();
        assert_eq!(forms.len(), 4);
        assert_eq!(forms[3], MalVal::Str("hi\t\n".to_string()));
    }

    #[test]
    fn rejects_malformed_reader_inputs() {
        for bad in [
            "(1 2",
            "[1 2",
            "{:a 1",
            "{:a}",
            "{1 2}",
            ")",
            "]",
            "}",
            "\"unterminated",
            "\"trailing\\",
            "'",
            "~@",
        ] {
            assert!(read_str(bad).is_err(), "expected reader error for {bad}");
        }
    }
}
