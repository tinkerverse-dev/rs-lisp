use std::env;
use std::io::{self, BufRead, Write};
use std::process;

use rs_lisp::{default_env, eval_str, pr_str};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let env = default_env();

    if args.first().map(String::as_str) == Some("-e") {
        let Some(expr) = args.get(1) else {
            eprintln!("error: -e requires an expression argument");
            process::exit(1);
        };
        match eval_str(expr, &env) {
            Ok(val) => println!("{}", pr_str(&val, true)),
            Err(err) => {
                eprintln!("error: {}", err.display_string());
                process::exit(1);
            }
        }
        return;
    }

    let stdin = io::stdin();
    let mut stdout = io::stdout();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        match eval_str(&line, &env) {
            Ok(val) => println!("{}", pr_str(&val, true)),
            Err(err) => eprintln!("error: {}", err.display_string()),
        }
        let _ = stdout.flush();
    }
}
